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
    assert!(
        only_commands(deps),
        "unexpected executable dependencies: {deps:?}"
    );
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

fn only_commands(deps: &[Value]) -> bool {
    deps.iter()
        .filter(|d| d["kind"] != "dev")
        .map(|d| d["name"].as_str())
        .eq([Some("commands")])
}

#[test]
fn rejects_direct_domain_dependency() {
    let mut deps = vec![
        serde_json::json!({"name":"commands","kind":null}),
        serde_json::json!({"name":"domain","kind":"dev"}),
    ];
    assert!(only_commands(&deps));
    deps[1]["kind"] = Value::Null;
    assert!(!only_commands(&deps));
}

#[test]
fn entry_only_bootstraps() {
    assert!(
        bootstrap_only(include_str!("../src/main.rs")),
        "ARCH-006: main.rs should only pass application identity to commands and forward the status"
    );
}

#[test]
fn catches_work_inside_the_entry() {
    let source = r#"fn main() {
        // The command layer owns all decisions.
        std::process::exit(commands::run(env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"),));
    }"#;
    assert!(bootstrap_only(source));
    for statement in [
        "let _tax = 20 * 25 / 100;",
        r#"let _fast = std::env::var("MODE").is_ok();"#,
        "return;",
    ] {
        assert!(!bootstrap_only(&source.replacen(
            '{',
            &format!("{{ {statement}"),
            1
        )));
    }
    assert!(!bootstrap_only(
        &source.replace("CARGO_BIN_NAME", "CARGO_PKG_VERSION")
    ));
    assert!(!bootstrap_only(&source.replace("));", ") + 1);")));
}

// Compare syntax, including the exit expression and both identity arguments.
// Crate documentation does not participate in startup.
fn bootstrap_only(source: &str) -> bool {
    let Ok(mut actual) = syn::parse_file(source) else {
        return false;
    };
    actual.attrs.retain(|attr| !attr.path().is_ident("doc"));
    let expected: syn::File = syn::parse_quote! {
        fn main() {
            std::process::exit(commands::run(
                env!("CARGO_BIN_NAME"),
                env!("CARGO_PKG_VERSION"),
            ));
        }
    };
    actual == expected
}
