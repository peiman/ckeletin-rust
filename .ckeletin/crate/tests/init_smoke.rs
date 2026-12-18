//! Init smoke test — copies the scaffold to a temp directory, runs init,
//! and verifies the result is a committed git repo whose full test suite
//! passes.
//!
//! This is the most important test in the scaffold. If it passes, new
//! projects work out of the box. If it fails, `just init` is broken.
//!
//! Regression guard for https://github.com/peiman/ckeletin-rust/issues/1:
//!   - init MUST leave a project that COMPILES. It keeps the `ping` worked
//!     example (matching the ckeletin-go scaffold) rather than stripping the
//!     only subcommand and leaving an empty `Commands` enum that the entry
//!     point cannot match exhaustively.
//!   - init MUST leave a project that is a git repo tagged `v0.0.0`.
//!
//! Crucially it runs `cargo test --workspace` on the initialized project.
//! init.sh's own verification uses `cargo check --workspace --all-targets`
//! (lib, bin, AND test targets), so a broken integration-test file is caught
//! immediately rather than waiting for the user's first `just check`. This
//! test adds the extra guarantee of actually RUNNING the tests, not just
//! compiling them.
//!
//! Ignored by default because it's slow (a full from-scratch build of the
//! initialized project). Wired into CI as a dedicated job and runnable
//! locally via `just init-smoke`.
//!
//! Run explicitly: cargo test -p ckeletin --test init_smoke -- --ignored

use std::process::Command;

/// Find the workspace root (parent of .ckeletin/crate/).
fn workspace_root() -> String {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    // manifest_dir is .ckeletin/crate, workspace root is two levels up
    std::path::Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .unwrap()
        .to_str()
        .unwrap()
        .to_string()
}

