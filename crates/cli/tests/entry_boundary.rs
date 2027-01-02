//! The executable starts the command library. It cannot parse flags itself.
use serde_json::Value;
use std::process::Command;

fn metadata() -> Value {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--locked", "--no-deps", "--format-version=1"])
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
fn entry_depends_on_commands_and_nothing_depends_on_entry() {
    let graph = metadata();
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
    assert_eq!(targets(entry, "lib"), 0);
    let deps = package(entry)["dependencies"].as_array().unwrap();
    assert!(
        only_commands(deps),
        "unexpected executable dependencies: {deps:?}"
    );
    assert_eq!(targets(entry, "bin"), 1);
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
    // Run the real check against Cargo metadata. A predicate-only test stays
    // green if the launcher check stops using the predicate.
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path();
    std::fs::create_dir(root.join("src")).unwrap();
    std::fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
    for name in ["commands", "domain"] {
        let dir = root.join(name);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/lib.rs"), "").unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n"),
        )
        .unwrap();
    }

    let gate = "entry_depends_on_commands_and_nothing_depends_on_entry";
    for (section, allowed) in [("dev-dependencies", true), ("dependencies", false)] {
        let manifest = format!(
            "[workspace]\n[package]\nname='cli'\nversion='0.1.0'\nedition='2024'\n\
             [dependencies.commands]\npath='commands'\n[{section}.domain]\npath='domain'\n"
        );
        std::fs::write(root.join("Cargo.toml"), manifest).unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .current_dir(root)
            .args(["--exact", gate, "--nocapture", "--color", "never"])
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let expected = if allowed { "ok" } else { "FAILED" };
        assert!(
            output.status.success() == allowed
                && stdout.contains(&format!("test {gate} ... {expected}"))
                && (allowed || stderr.contains("unexpected executable dependencies:")),
            "expected {expected} for {section}, got {}\n{stdout}\n{stderr}",
            output.status
        );
    }
}

fn binary_source(targets: &[Value]) -> String {
    let mut bins = targets.iter().filter(|target| target["kind"][0] == "bin");
    let bin = bins.next().expect("ARCH-006: missing binary target");
    assert!(bins.next().is_none(), "ARCH-006: expected a single binary");
    let path = bin["src_path"]
        .as_str()
        .expect("missing binary source path");
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("cannot read {path}: {error}"))
}

#[test]
fn entry_only_bootstraps() {
    let graph = metadata();
    let entry = graph["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|package| package["name"] == env!("CARGO_PKG_NAME"))
        .unwrap();
    let source = binary_source(entry["targets"].as_array().unwrap());
    assert!(
        bootstrap_only(&source),
        "ARCH-006: the binary should only pass application identity to commands and forward the status"
    );
}

#[test]
fn checks_the_declared_binary_even_when_main_rs_remains() {
    let dir = tempfile::tempdir().unwrap();
    let default = dir.path().join("main.rs");
    let actual = dir.path().join("application.rs");
    let bootstrap = r#"fn main() {
        std::process::exit(commands::run(env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"),));
    }"#;
    std::fs::write(&default, bootstrap).unwrap();
    std::fs::write(&actual, "fn main() { let _tax = 20 * 25 / 100; }").unwrap();
    let targets = [
        serde_json::json!({"kind":["test"], "src_path":default}),
        serde_json::json!({"kind":["bin"], "src_path":actual}),
    ];
    assert!(!bootstrap_only(&binary_source(&targets)));
    std::fs::write(&actual, bootstrap).unwrap();
    assert!(bootstrap_only(&binary_source(&targets)));
}

#[test]
fn catches_work_inside_the_entry() {
    let source = r#"fn main() {
        // The command layer owns all decisions.
        std::process::exit(commands::run(env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"),));
    }"#;
    for entry in [source.to_owned(), source.replace("));", "))")] {
        assert!(bootstrap_only(&entry));
        for statement in [
            "let _tax = 20 * 25 / 100;",
            r#"let _fast = std::env::var("MODE").is_ok();"#,
            "return;",
        ] {
            assert!(!bootstrap_only(&entry.replacen(
                '{',
                &format!("{{ {statement}"),
                1
            )));
        }
        assert!(!bootstrap_only(
            &entry.replace("CARGO_BIN_NAME", "CARGO_PKG_VERSION")
        ));
        assert!(!bootstrap_only(&entry.replace("))", ") + 1)")));
        assert!(!bootstrap_only(&entry.replace("))", ") * 0)")));
    }
}

// Compare syntax, including the exit expression and both identity arguments.
// Crate documentation does not participate in startup.
fn bootstrap_only(source: &str) -> bool {
    let Ok(mut actual) = syn::parse_file(source) else {
        return false;
    };
    actual.attrs.retain(|attr| !attr.path().is_ident("doc"));
    // exit diverges, so the final call can also be the body's tail expression.
    if let [syn::Item::Fn(main)] = actual.items.as_mut_slice()
        && let [syn::Stmt::Expr(_, semi)] = main.block.stmts.as_mut_slice()
    {
        *semi = Some(Default::default());
    }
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
