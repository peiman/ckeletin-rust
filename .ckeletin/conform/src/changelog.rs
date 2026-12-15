//! Validate the upstream history in full, independent of review of its prose.
use std::collections::BTreeMap;

pub fn validate(text: &str) -> Result<(), String> {
    if !text.contains("Keep a Changelog") || !text.contains("Semantic Versioning") {
        return Err("missing changelog format or versioning policy".into());
    }
    let mut releases = Vec::new();
    let mut refs = BTreeMap::new();
    let mut previous = None;
    for line in text.lines() {
        if let Some((name, url)) = line.strip_prefix('[').and_then(|s| s.split_once("]: "))
            && (url.starts_with("https://") || url.starts_with("http://"))
            && refs.insert(name, url).is_some()
        {
            return Err(format!("duplicate reference {name}"));
        }
        if let Some(section) = line.strip_prefix("### ")
            && !matches!(
                section,
                "Added" | "Changed" | "Deprecated" | "Removed" | "Fixed" | "Security"
            )
        {
            return Err(format!("unknown section {section}"));
        }
        if !line.starts_with("## ") {
            continue;
        }
        if releases.is_empty() {
            if line != "## [Unreleased]" {
                return Err("Unreleased must come first".into());
            }
            releases.push("Unreleased");
            continue;
        }
        let (version, date) = line
            .strip_prefix("## [")
            .and_then(|s| s.split_once("] - "))
            .ok_or_else(|| format!("bad heading {line}"))?;
        if version.split('.').count() != 3
            || !version
                .split('.')
                .all(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()))
            || releases.contains(&version)
        {
            return Err(format!("bad or repeated release {version}"));
        }
        if date.len() != 10
            || date.parse::<toml::value::Datetime>().is_err()
            || previous.is_some_and(|p| date > p)
        {
            return Err(format!("invalid or out-of-order date at {line}"));
        }
        previous = Some(date);
        releases.push(version);
    }
    if releases.is_empty() {
        return Err("missing Unreleased section".into());
    }
    for (i, &version) in releases.iter().enumerate() {
        let url = refs
            .get(version)
            .ok_or_else(|| format!("missing link for {version}"))?;
        if let Some(older) = releases.get(i + 1) {
            let end = if i == 0 {
                "HEAD".to_string()
            } else {
                format!("v{version}")
            };
            if !url.ends_with(&format!("/compare/v{older}...{end}")) {
                return Err(format!("incorrect comparison for {version}"));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const GOOD: &str = "Keep a Changelog and Semantic Versioning
## [Unreleased]
## [1.1.0] - 2024-02-29
### Fixed
## [1.0.0] - 2024-01-01
### Added
[Unreleased]: https://example.com/compare/v1.1.0...HEAD
[1.1.0]: https://example.com/compare/v1.0.0...v1.1.0
[1.0.0]: https://example.com/releases/tag/v1.0.0
";
    #[test]
    fn checks_every_release() {
        validate(GOOD).unwrap();
        for (old, new) in [
            ("2024-02-29", "2024-02-30"),
            ("2024-02-29", "2023-02-29"),
            ("2024-01-01", "01/01/2024"),
            ("2024-01-01", "2025-01-01"),
            ("## [Unreleased]", ""),
            ("## [Unreleased]", "## [Unreleased]\n## [Unreleased]"),
            ("[1.1.0]:", "[2.0.0]:"),
            ("...v1.1.0", "...v1.0.0"),
            ("### Added", "### Miscellaneous"),
            ("Semantic Versioning", "Versions"),
            (
                "## [Unreleased]\n## [1.1.0] - 2024-02-29",
                "## [1.1.0] - 2024-02-29\n## [Unreleased]",
            ),
        ] {
            assert!(
                validate(&GOOD.replacen(old, new, 1)).is_err(),
                "{old} -> {new}"
            );
        }
    }
}
