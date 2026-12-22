//! The catalog is derived from the parser's clap tree (CKSPEC-AGENT-006).
//! A traversal or rendering change can still drop a command. The CLI test
//! compares emitted paths with an independent walk of the parser.
//!
//! The `Catalog` types are the framework schema. The clap walk lives in
//! `.ckeletin/catalog-clap`, so a framework update replaces it. This file
//! calls that walk.

use clap::{Command as ClapCommand, CommandFactory};
use infrastructure::catalog::Catalog;
use infrastructure::output::{ExitError, Output};

use crate::root::Cli;

/// Derive the catalog from a clap command tree.
pub fn build(root: &ClapCommand) -> Catalog {
    ckeletin_catalog_clap::build(root)
}

/// Execute the `catalog` command through the output pipeline.
///
/// `Err(ExitError::new(message, code))` chooses the non-zero process exit.
pub fn execute(output: &Output) -> Result<(), ExitError> {
    let catalog = build(&Cli::command());
    let command = crate::command_id(&["catalog"]);
    output.success_stdout(&command, &catalog)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
