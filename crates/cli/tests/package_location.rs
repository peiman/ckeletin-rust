//! ARCH-007. Check loose files on disk and public paths in Cargo's workspace graph.
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// A package manifest alone is not a boundary. In particular every owned
// member has one. Match the workspace and vendor markers used by scaffold_scan.
fn independent_tree(dir: &Path) -> bool {
    if [".git", ".cargo-checksum.json"]
        .iter()
        .any(|marker| dir.join(marker).symlink_metadata().is_ok())
    {
        return true;
    }
    let manifest = dir.join("Cargo.toml");
    !manifest.is_symlink()
        && fs::read_to_string(manifest)
            .ok()
            .and_then(|text| text.parse::<toml::Table>().ok())
            .is_some_and(|table| table.get("workspace").is_some_and(toml::Value::is_table))
}

fn misplaced(root: &Path, members: &[PathBuf], target: &Path) -> Vec<PathBuf> {
    let mut pending = vec![root.to_owned()];
    let mut found = Vec::new();
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let relative = path.strip_prefix(root).unwrap();
            if entry.file_type().unwrap().is_dir() {
                if path != target
                    && relative != Path::new("target")
                    && entry.file_name() != ".git"
                    && !independent_tree(&path)
                {
                    pending.push(path);
                }
                continue;
            }
            if path.extension().is_none_or(|ext| ext != "rs")
                || relative.starts_with(".ckeletin/tests/violations")
            {
                continue;
            }
            if !members.iter().any(|member| {
                relative.strip_prefix(member).is_ok_and(|file| {
                    file == Path::new("build.rs")
                        || ["src", "tests", "benches", "examples"]
                            .iter()
                            .any(|dir| file.starts_with(dir))
                })
            }) {
                found.push(relative.to_owned());
            }
        }
    }
    found.sort();
    found
}

fn metadata(root: &Path, options: &[&str]) -> Value {
    let output = Command::new(env!("CARGO"))
        .current_dir(root)
        .args(["metadata", "--locked", "--offline", "--format-version=1"])
        .args(options)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn sources_belong_to_workspace_members() {
    let graph = metadata(Path::new("."), &["--no-deps"]);
    let root = Path::new(graph["workspace_root"].as_str().unwrap());
    let target = Path::new(graph["target_directory"].as_str().unwrap());
    let members: Vec<_> = graph["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pkg| {
            let manifest = Path::new(pkg["manifest_path"].as_str().unwrap());
            manifest
                .parent()
                .unwrap()
                .strip_prefix(root)
                .unwrap()
                .to_owned()
        })
        .collect();
    if let Some(route) = private_path(root) {
        panic!("public dependency reaches a private layer: {route}");
    }
    let files = misplaced(root, &members, target);
    assert!(
        files.is_empty(),
        "outside designated Rust directories: {files:?}"
    );
}

