//! ENF-004 checks the reference audit against the check recipe and commit hook.
//! A wiring check cannot establish which violations the tool catches.
use std::{fs, path::Path, process::Command};

#[test]
fn audit_distinguishes_check_from_commit_hooks() {
    let root = Path::new("../..");
    // `just init` removes the reference project's audit and mapping.
    if !root.join("conformance-mapping.toml").try_exists().unwrap() {
        return;
    }
    let audit = fs::read_to_string(root.join("CONFORMANCE.md")).unwrap();
    let rows = audit
        .split_once("## Enforcement Audit Table (CKSPEC-ENF-004)")
        .unwrap()
        .1
        .trim_start()
        .lines()
        .take_while(|line| line.starts_with('|'));
    // A name removed from both the table and mapping passes their comparison.
    // Keep an independent sample tied to the checks in this checkout.
    for (decision, check) in [
        (
            "Consumer identity",
            ".ckeletin/crate/tests/scaffold_leftover_guard.rs",
        ),
        ("Layered configuration", ".ckeletin/crate/src/config.rs"),
        ("Parser-derived catalog", "crates/cli/tests/cli.rs"),
        (
            "Framework ownership",
            ".ckeletin/crate/tests/update_mechanism.rs",
        ),
        (
            "Violation test drift guard",
            ".ckeletin/crate/tests/violation_drift_guard.rs",
        ),
    ] {
        let path = Path::new(check);
        assert!(root.join(path).is_file(), "missing {check}");
        let file = path.file_name().unwrap().to_str().unwrap();
        let row = rows
            .clone()
            .find(|line| line.split('|').nth(1).map(str::trim) == Some(decision))
            .unwrap_or_else(|| panic!("missing audit decision: {decision}"));
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(cells[2].contains(file), "{decision} should identify {file}");
        assert_eq!(cells[4], "Partial", "review the known limits of {decision}");
    }

    let claim = |decision, mechanism| {
        rows.clone().find_map(|line| {
            let mut cells = line.split('|').skip(1).map(str::trim);
            if cells.next()? == decision && cells.next()? == mechanism {
                Some((cells.next()?, cells.next()?))
            } else {
                None
            }
        })
    };

    let check = Command::new("just")
        .current_dir(root)
        .args(["--dry-run", "--color", "never", "check"])
        .output()
        .unwrap();
    let plan = String::from_utf8(check.stderr).unwrap();
    assert!(check.status.success(), "{plan}");
    assert!(
        plan.lines().any(|line| line == "cargo deny check"),
        "{plan}"
    );
    let workflow = fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
    let (_, job) = workflow.split_once("\n  check:").expect("CI check job");
    assert!(
        job.lines()
            .take_while(|line| line.is_empty() || line.starts_with("    "))
            .any(|line| line.trim() == "run: just check")
    );
    assert_eq!(
        claim("License + advisory scanning", "cargo-deny"),
        Some(("`just check` and CI", "Full"))
    );

    let hooks = fs::read_to_string(root.join("lefthook.yml")).unwrap();
    let (_, message) = hooks.split_once("\ncommit-msg:").expect("commit-msg hook");
    let mut body = message
        .lines()
        .take_while(|line| line.is_empty() || line.starts_with("  "))
        .map(str::trim)
        .skip_while(|line| *line != "conventional:");
    assert!(body.any(|line| line == "SUBJECT=$(head -1 {1})"));
    assert!(body.any(|line| line.starts_with(r#"if ! echo "$SUBJECT" | grep -qE "#)));
    assert!(body.any(|line| line == "exit 1"));
    assert_eq!(
        claim("Conventional commits", "lefthook"),
        Some(("commit-msg", "Partial"))
    );
}
