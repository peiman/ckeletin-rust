//! ARCH-007. Cargo does not report loose files that no target builds.
use serde_json::Value;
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

#[test]
fn sources_belong_to_workspace_members() {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--locked", "--no-deps", "--format-version=1"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let graph: Value = serde_json::from_slice(&output.stdout).unwrap();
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
