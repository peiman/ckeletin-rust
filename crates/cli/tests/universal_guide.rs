//! AGENT-001 checks the project guide independently of provider files.
use std::fs;
use std::process::Command;

#[test]
fn universal_guide_is_present() {
    // Cargo runs this integration test in the CLI member directory.
    let text = fs::read_to_string("../../AGENTS.md").expect("AGENT-001: cannot read AGENTS.md");
    assert!(!text.trim().is_empty(), "AGENT-001: empty AGENTS.md");
}

#[test]
fn rejects_missing_and_blank_guides() {
    // Exercise the real test in a disposable project without touching the checkout.
    let project = tempfile::tempdir().unwrap();
    let cli = project.path().join("crates/cli");
    fs::create_dir_all(&cli).unwrap();
    let path = project.path().join("AGENTS.md");
    for (content, valid) in [
        (None, false),
        (Some("## Usage\nRun just check."), true),
        (Some(""), false),
        (Some(" \t\r\n"), false),
        (Some("\u{00a0}\u{2003}"), false),
        (Some("See the build instructions."), true),
    ] {
        if let Some(text) = content {
            fs::write(&path, text).unwrap();
        }
        let output = Command::new(std::env::current_exe().unwrap())
            .current_dir(&cli)
            .args(["--exact", "universal_guide_is_present", "--nocapture"])
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stdout.contains("running 1 test"), "{stdout}\n{stderr}");
        assert_eq!(
            output.status.success(),
            valid,
            "{content:?}: {stdout}\n{stderr}"
        );
        if !valid {
            assert!(
                stderr.contains("AGENT-001") && stderr.contains("AGENTS.md"),
                "{stderr}"
            );
        }
    }
}
