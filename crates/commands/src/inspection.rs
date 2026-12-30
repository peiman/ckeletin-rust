//! Independent observations for the CLI tests. No catalog adapter types.
use crate::root::Cli;
use clap::{ArgAction, Command, CommandFactory};

pub struct VisibleFlag {
    pub long: String,
    pub required: bool,
    pub takes_value: bool,
}

#[derive(Default)]
pub struct VisibleCommand {
    pub path: Vec<String>,
    pub name: String,
    pub description: String,
    pub flags: Vec<VisibleFlag>,
    pub root_flags: Vec<VisibleFlag>,
    pub exits: Vec<VisibleFlag>,
    pub exit_commands: Vec<String>,
}

pub fn visible_commands() -> Vec<VisibleCommand> {
    let raw = Cli::command();
    let mut built = crate::parser(env!("CARGO_PKG_VERSION").to_owned());
    built.build();
    let mut commands = Vec::new();
    walk(&raw, &built, Vec::new(), &mut commands);
    commands
}

fn walk(raw: &Command, cmd: &Command, path: Vec<String>, commands: &mut Vec<VisibleCommand>) {
    let mut row = VisibleCommand {
        name: cmd.get_name().into(),
        description: cmd.get_about().map(ToString::to_string).unwrap_or_default(),
        path,
        ..Default::default()
    };
    for arg in cmd.get_arguments().filter(|a| !a.is_positional()) {
        let flag = VisibleFlag {
            long: arg
                .get_long()
                .unwrap_or_else(|| arg.get_id().as_str())
                .to_owned(),
            required: arg.is_required_set(),
            takes_value: arg.get_action().takes_values(),
        };
        match arg.get_action() {
            ArgAction::Help | ArgAction::HelpShort | ArgAction::HelpLong | ArgAction::Version => {
                if !arg.is_hide_set() {
                    row.exits.push(flag);
                }
            }
            _ if arg.is_global_set() && !row.path.is_empty() => (),
            _ if !arg.is_global_set() && row.path.is_empty() => {
                if !arg.is_hide_set() {
                    row.root_flags.push(flag);
                }
            }
            _ => row.flags.push(flag),
        }
    }
    for child in cmd.get_subcommands() {
        let name = child.get_name();
        if let Some(declared) = raw.get_subcommands().find(|c| c.get_name() == name) {
            let mut path = row.path.clone();
            path.push(name.to_owned());
            walk(declared, child, path, commands);
        } else if !child.is_hide_set() {
            row.exit_commands.push(name.to_owned());
        }
    }
    commands.push(row);
}
