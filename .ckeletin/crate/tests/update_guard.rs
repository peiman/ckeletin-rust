// OUT-005 exception: test skip-signal writes to stderr are legitimate test-harness
// communication (not library output). The Output struct cannot be used here.
#![allow(clippy::print_stderr)]
//! Framework-update self-guard test.
//!
//! `just ckeletin-update`, `ckeletin-update-dry-run`, and
//! `ckeletin-update-check-compatibility` must refuse to run against the
//! ckeletin-rust *upstream* repo itself — pulling the framework into the repo
//! that produces it is meaningless (it would add a `ckeletin-upstream` remote
//! pointing at itself and re-checkout its own `.ckeletin/`). This mirrors
//! ckeletin-go's `task ckeletin:update` guard, which compares the go.mod module
//! path to the upstream module. Rust checks the actual
//! workspace package repository, ignoring comments and similarly named projects.
//!
//! The harness copies the scaffold to a temp dir WITHOUT `.git` and runs the
//! recipes there. The guard short-circuits before any git command, so a guarded
//! recipe exits 0 with the upstream message; an unguarded one would fall through
//! to `git …` and fail. The check is therefore hermetic — no network, no remote
//! mutation of the real repo — and fast (no cargo build is reached).

use std::process::Command;

/// Workspace root (parent of `.ckeletin/crate/`).
fn workspace_root() -> String {
    let manifest_dir = env!("CARGO_MANIFEST_DIR"); // .ckeletin/crate
    std::path::Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .unwrap()
        .to_str()
        .unwrap()
        .to_string()
}

fn have(cmd: &str) -> bool {
    Command::new(cmd)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[test]
fn update_recipes_refuse_to_run_on_upstream_repo() {
    // These recipes are `just`-driven; the canonical test entry (`just check`)
    // and CI both have `just` installed. Skip visibly under a bare `cargo test`
    // on a machine without it rather than reporting a false failure.
    // When CI=true, skip is a test failure — the tools must be present on CI.
    if !have("just") || !have("rsync") {
        let ci = std::env::var("CI").unwrap_or_default();
        if ci == "true" {
            panic!("FAIL update_guard: `just`/`rsync` are required on CI (CI=true)");
        }
        eprintln!("SKIP update_guard: `just`/`rsync` not on PATH (set CI=true to fail)");
        return;
    }

    let root = workspace_root();

    // Only the reference tree ships this fixture. A credit in a consumer
    // manifest must never activate reference-only tests during an upgrade.
    if !std::path::Path::new(&root)
        .join("conformance/requirements.json")
        .is_file()
    {
        eprintln!("SKIP update_guard: not the ckeletin-rust upstream repo (derived project)");
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let project_dir = tmp.path().join("upstream-copy");

    // Copy the scaffold WITHOUT .git (so the guard, which runs before any git
    // command, is the only thing that can let the recipe succeed) and without
    // target (speed).
    let status = Command::new("rsync")
        .args([
            "-a",
            "--exclude=.git",
            "--exclude=target",
            &format!("{root}/"),
            project_dir.to_str().unwrap(),
        ])
        .status()
        .expect("rsync failed");
    assert!(status.success(), "rsync copy failed");

    // The copy keeps the upstream repository, so every update recipe must
    // detect "this is upstream" and bail cleanly.
    for recipe in [
        "ckeletin-update",
        "ckeletin-update-dry-run",
        "ckeletin-update-check-compatibility",
    ] {
        let out = Command::new("just")
            .arg(recipe)
            .current_dir(&project_dir)
            .output()
            .unwrap_or_else(|e| panic!("failed to run `just {recipe}`: {e}"));

        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);

        assert!(
            out.status.success(),
            "`just {recipe}` should exit 0 on the upstream repo (guard short-circuit), \
             but it failed.\nstdout: {stdout}\nstderr: {stderr}"
        );
        assert!(
            stdout.contains("upstream repository itself"),
            "`just {recipe}` should print the upstream-guard message.\nstdout: {stdout}\nstderr: {stderr}"
        );
        // The guard must fire BEFORE touching git remotes — there is no .git in
        // the copy, so any git fallthrough would have surfaced in stderr.
        assert!(
            !stderr.contains("not a git repository") && !stderr.contains("fatal:"),
            "`just {recipe}` reached a git command instead of short-circuiting.\nstderr: {stderr}"
        );
    }

    // ckeletin-check-update json: guard must emit JSON, not prose, when json
    // format is requested — so an autonomous agent can reliably parse the output.
    let out = Command::new("just")
        .args(["ckeletin-check-update", "json"])
        .current_dir(&project_dir)
        .output()
        .unwrap_or_else(|e| panic!("failed to run `just ckeletin-check-update json`: {e}"));

    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(
        out.status.success(),
        "`just ckeletin-check-update json` should exit 0 on upstream repo.\nstdout: {stdout}\nstderr: {stderr}"
    );
    let parsed: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap_or_else(|e| {
        panic!(
            "`just ckeletin-check-update json` guard must emit JSON on upstream repo, got: {stdout:?}\nerr: {e}"
        )
    });
    assert_eq!(
        parsed["applicable"], false,
        "JSON guard must set applicable:false, got: {parsed}"
    );
    assert!(
        parsed["reason"].is_string(),
        "JSON guard must include a reason field, got: {parsed}"
    );
}

#[test]
fn repository_examples_do_not_identify_the_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let script = std::path::PathBuf::from(workspace_root())
        .join(".ckeletin/scripts/workspace-repository.sh");
    let upstream = "https://github.com/peiman/ckeletin-rust";
    let consumer = format!("{upstream}-next");
    for (real, example) in [(upstream, consumer.as_str()), (consumer.as_str(), upstream)] {
        for quote in ["'''", r#"""""#] {
            let text = format!(
                "[workspace.package]\nrepository = '{real}'\ndescription = {quote}\n[workspace.package]\nrepository = '{example}'\n{quote}\n"
            );
            std::fs::write(dir.path().join("Cargo.toml"), text).unwrap();
            let result = Command::new("bash")
                .arg(&script)
                .current_dir(dir.path())
                .output()
                .unwrap();
            assert!(result.status.success(), "{result:?}");
            assert_eq!(String::from_utf8(result.stdout).unwrap().trim(), real);
        }
    }
}
