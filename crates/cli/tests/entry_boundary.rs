//! The executable starts the command library. It cannot parse flags itself.
use serde_json::Value;
use std::process::Command;

#[test]
fn entry_depends_on_commands_and_nothing_depends_on_entry() {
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
    let packages = graph["packages"].as_array().unwrap();
    let entry = env!("CARGO_PKG_NAME");
    let package = |name: &str| packages.iter().find(|p| p["name"] == name).unwrap();
    let targets = |name: &str, kind: &str| {
        package(name)["targets"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| t["kind"][0] == kind)
            .count()
    };
    assert_eq!(targets(entry, "bin"), 1);
    assert_eq!(targets(entry, "lib"), 0);
    let deps = package(entry)["dependencies"].as_array().unwrap();
    let production: Vec<_> = deps
        .iter()
        .filter(|d| d["kind"] != "dev")
        .map(|d| d["name"].as_str().unwrap())
        .collect();
    assert_eq!(production, ["commands"]);
    assert_eq!(targets("commands", "lib"), 1);
    assert_eq!(targets("commands", "bin"), 0);
    for pkg in packages {
        for dep in pkg["dependencies"].as_array().unwrap() {
            assert_ne!(
                dep["name"], entry,
                "{} depends on the executable",
                pkg["name"]
            );
        }
    }
}
