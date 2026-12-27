use std::{fs, process::Command};

#[test]
fn rejects_an_incomplete_audit_before_replacing_the_report() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let write = |name: &str, body: &str| fs::write(root.join(name), body).unwrap();
    fs::create_dir(root.join("conformance")).unwrap();
    write(
        "conformance/requirements.json",
        r#"{
        "content_sha256":"fixture", "spec_version":"0.20.0",
        "requirements":[{"id":"CKSPEC-ARCH-001"},{"id":"CKSPEC-ENF-001"}]
    }"#,
    );
    write(
        "conformance-mapping.toml",
        r#"spec_version = "0.20.0"
[requirements.CKSPEC-ARCH-001]
title = "Layers"
status = "declared"
enforcement_level = "honor-system"
evidence = "Code review"
violation_evidence = "Maintainers review boundaries."
[requirements.CKSPEC-ENF-001]
title = "Enforcement"
status = "declared"
enforcement_level = "honor-system"
evidence = "Code review"
violation_evidence = "Maintainers review scope."
audit_decisions = ["Scope"]
"#,
    );
    write(
        "CHANGELOG.md",
        "Keep a Changelog and Semantic Versioning
## [Unreleased]
## [1.0.0] - 2025-01-01
### Added

[Unreleased]: https://example.com/compare/v1.0.0...HEAD
[1.0.0]: https://example.com/releases/tag/v1.0.0\n",
    );

    let run = |arg| {
        Command::new(env!("CARGO_BIN_EXE_conform"))
            .current_dir(root)
            .arg(arg)
            .output()
            .unwrap()
    };
    let header = "# Spec v0.20.0\n2 requirements\n\n## Enforcement Audit Table (CKSPEC-ENF-004)\n\n\
        | Decision | Mechanism | Level | Status | Violation Test | Gap |\n\
        |---|---|---|---|---|---|\n";
    let layers = "| Layers | Cargo | compiler | Full | trybuild | — |\n";
    let scope = "| Scope | Review | honor system | Honor-system | — | Human judgment |\n";
    let document = |rows: &str| write("CONFORMANCE.md", &format!("{header}{rows}"));
    let report = root.join("conformance-report.json");
    for (row, missing) in [(scope, "Layers"), (layers, "Scope")] {
        document(row);
        write("conformance-report.json", "previous");
        let result = run("--report");
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(missing),
            "{result:?}"
        );
        assert_eq!(fs::read_to_string(&report).unwrap(), "previous");
        let result = run("--json");
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        let error: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert!(error["error"].as_str().unwrap().contains(missing));
    }
    document(&format!("{layers}{scope}"));
    let out = run("--report");
    assert!(out.status.success(), "{out:?}");
    let out = run("--json");
    assert!(out.status.success(), "{out:?}");
}