#[test]
#[ignore] // slow — run explicitly or via the CI init-smoke job
fn init_produces_committed_compilable_project() {
    let root = workspace_root();
    let tmp = tempfile::tempdir().unwrap();
    let project_dir = tmp.path().join("testproject");

    // Copy the scaffold (excluding .git and target).
    let status = Command::new("rsync")
        .args([
            "-a",
            "--exclude=.git",
            "--exclude=target",
            &format!("{}/", root),
            project_dir.to_str().unwrap(),
        ])
        .status()
        .expect("rsync failed");
    assert!(status.success(), "rsync copy failed");

    // Initialize as "testproject". init.sh supplies a process-local git
    // identity when the caller did not export one. Clear any inherited
    // identity so this asserts the fallback, not the host's gitconfig.
    let init = Command::new("bash")
        .arg(".ckeletin/scripts/init.sh")
        .arg("testproject")
        .current_dir(&project_dir)
        .env_remove("GIT_AUTHOR_NAME")
        .env_remove("GIT_AUTHOR_EMAIL")
        .env_remove("GIT_COMMITTER_NAME")
        .env_remove("GIT_COMMITTER_EMAIL")
        .output()
        .expect("init.sh failed to execute");

    assert!(
        init.status.success(),
        "init.sh failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&init.stdout),
        String::from_utf8_lossy(&init.stderr),
    );

    // init MUST leave a git repo with the initial v0.0.0 tag — not an
    // un-versioned, un-committed directory.
    assert!(
        project_dir.join(".git").is_dir(),
        "init.sh did not initialize a git repository"
    );
    let tags = Command::new("git")
        .args(["tag", "--list"])
        .current_dir(&project_dir)
        .output()
        .expect("git tag failed");
    assert!(
        String::from_utf8_lossy(&tags.stdout).contains("v0.0.0"),
        "init.sh did not create the v0.0.0 tag"
    );
    let author = Command::new("git")
        .args(["log", "-1", "--format=%an"])
        .current_dir(&project_dir)
        .output()
        .expect("git log failed");
    assert_eq!(
        String::from_utf8_lossy(&author.stdout).trim(),
        "ckeletin-init",
        "init.sh must commit as ckeletin-init when the caller sets no identity"
    );
    let local_name = Command::new("git")
        .args(["config", "--local", "--get", "user.name"])
        .current_dir(&project_dir)
        .output()
        .expect("git config failed");
    assert!(
        !local_name.status.success(),
        "init.sh must not write user.name into the new repository"
    );

    // No stale "ckeletin-rust" references in project source.
    let grep = Command::new("grep")
        .args([
            "-r",
            "ckeletin-rust",
            "--include=*.rs",
            "--include=*.toml",
            "crates/",
        ])
        .current_dir(&project_dir)
        .output()
        .unwrap();
    let stale = String::from_utf8_lossy(&grep.stdout);
    assert!(
        stale.is_empty(),
        "Found stale 'ckeletin-rust' references after init:\n{stale}"
    );

    // The binary name was patched. The doctor checks the prefix below.
    let cli_toml = std::fs::read_to_string(project_dir.join("crates/cli/Cargo.toml")).unwrap();
    assert!(
        cli_toml.contains("name = \"testproject\""),
        "Binary name not set in cli/Cargo.toml"
    );

    // The worked-example `ping` command is KEPT (renamed), matching the
    // ckeletin-go scaffold. Stripping it to an empty `Commands` enum is what
    // produced a non-compiling project in issue #1.
    assert!(
        project_dir.join("crates/domain/src/ping.rs").exists(),
        "ping.rs (worked example) should be retained after init"
    );

    // Export boundary (spec issue #30 / FB-002): init MUST strip ckeletin-rust's
    // OWN upstream-only artifacts so a derived project never presents inherited
    // reference-impl truth as its own. Generated conformance evidence
    // (regenerable; `just conform` no-ops in a consumer) and framework
    // working-docs must be gone after init.
    for rel in ["README.md", "AGENTS.md", "CLAUDE.md"] {
        let doc = std::fs::read_to_string(project_dir.join(rel)).unwrap();
        assert!(doc.lines().next().unwrap().contains("testproject"), "{rel}");
        assert!(!doc.contains("CONFORMANCE.md"), "{rel}");
    }
    let guide = std::fs::read_to_string(project_dir.join("AGENTS.md")).unwrap();
    assert!(guide.contains("Adding a New Command") && guide.contains("just check"));
    let release =
        std::fs::read_to_string(project_dir.join(".github/workflows/release.yml")).unwrap();
    assert!(
        release
            .contains("if: github.repository == 'peiman/ckeletin-rust'\n        run: just conform")
    );
    assert!(release.contains("!(github.repository == 'peiman/ckeletin-rust')"));
    assert!(release.contains("Reference conformance verified nothing"));
    assert!(release.contains("Verify tag matches CARGO_PKG_VERSION"));
    for rel in [
        "SHOWCASE.md",
        "logo/ckeletin-rust-banner.png",
        "CONFORMANCE.md",
        "conformance-mapping.toml",
        "conformance-report.json",
        "conformance",
        "docs",
    ] {
        assert!(
            !project_dir.join(rel).exists(),
            "init.sh left upstream-only artifact `{rel}` in the derived project"
        );
    }
    let leftover_docs: Vec<String> = std::fs::read_dir(&project_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| {
            n.ends_with(".md")
                && (n.starts_with("code-review-")
                    || n.starts_with("consumer-feedback-")
                    || n.starts_with("dogfooding-feedback-"))
        })
        .collect();
    assert!(
        leftover_docs.is_empty(),
        "init.sh left upstream-only working docs in the derived project: {leftover_docs:?}"
    );
    // The consumer-owned config seam and the framework dir MUST survive.
    assert!(
        project_dir.join("ckeletin-project.toml").exists(),
        "ckeletin-project.toml (consumer-owned) must survive init"
    );
    assert!(
        project_dir.join(".ckeletin").is_dir(),
        ".ckeletin (framework-owned) must survive init"
    );

    // Scaffold-leftover guard: the initialized project has no upstream
    // fingerprint, so it runs in consumer mode. Assert ZERO leftovers remain
    // in functional files — this catches any scaffolded file that init.sh
    // forgot to substitute AND any new file that bakes in the scaffold's
    // identity without a derivation. This gate makes "scaffold gained a new
    // identity-bearing functional file that nothing substitutes or derives"
    // a PR-time failure in THIS repo. If this assertion fires, fix the
    // leftover (derivation preferred, init.sh substitution second) until it
    // is green — do not weaken the scan.
    let scan_result = ckeletin::scaffold_scan::scan_for_leftovers(&project_dir);
    match &scan_result {
        ckeletin::scaffold_scan::ScanOutcome::Upstream => {
            panic!(
                "scaffold_scan reported Upstream for the initialized project — init.sh must have failed to rewrite the upstream slug in Cargo.toml"
            );
        }
        ckeletin::scaffold_scan::ScanOutcome::Leftovers(hits) => {
            let report = hits.join("\n  ");
            panic!(
                "scaffold-leftover guard: the initialized project still contains \
                 `ckeletin-rust` literals in functional files. Fix init.sh or \
                 switch the file to a derivation-based approach:\n  {report}"
            );
        }
        ckeletin::scaffold_scan::ScanOutcome::Clean => {
            // No leftovers — gate passes.
        }
    }

    // The strongest signal: the initialized project's full test suite
    // compiles and passes. This compiles test targets — which init.sh's own
    // `cargo check` does not exercise — so a mangled integration-test file
    // cannot slip through to the user.
    let test = Command::new("cargo")
        .args(["test", "--workspace"])
        .current_dir(&project_dir)
        .output()
        .expect("cargo test failed to execute");
    assert!(
        test.status.success(),
        "initialized project's test suite failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&test.stdout),
        String::from_utf8_lossy(&test.stderr),
    );

    // A consumer can version its executable independently of the workspace.
    // Exercise the flag and both renderings of the version command.
    let independent = cli_toml.replacen(
        "\nversion.workspace = true",
        "\nversion = \"1.2.3-testproject\"",
        1,
    );
    assert_ne!(independent, cli_toml);
    std::fs::write(project_dir.join("crates/cli/Cargo.toml"), independent).unwrap();
    let versions = Command::new("cargo")
        .args(["test", "-p", "cli", "--test", "cli"])
        .current_dir(&project_dir)
        .output()
        .unwrap();
    assert!(
        versions.status.success(),
        "independent CLI version failed:\n{}\n{}",
        String::from_utf8_lossy(&versions.stdout),
        String::from_utf8_lossy(&versions.stderr),
    );

    // The doctor must resolve the initialized application's own prefix.
    let audit = project_dir.join("testproject-audit.log");
    let resolved = Command::new("python3")
        .arg(".ckeletin/scripts/audit-log-path.py")
        .env("TESTPROJECT_LOG_FILE_PATH", &audit)
        .current_dir(&project_dir)
        .output()
        .unwrap();
    assert!(
        resolved.status.success(),
        "{}",
        String::from_utf8_lossy(&resolved.stderr)
    );
    assert_eq!(
        String::from_utf8(resolved.stdout).unwrap().trim(),
        audit.to_str().unwrap()
    );

    check_public_import(&project_dir);
}

