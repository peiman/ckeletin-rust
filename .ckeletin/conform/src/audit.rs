//! Check this reference project's audit against decisions named outside the table.
use std::collections::BTreeSet;

const HEADING: &str = "## Enforcement Audit Table (CKSPEC-ENF-004)";
const COLUMNS: [&str; 6] = [
    "Decision",
    "Mechanism",
    "Level",
    "Status",
    "Violation Test",
    "Gap",
];

pub(super) fn check(text: &str, mapping: &super::Mapping) -> Result<(), String> {
    let decisions = mapping.requirements.iter().flat_map(|(id, row)| {
        id.starts_with("CKSPEC-ARCH-")
            .then_some(row.title.as_str())
            .into_iter()
            .chain(row.audit_decisions.iter().map(String::as_str))
    });
    validate(text, decisions)
}

// The report uses one section with a six-column pipe table. Examples and comments
// must not stand in for the maintained section.
fn section(text: &str) -> Result<std::str::Lines<'_>, String> {
    let mut lines = text.lines();
    let mut found = None;
    let mut fence: Option<&str> = None;
    let mut comment = false;
    while let Some(line) = lines.next() {
        let line = line.trim_end();
        let trimmed = line.trim_start();
        if let Some(marker) = fence {
            if trimmed.starts_with(marker) && trimmed.trim_start_matches(&marker[..1]).is_empty() {
                fence = None;
            }
        } else if comment || trimmed.starts_with("<!--") {
            comment = !trimmed.contains("-->");
        } else if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let width = trimmed.len() - trimmed.trim_start_matches(&trimmed[..1]).len();
            fence = Some(&trimmed[..width]);
        } else if line == HEADING {
            if found.is_some() {
                return Err("duplicate audit table heading".into());
            }
            found = Some(lines.clone());
        }
    }
    found.ok_or_else(|| "missing audit table heading".into())
}

fn cells(line: &str) -> Result<[&str; 6], String> {
    line.trim()
        .strip_prefix('|')
        .and_then(|row| row.strip_suffix('|'))
        .and_then(|row| {
            row.split('|')
                .map(str::trim)
                .collect::<Vec<_>>()
                .try_into()
                .ok()
        })
        .ok_or_else(|| format!("expected six audit columns in {line:?}"))
}

fn present(value: &str) -> bool {
    !matches!(value, "" | "—" | "-" | "N/A" | "TODO")
}

// Cells are already trimmed. Check only standalone markers in evidence fields.
// Whether prose identifies the right tool, responsibility and reason needs review.
fn has_evidence(value: &str) -> bool {
    let upper = value.to_ascii_uppercase();
    present(&upper) && !matches!(upper.as_str(), "–" | "TBD")
}

fn validate<'a>(text: &str, decisions: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
    let mut expected = BTreeSet::new();
    for name in decisions {
        if !present(name.trim()) || !expected.insert(name.trim()) {
            return Err(format!("blank or duplicate decision in mapping: {name:?}"));
        }
    }
    let mut lines = section(text)?.skip_while(|line| line.trim().is_empty());
    if cells(lines.next().unwrap_or_default())? != COLUMNS {
        return Err("unexpected audit table columns".into());
    }
    for cell in cells(lines.next().unwrap_or_default())? {
        let dashes = cell.trim_matches(':');
        if dashes.is_empty() || !dashes.bytes().all(|c| c == b'-') {
            return Err("invalid audit table divider".into());
        }
    }
    let mut seen = BTreeSet::new();
    for line in lines.take_while(|line| !line.trim().is_empty()) {
        let [name, mechanism, level, status, _, gap] = cells(line)?;
        if !seen.insert(name) {
            return Err(format!("duplicate audit decision: {name}"));
        }
        if !expected.remove(name) {
            return Err(format!("unregistered audit decision: {name}"));
        }
        if !has_evidence(mechanism) {
            return Err(format!("{name}: missing mechanism"));
        }
        if !present(level) {
            return Err(format!("{name}: missing enforcement level"));
        }
        let manual = matches!(level, "honor system" | "honor-system");
        if manual != (status == "Honor-system") {
            return Err(format!(
                "{name}: status {status:?} contradicts level {level:?}"
            ));
        }
        match status {
            "Full" => (),
            "Partial" | "Honor-system" if has_evidence(gap) => (),
            "Partial" | "Honor-system" => return Err(format!("{name}: missing gap")),
            _ => return Err(format!("{name}: unknown enforcement status {status:?}")),
        }
    }
    if !expected.is_empty() {
        return Err(format!("missing audit decisions: {expected:?}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "## Enforcement Audit Table (CKSPEC-ENF-004)

| Decision | Mechanism | Level | Status | Violation Test | Gap |
|----------|-----------|-------|--------|----------------|-----|
| Layers | Cargo | compiler | Full | trybuild | — |
| Review | Maintainer | honor system | Honor-system | — | Intent requires review |
| Scope | Metadata | test | Partial | fixture | Feature selection |";

    fn check(text: &str) -> Result<(), String> {
        validate(text, ["Layers", "Review", "Scope"])
    }

    #[test]
    fn rejects_missing_or_substituted_decisions() {
        let header = "Spec v0.20.0\n48 requirements\n";
        for (text, reason) in [
            (header.to_owned(), "audit table"),
            (format!("{header}~~~md\n{TABLE}\n~~~"), "audit table"),
            (format!("<!--\n{TABLE}\n-->"), "audit table"),
            (TABLE.replace("| Review |", "| Layers |"), "duplicate"),
            (TABLE.replace("| Review |", "| Unknown |"), "Unknown"),
            (TABLE.split("| Scope |").next().unwrap().to_owned(), "Scope"),
            (TABLE.replace("| Status |", "| Area |"), "columns"),
            (TABLE.replace("| compiler |", ""), "columns"),
            (format!("{TABLE}\n\n{TABLE}"), "duplicate"),
        ] {
            let error = check(&text).unwrap_err();
            assert!(error.contains(reason), "{reason}: {error}");
        }
        check(TABLE).unwrap();
    }

    #[test]
    fn distinguishes_enforcement_from_scope_and_checks_gaps() {
        for (from, to, reason) in [
            ("Full", "Workspace", "status"),
            ("Honor-system", "Full", "status"),
            ("Full", "Honor-system", "status"),
            ("Full", "Automated", "status"),
            ("Honor-system", "—", "status"),
            ("Cargo", " ", "mechanism"),
            ("compiler", "—", "level"),
            ("Intent requires review", "—", "gap"),
            ("Feature selection", " ", "gap"),
        ] {
            let error = check(&TABLE.replace(from, to)).unwrap_err();
            assert!(error.contains(reason), "{reason}: {error}");
        }
        for marker in [" TBD ", "tBd", "tOdO", "n/a", "—", "-", "–", " "] {
            for (field, reason) in [
                ("Cargo", "Layers: missing mechanism"),
                ("Metadata", "Scope: missing mechanism"),
                ("Feature selection", "Scope: missing gap"),
                ("Intent requires review", "Review: missing gap"),
            ] {
                assert_eq!(
                    check(&TABLE.replace(field, marker)),
                    Err(reason.to_owned()),
                    "{field}: {marker:?}"
                );
            }
        }
        // Explanations still require review. A word inside a sentence is not a placeholder.
        check(&TABLE.replace("Feature selection", "Review TODO comments")).unwrap();
        check(&TABLE.replace('\n', "\r\n")).unwrap();
        check(&TABLE.replace(" | ", "|")).unwrap();
        check(TABLE).unwrap();
    }
}