#[test]
fn catches_unbuilt_sources_and_directory_lookalikes() {
    let tree = tempfile::tempdir().unwrap();
    let root = tree.path();
    for file in [
        "loose.rs",
        "member/src_extra/file.rs",
        "other/src/lib.rs",
        "member/src/lib.rs",
        "member/tests/api.rs",
        "member/build.rs",
        "build/debug/generated.rs",
    ] {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
    assert_eq!(
        misplaced(root, &[PathBuf::from("member")], &root.join("build")),
        ["loose.rs", "member/src_extra/file.rs", "other/src/lib.rs"].map(PathBuf::from)
    );
}

#[test]
fn ignores_foreign_workspaces_but_keeps_owned_siblings_and_loose_sources() {
    let tree = tempfile::tempdir().unwrap();
    let root = tree.path();
    for dir in ["repo", "linked", "other", "vendored", "member", "loose"] {
        let path = root.join(dir);
        fs::create_dir(&path).unwrap();
        fs::write(path.join("misplaced.rs"), "fn broken(").unwrap();
    }
    fs::create_dir(root.join("repo/.git")).unwrap();
    fs::write(root.join("linked/.git"), "gitdir: elsewhere").unwrap();
    fs::write(root.join("other/Cargo.toml"), "[workspace]\n").unwrap();
    fs::write(root.join("vendored/.cargo-checksum.json"), "{}").unwrap();
    // A package manifest or a comment alone does not establish a separate workspace.
    fs::write(
        root.join("loose/Cargo.toml"),
        "# [workspace]\n[package]\nname = 'loose'\n",
    )
    .unwrap();
    assert_eq!(
        misplaced(root, &[PathBuf::from("member")], &root.join("target")),
        ["loose/misplaced.rs", "member/misplaced.rs"].map(PathBuf::from)
    );
}

// The framework checks direct declarations, including inactive targets. Here
// follow resolved normal and build edges on the host. A helper's own tests
// don't become dependencies of its callers.
fn private_path(root: &Path) -> Option<String> {
    let path = root.join("ckeletin-project.toml");
    if !path.try_exists().unwrap() {
        return None; // Scaffold defaults declare no public crates.
    }
    let config: toml::Table = fs::read_to_string(path).unwrap().parse().unwrap();
    let layers = config.get("layers")?.as_table().unwrap();
    let public = layers.get("public")?.as_array().unwrap();
    if public.is_empty() {
        return None;
    }

    let host = Command::new("rustc")
        .args(["--print", "host-tuple"])
        .output()
        .unwrap();
    assert!(host.status.success(), "rustc could not identify the host");
    let host = String::from_utf8(host.stdout).unwrap();
    let graph = metadata(root, &["--filter-platform", host.trim()]);
    workspace_path(root, layers, public, &graph)
}

fn workspace_path(
    root: &Path,
    layers: &toml::Table,
    public: &[toml::Value],
    graph: &Value,
) -> Option<String> {
    // Match configured directories to Cargo identities. Neither the directory
    // name nor the name used in an import has to be the package name.
    let members: BTreeSet<_> = graph["workspace_members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect();
    let mut names = BTreeMap::new();
    let mut ids = BTreeMap::new();
    for package in graph["packages"].as_array().unwrap() {
        let id = package["id"].as_str().unwrap();
        if members.contains(id) {
            names.insert(id, package["name"].as_str().unwrap());
            ids.insert(
                Path::new(package["manifest_path"].as_str().unwrap())
                    .canonicalize()
                    .unwrap(),
                id,
            );
        }
    }
    let member = |path: &toml::Value| {
        let manifest = root
            .join(path.as_str().unwrap())
            .join("Cargo.toml")
            .canonicalize()
            .unwrap();
        *ids.get(&manifest)
            .unwrap_or_else(|| panic!("layer outside Cargo workspace: {path}"))
    };
    let private: BTreeSet<_> = ["domain", "infrastructure", "cli"]
        .into_iter()
        .filter_map(|layer| layers.get(layer))
        .flat_map(|paths| paths.as_array().unwrap())
        .map(member)
        .collect();
    let nodes: BTreeMap<_, _> = graph["resolve"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| (node["id"].as_str().unwrap(), node))
        .collect();
    let mut pending: VecDeque<_> = public
        .iter()
        .map(member)
        .map(|id| (id, names[id].to_owned()))
        .collect();
    let mut visited = BTreeSet::new();
    while let Some((id, route)) = pending.pop_front() {
        if !visited.insert(id) {
            continue;
        }
        if private.contains(id) {
            return Some(route);
        }
        for dep in nodes[id]["deps"].as_array().unwrap() {
            let next = dep["pkg"].as_str().unwrap();
            if let Some(name) = names.get(next)
                && dep["dep_kinds"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|kind| kind["kind"] != "dev")
            {
                pending.push_back((next, format!("{route} -> {name}")));
            }
        }
    }
    None
}

// Run only the real gate in the fixture. Calling the detector directly
// would still pass if the gate ignored its result. A child also keeps the
// fixture's working directory local to this invocation.
fn assert_gate(root: &Path, rejection: Option<&str>) {
    let output = Command::new(std::env::current_exe().unwrap())
        .current_dir(root)
        .args([
            "--exact",
            "sources_belong_to_workspace_members",
            "--nocapture",
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    match rejection {
        Some(reason) => assert!(
            !output.status.success() && stderr.contains(reason),
            "expected rejection for {reason}, got {}\n{stdout}\n{stderr}",
            output.status
        ),
        None => assert!(
            output.status.success() && stdout.contains("1 passed"),
            "expected the workspace gate to run and pass, got {}\n{stdout}\n{stderr}",
            output.status
        ),
    }
}

#[test]
fn workspace_gate_rejects_private_paths_and_loose_sources() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['api','helper','logic']\nresolver='2'\n",
    )
    .unwrap();
    let package = |dir: &str, name: &str, deps: &str| {
        let member = root.join(dir);
        fs::create_dir_all(member.join("src")).unwrap();
        fs::write(member.join("src/lib.rs"), "").unwrap();
        fs::write(
            member.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n{deps}"),
        )
        .unwrap();
    };
    package(
        "api",
        "surface",
        "[dependencies]\nhelper={path='../helper'}",
    );
    package("logic", "domain", "");
    fs::write(
        root.join("ckeletin-project.toml"),
        "[layers]\npublic=['api']\ndomain=['logic']\n[allowlists]\npublic=['helper']\n",
    )
    .unwrap();
    for (section, reaches_private) in [
        ("dev-dependencies", false),
        ("dependencies", true),
        ("build-dependencies", true),
        ("target.'cfg(any())'.dependencies", false),
    ] {
        let dep = format!("[{section}]\nengine={{package='domain',path='../logic'}}");
        package("helper", "helper", &dep);
        assert!(
            Command::new(env!("CARGO"))
                .current_dir(root)
                .args(["generate-lockfile", "--offline"])
                .status()
                .unwrap()
                .success()
        );
        assert_gate(
            root,
            reaches_private.then_some(
                "public dependency reaches a private layer: surface -> helper -> domain",
            ),
        );
    }

    let loose = root.join("loose.rs");
    fs::write(&loose, "").unwrap();
    assert_gate(
        root,
        Some(r#"outside designated Rust directories: ["loose.rs"]"#),
    );
    fs::remove_file(loose).unwrap();
    assert_gate(root, None);
}
