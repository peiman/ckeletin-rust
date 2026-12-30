//! The catalog is derived from the parser's clap tree (CKSPEC-AGENT-006).
//! A traversal or rendering change can still drop a command. The CLI test
//! compares emitted paths with an independent walk of the parser.
//!
//! The `Catalog` types are the framework schema. The clap walk lives in
//! `.ckeletin/catalog-clap`, so a framework update replaces it. This file
//! calls that walk.

use clap::{Arg, ArgAction, Command as ClapCommand};
use infrastructure::catalog::Catalog;
use infrastructure::output::{ExitError, Output};
use serde::Serialize;

/// Derive the catalog from a clap command tree.
pub fn build(root: &ClapCommand) -> Catalog {
    ckeletin_catalog_clap::build(root)
}

// The core describes dispatch. Keep parser exits separate so callers never
// mistake help targets for commands that return a success envelope.
#[derive(Serialize)]
struct Discovery {
    #[serde(flatten)]
    catalog: Catalog,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    root_flags: Vec<Flag>,
    parser_exits: Vec<Exits>,
}

impl std::fmt::Display for Discovery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.catalog.fmt(f)
    }
}

#[derive(Serialize)]
struct Flag {
    long: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    short: Option<char>,
    required: bool,
    takes_value: bool,
    description: String,
}

fn flag(arg: &Arg) -> Flag {
    Flag {
        long: arg
            .get_long()
            .unwrap_or_else(|| arg.get_id().as_str())
            .to_owned(),
        short: arg.get_short(),
        required: arg.is_required_set(),
        takes_value: arg.get_action().takes_values(),
        description: arg.get_help().map(ToString::to_string).unwrap_or_default(),
    }
}

#[derive(Serialize)]
struct Exits {
    path: Vec<String>,
    flags: Vec<Flag>,
    commands: Vec<Catalog>,
}

fn exits(arg: &Arg) -> bool {
    matches!(
        arg.get_action(),
        ArgAction::Help | ArgAction::HelpShort | ArgAction::HelpLong | ArgAction::Version
    )
}

fn collect_exits(
    raw: &ClapCommand,
    built: &ClapCommand,
    path: &mut Vec<String>,
    rows: &mut Vec<Exits>,
) {
    let flags: Vec<_> = built
        .get_arguments()
        .filter(|arg| exits(arg) && !arg.is_hide_set())
        .map(flag)
        .collect();
    let mut commands = Vec::new();
    for child in built.get_subcommands() {
        if let Some(declared) = raw.find_subcommand(child.get_name()) {
            path.push(child.get_name().to_owned());
            collect_exits(declared, child, path, rows);
            path.pop();
        } else if !child.is_hide_set() {
            // clap creates the help subtree only during build. A declared
            // command named "help" stays in the normal dispatch catalog.
            commands.push(build(child));
        }
    }
    if !flags.is_empty() || !commands.is_empty() {
        rows.push(Exits {
            path: path.clone(),
            flags,
            commands,
        });
    }
}

fn discover(raw: &ClapCommand) -> Discovery {
    let mut built = raw.clone();
    built.build();
    let mut parser_exits = Vec::new();
    collect_exits(raw, &built, &mut Vec::new(), &mut parser_exits);
    let root_flags = built
        .get_arguments()
        .filter(|arg| {
            !arg.is_global_set() && !arg.is_positional() && !exits(arg) && !arg.is_hide_set()
        })
        .map(flag)
        .collect();
    Discovery {
        catalog: build(raw),
        root_flags,
        parser_exits,
    }
}

/// Execute the `catalog` command through the output pipeline.
///
/// `Err(ExitError::new(message, code))` chooses the non-zero process exit.
pub fn execute(output: &Output) -> Result<(), ExitError> {
    // Only the presence of a version affects clap's generated controls.
    let catalog = discover(&crate::parser(env!("CARGO_PKG_VERSION").to_owned()));
    let command = crate::command_id(&["catalog"]);
    output.success_stdout(&command, &catalog)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::root::Cli;
    use clap::CommandFactory;

    #[test]
    fn root_only_flag_is_not_inherited() {
        let raw = Cli::command().arg(Arg::new("profile").long("profile").required(true));
        let result = discover(&raw);
        assert!(
            result
                .root_flags
                .iter()
                .any(|f| f.long == "profile" && f.required && f.takes_value)
        );
        assert!(
            !result
                .catalog
                .global_flags
                .iter()
                .any(|f| f.long == "profile")
        );
        assert!(
            raw.clone()
                .try_get_matches_from(["demo", "--profile", "one", "ping"])
                .is_ok()
        );
        assert!(
            raw.try_get_matches_from(["demo", "ping", "--profile", "one"])
                .is_err()
        );
    }

    #[test]
    fn catalog_matches_the_command_tree() {
        let catalog = build(&Cli::command());

        // Name is non-empty and derived from the command (rename-stable: a
        // derived project renames it, so we don't hardcode the scaffold name).
        assert!(!catalog.name.is_empty());

        // Keep explicit smoke checks for the built-in commands.
        let names: Vec<&str> = catalog.commands.iter().map(|c| c.name.as_str()).collect();
        assert!(names.contains(&"ping"));
        assert!(names.contains(&"version"));
        assert!(names.contains(&"catalog"));

        // Required-core normalization: --output consumes a value, --verbose is a switch.
        let output = catalog
            .global_flags
            .iter()
            .find(|f| f.long == "output")
            .expect("output is a global flag");
        assert!(output.takes_value);
        let verbose = catalog
            .global_flags
            .iter()
            .find(|f| f.long == "verbose")
            .expect("verbose is a global flag");
        assert!(!verbose.takes_value);

        // --output is enumerated → optional possible_values derived.
        assert!(output.possible_values.contains(&"text".to_string()));

        // clap's auto --help is excluded.
        assert!(!catalog.global_flags.iter().any(|f| f.long == "help"));
    }
}
