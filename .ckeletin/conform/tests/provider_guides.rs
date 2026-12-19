use std::{fs, path::Path};

#[test]
fn provider_guides_point_to_project_guide() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // Derived projects can opt out of this provider.
    if root.join("conformance-mapping.toml").is_file() {
        assert!(root.join("CLAUDE.md").is_file());
    }
    assert_eq!(
        violations(&root),
        Vec::<String>::new(),
        "AGENT-003: invalid AGENTS.md pointer"
    );
}

#[test]
fn rejects_broken_provider_pointers() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let name = "CLAUDE.md";
    fs::write(root.join("AGENTS.md"), "# Project").unwrap();
    assert!(violations(root).is_empty());
    for (text, valid) in [
        ("[AGENTS.md](https://example.org/project/AGENTS.md)", true),
        ("@AGENTS.md\n\n```\n[AGENTS.md](retired.md)\n```", true),
        ("[Guide](AGENTS.md)\n<!-- [AGENTS.md](retired.md) -->", true),
        ("[Guide](./AGENTS.md#commands)", true),
        ("[AGENTS.md](old.md)", false),
        ("@AGENTS.md\n[AGENTS.md](old.md)", false),
        ("[AGENTS.md][x]\n\n[x]: old.md", false),
        ("[Guide][x]\n\n[x]: <AGENTS.md> \"Guide\"", true),
        ("See the project guide", false),
        ("@AGENTS.md", true),
    ] {
        fs::write(root.join(name), text).unwrap();
        assert_eq!(violations(root).is_empty(), valid, "{text}");
    }
    fs::create_dir(root.join(".github")).unwrap();
    let nested = ".github/copilot-instructions.md";
    fs::write(root.join(nested), "[AGENTS.md](AGENTS.md)").unwrap();
    assert_eq!(violations(root), [nested]);
    fs::write(root.join(nested), "[Guide](../AGENTS.md)").unwrap();
    assert!(violations(root).is_empty());
    fs::remove_file(root.join("AGENTS.md")).unwrap();
    assert!(!violations(root).is_empty());
}

// Check direct links, reference links and imports. Other citation formats
// and the quality of the instructions still need editorial review.
fn broken_pointer(text: &str, expected: &str) -> bool {
    if !text.contains("AGENTS.md") {
        return true;
    }
    let examples = regex::Regex::new(r"(?s)<!--.*?-->|```.*?```|~~~.*?~~~").unwrap();
    let visible = examples.replace_all(text, "");
    let text = visible.as_ref();
    let definitions = regex::Regex::new(r"(?m)^ {0,3}\[([^\]\n]+)\]:[ \t]*<?([^>\s]+)").unwrap();
    let links =
        regex::Regex::new(r"(?m)\[([^\]\n]*)\](?:\([ \t]*<?([^>\s)]*)|\[([^\]\n]*)\])|^\s*@(\S+)")
            .unwrap();
    let mut refs = std::collections::HashMap::new();
    for def in definitions.captures_iter(text) {
        refs.entry(def[1].to_lowercase())
            .or_insert(def.get(2).unwrap().as_str());
    }
    links.captures_iter(text).any(|link| {
        let label = link.get(1).map_or("", |m| m.as_str());
        let target = if let Some(id) = link.get(3) {
            let key = if id.is_empty() { label } else { id.as_str() };
            refs.get(&key.to_lowercase()).copied().unwrap_or("")
        } else {
            link.get(2).or_else(|| link.get(4)).unwrap().as_str()
        };
        let file = target.split('#').next().unwrap();
        if file.contains("://") || file.starts_with("//") {
            return false;
        }
        (label.trim_matches('`') == "AGENTS.md" || file.rsplit('/').next() == Some("AGENTS.md"))
            && file.strip_prefix("./").unwrap_or(file) != expected
    })
}

fn violations(root: &Path) -> Vec<String> {
    if !fs::read_to_string(root.join("AGENTS.md")).is_ok_and(|s| !s.trim().is_empty()) {
        return vec!["AGENTS.md".into()];
    }
    let mut failures = vec![];
    for name in [
        "CLAUDE.md",
        "GEMINI.md",
        ".cursorrules",
        ".github/copilot-instructions.md",
    ] {
        let path = root.join(name);
        if path.try_exists().unwrap() {
            let expected = if name.starts_with(".github/") {
                "../AGENTS.md"
            } else {
                "AGENTS.md"
            };
            if broken_pointer(&fs::read_to_string(path).unwrap(), expected) {
                failures.push(name.into());
            }
        }
    }
    failures
}
