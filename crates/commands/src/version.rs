//! `version` command — the worked example of consuming ckeletin's build-identity
//! primitive. It mirrors the `ping` idiom (a thin CLI handler rendering a
//! `Serialize + Display` type through `Output` in both human and JSON modes); the
//! difference is that `ping` teaches "your own domain type" while this teaches
//! "a framework primitive". The env reads in `current()` are deliberately
//! explicit — not hidden behind a macro — so an adopter can see exactly how the
//! values baked by `build.rs` are wired into [`BuildInfo`].

use infrastructure::build_info::{BuildInfo, UNKNOWN};
use infrastructure::output::{ExitError, Output};

/// Split the baked commit value into `(commit, dirty)`. `build.rs` bakes a bare
/// abbreviated SHA, optionally suffixed `-dirty` — both produced by ONE `git
/// describe` call, so commit and dirty can never disagree (the SH-004 lesson). A
/// hex SHA cannot itself end in `-dirty`, so the suffix is unambiguous.
fn split_commit_dirty(baked: &str) -> (&str, bool) {
    match baked.strip_suffix("-dirty") {
        Some(sha) => (sha, true),
        None => (baked, false),
    }
}

/// The executable supplies its own package version. This crate bakes the Git metadata.
///
/// `option_env!` (not `env!`) so a binary built WITHOUT the build script still
/// compiles and renders an honest "unknown" — never a fabricated commit.
pub fn current(package_version: &str) -> BuildInfo {
    let (commit, dirty) =
        split_commit_dirty(option_env!("CKELETIN_BUILD_COMMIT").unwrap_or(UNKNOWN));
    BuildInfo::new(
        package_version,
        commit,
        option_env!("CKELETIN_BUILD_DATE").unwrap_or(UNKNOWN),
        dirty,
    )
}

/// Execute the `version` command through the output pipeline.
///
/// `Err(ExitError::new(message, code))` chooses the non-zero process exit.
pub fn execute(output: &Output, build: &BuildInfo) -> Result<(), ExitError> {
    let command = crate::command_id(&["version"]);
    output.success_stdout(&command, build)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_clean_sha() {
        assert_eq!(split_commit_dirty("6e75184"), ("6e75184", false));
    }

    #[test]
    fn split_dirty_sha() {
        assert_eq!(split_commit_dirty("6e75184-dirty"), ("6e75184", true));
    }

    #[test]
    fn split_unknown_is_not_dirty() {
        // An unresolved build degrades to (unknown, not-dirty); the unknown commit
        // is itself the signal, and dirty is meaningless alongside it.
        assert_eq!(split_commit_dirty(UNKNOWN), (UNKNOWN, false));
    }

    #[test]
    fn current_uses_the_executable_version() {
        assert_eq!(current("1.2.3-example").version, "1.2.3-example");
    }
}