/// Check the exact same source on both sides of the dependency boundary.
fn check_public_import(project: &std::path::Path) {
    let public = project.join("crates/shared");
    let cases = public.join("tests/violations");
    std::fs::create_dir_all(&cases).unwrap();
    std::fs::create_dir_all(public.join("src")).unwrap();
    std::fs::write(public.join("src/lib.rs"), "").unwrap();
    std::fs::copy(
        project.join(".ckeletin/tests/violations/public_imports_cli.rs"),
        cases.join("public_imports_cli.rs"),
    )
    .unwrap();
    let workspace = project.join("Cargo.toml");
    let source = std::fs::read_to_string(&workspace).unwrap();
    let mut cargo: toml::Table = source.parse().unwrap();
    cargo
        .get_mut("workspace")
        .unwrap()
        .get_mut("members")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .push("crates/shared".into());
    std::fs::write(workspace, toml::to_string(&cargo).unwrap()).unwrap();
    let settings = project.join("ckeletin-project.toml");
    let config = std::fs::read_to_string(&settings).unwrap();
    std::fs::write(
        settings,
        config.replace("\n[layers]\n", "\n[layers]\npublic = [\"crates/shared\"]\n"),
    )
    .unwrap();
    let manifest = public.join("Cargo.toml");
    let package = r#"[package]
name = "shared"
version = "0.1.0"
edition = "2024"
[[test]]
name = "probe"
path = "tests/violations/public_imports_cli.rs"
"#;
    std::fs::write(&manifest, package).unwrap();
    let cargo = |args: &[&str]| {
        Command::new("cargo")
            .args(args)
            .current_dir(project)
            .output()
            .unwrap()
    };
    let check = [
        "check", "--color", "never", "-p", "shared", "--test", "probe",
    ];
    let guards = [
        "test",
        "-p",
        "ckeletin",
        "--test",
        "arch_allowlist",
        "--test",
        "violation_drift_guard",
    ];
    let before = cargo(&guards);
    assert!(before.status.success(), "{before:?}");
    let denied = cargo(&check);
    let error = String::from_utf8_lossy(&denied.stderr);
    assert!(
        !denied.status.success()
            && error.contains("error[E0432]")
            && error.contains("unresolved import `commands`"),
        "{error}"
    );

    std::fs::write(
        manifest,
        format!("{package}\n[dependencies]\ncommands = {{ path = \"../commands\" }}\n"),
    )
    .unwrap();
    let allowed = cargo(&check);
    assert!(allowed.status.success(), "{allowed:?}");
    let violation = cargo(&guards);
    assert!(
        !violation.status.success()
            && String::from_utf8_lossy(&violation.stdout)
                .contains("private layer crate(s) {\"commands\"}"),
        "{violation:?}"
    );
}
