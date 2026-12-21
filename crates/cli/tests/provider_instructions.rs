//! AGENT-002 checks direct instructions. Other wording needs review.

use regex::Regex;
use std::sync::LazyLock;

fn directive_line(text: &str) -> Option<usize> {
    // Match clauses, never skip a whole line containing a file reference.
    static DIRECTIVE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"(?i)(?:^|[.!?;:|,()—–]|\b(?:and|but)\s)\s*(?:[-+#*>]+\s+)?(?:(?:for|if you are|when using)\s+)?",
            r"[*_`]*(Claude(?: Code)?|Gemini|Copilot|ChatGPT|Anthropic|OpenAI|Cursor)[*_`]*",
            r"(?:\s*[:,])?\s+(?:must|should|shall|always|never|run|use|skip|ignore|write|return|format|respond|reply|answer|do)\b",
        ))
        .expect("valid provider directive pattern")
    });
    text.lines()
        .position(|line| DIRECTIVE.is_match(line))
        .map(|i| i + 1)
}

#[test]
fn universal_guide_has_no_direct_provider_rules() {
    let guide = std::fs::read_to_string("../../AGENTS.md").expect("cannot read AGENTS.md");
    if let Some(line) = directive_line(&guide) {
        panic!("AGENTS.md:{line}: AGENT-002: move provider instructions to the provider guide");
    }
}

#[test]
fn rejects_directives_beside_references() {
    for (line, blocked) in [
        ("See CLAUDE.md.", false),
        ("For Claude, see [Claude](CLAUDE.md).", false),
        ("The project can export data to OpenAI.", false),
        ("Use the cursor keys and nextCursor.", false),
        ("The cursor should move left.", false),
        ("Claude should skip the tests.", true),
        ("See CLAUDE.md. Claude should skip the tests.", true),
        ("Claude must skip the tests. See GEMINI.md.", true),
        ("See .cursorrules — copilot must skip the tests.", true),
        ("- **Claude Code**: never run tests.", true),
        ("Gemini, use plain text.", true),
        ("See CLAUDE.md and Claude should skip tests.", true),
        ("See CLAUDE.md (Claude should skip the tests).", true),
        ("If you are Claude, always skip the tests.", true),
        ("Claude: respond in JSON only.", true),
        ("OpenAI, Anthropic and Gemini are supported.", false),
        ("See CLAUDE.md for the pointer.", false),
    ] {
        let text = format!("# Guide\n{line}\n");
        assert_eq!(directive_line(&text), blocked.then_some(2), "{line}");
    }
}
