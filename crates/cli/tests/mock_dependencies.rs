//! TEST-003 checks a specific list of packages. Other design choices need review.
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Deserialize)]
struct Lockfile {
    package: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
}

fn mock_packages(lock: &str) -> Vec<String> {
    let lock: Lockfile = toml::from_str(lock).expect("expected a Cargo lockfile");
    assert!(!lock.package.is_empty(), "expected locked packages");
    lock.package
        .into_iter()
        .map(|p| p.name)
        .filter(|name| matches!(name.as_str(), "mockall" | "mockito" | "wiremock" | "double"))
        .collect()
}

#[test]
fn workspace_uses_no_known_mock_packages() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    let found = mock_packages(&fs::read_to_string(path).expect("read workspace Cargo.lock"));
    assert!(found.is_empty(), "TEST-003 mock packages: {found:?}");
}

#[test]
fn checks_exact_package_names_only() {
    let lock = r#"
        # mockito
        [[package]]
        name = "double-ended"
        dependencies = ["mockall_derive"]
        [[package]]
        name = "wiremock-client"
    "#;
    assert!(mock_packages(lock).is_empty());
    for name in ["mockall", "mockito", "wiremock", "double"] {
        let violation = format!("{lock}\n[[package]]\nname = '{name}'\n");
        assert_eq!(mock_packages(&violation), [name]);
    }
}
