//! ARCH-007. Cargo does not report loose files that no target builds.
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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
                    && !path.join(".git").exists()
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
