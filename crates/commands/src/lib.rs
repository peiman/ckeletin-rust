//! Parse arguments, dispatch commands and return the process exit code.

mod catalog;
mod ping;
mod root;
mod version;

use infrastructure::{
    build_info::BuildInfo,
    config::Config,
    logging::{self, LogConfig, LogGuard},
    output::{self, Output, OutputMode},
};

/// Independent parser observations for the CLI tests. Keep clap types here.
#[cfg(feature = "test-support")]
pub struct VisibleFlag {
    pub long: String,
    pub required: bool,
    pub takes_value: bool,
}

#[cfg(feature = "test-support")]
pub struct VisibleCommand {
    pub path: Vec<String>,
    pub flags: Vec<VisibleFlag>,
}

#[cfg(feature = "test-support")]
pub fn visible_commands() -> Vec<VisibleCommand> {
    use clap::{ArgAction, CommandFactory};

    fn walk(cmd: &clap::Command, path: Vec<String>, commands: &mut Vec<VisibleCommand>) {
        let flags = cmd
            .get_arguments()
            .filter(|arg| !arg.is_hide_set() && arg.is_global_set() == path.is_empty())
            .filter(|arg| {
                !matches!(
                    arg.get_action(),
                    ArgAction::Help
                        | ArgAction::HelpShort
                        | ArgAction::HelpLong
                        | ArgAction::Version
                )
            })
            .filter_map(|arg| {
                Some(VisibleFlag {
                    long: arg.get_long()?.to_owned(),
                    required: arg.is_required_set(),
                    takes_value: arg.get_action().takes_values(),
                })
            })
            .collect();
        for child in cmd.get_subcommands().filter(|child| !child.is_hide_set()) {
            let mut child_path = path.clone();
            child_path.push(child.get_name().to_owned());
            walk(child, child_path, commands);
        }
        commands.push(VisibleCommand { path, flags });
    }

    let mut commands = Vec::new();
    walk(&root::Cli::command(), Vec::new(), &mut commands);
    commands
}

/// JSON shape comes from `[output] envelope` in ckeletin-project.toml.
/// A missing table keeps the total envelope.
fn output_mode(json_mode: bool) -> OutputMode {
    if json_mode {
        OutputMode::Json
    } else {
        OutputMode::Human
    }
}

/// Use the executable's name and package version for this invocation.
pub fn run(binary: &str, package_version: &str) -> i32 {
    let build = version::current(package_version);
    // Parse CLI args first — we need to know the output format
    // before we can route errors correctly.
    let cli = parse_args(&build);

    // Capture the subcommand name BEFORE moving `cli` into run_inner,
    // so the error envelope can identify which subcommand failed
    // (CKSPEC-OUT-003). Earned 2026-04-22 — prior versions hardcoded
    // "init", producing `{"command":"init"}` for every failing
    // subcommand regardless of which one was running.
    let cmd_name = subcommand_name(&cli.command);

    // Stash the explicit CLI flag before moving cli, so error rendering
    // can reapply the same precedence rules as the inner function.
    let explicit_output = cli.output.clone();

    match run_inner(cli, binary, &build) {
        Ok((_guard, ())) => {
            // _guard holds the LogGuard for its lifetime here, ensuring the
            // audit worker flushes when run() returns. Success exits 0.
            0
        }
        Err(RunError::PreConfig { error }) => {
            // The initializer renames this prefix along with the one at Config::load.
            render_failure(
                &cmd_name,
                &explicit_output,
                Config::json_from_env("CKELETIN_"),
                error.as_ref(),
            )
        }
        Err(RunError::LogInitFailed {
            error,
            json_mode: resolved_json_mode,
        }) => {
            // Logging init failed after config load. json_mode is known from
            // config; no guard exists so the error event won't be shadow-logged
            // (inherent: the audit infrastructure itself failed to start).
            render_failure(
                &cmd_name,
                &explicit_output,
                resolved_json_mode,
                error.as_ref(),
            )
        }
        Err(RunError::PostConfig {
            guard: _guard,
            error,
            json_mode: resolved_json_mode,
        }) => {
            // CKSPEC-OUT-002: errors in JSON mode MUST be JSON envelopes on stdout.
            // Errors in human mode go to stderr. The process exits with the code
            // the command chose.
            // CKSPEC-OUT-003: the envelope MUST identify the failing subcommand.
            //
            // The guard is held here through error rendering, so the audit worker
            // is alive when Output::error emits its shadow-log event (CKSPEC-OUT-004).
            // Guard drops when this match arm's scope ends — AFTER output.error completes.
            render_failure(
                &cmd_name,
                &explicit_output,
                resolved_json_mode,
                error.as_ref(),
            )
        }
    }
}

/// Render one error and return the process exit the command chose.
///
/// Machine-readable mode writes status `error`. The code is non-zero
/// (CKSPEC-OUT-002). clap's own exit for help, version, and usage happens
/// in [`parse_args`], before this runs.
fn render_failure(
    cmd_name: &str,
    explicit_output: &Option<root::OutputFormat>,
    config_json: bool,
    error: &(dyn std::error::Error + 'static),
) -> i32 {
    let json_mode = resolve_output_mode(explicit_output, config_json);
    // If project configuration itself failed, fall back to the full envelope.
    let mode = output_mode(json_mode);
    let output = Output::from_project_dir(mode.clone(), std::path::Path::new("."))
        .unwrap_or_else(|_| Output::new(mode));
    let code = failure_code(error);
    let _ = output.error(
        cmd_name,
        &error.to_string(),
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    );
    code
}

/// Non-zero exit for an error. A code that would disagree with status `error`
/// becomes [`output::EXIT_FAILURE`].
fn failure_code(error: &(dyn std::error::Error + 'static)) -> i32 {
    let code = output::exit_code_of(error);
    if output::status_agrees(&output::Status::Error, code) {
        code
    } else {
        output::EXIT_FAILURE
    }
}

/// Errors from run_inner, carrying the LogGuard when available so the
/// outer run() can render the error while the audit worker is still alive.
enum RunError {
    /// Error occurred before config was loaded (e.g., config file not found).
    /// Only the explicit output flag and environment are available.
    PreConfig { error: Box<dyn std::error::Error> },
    /// Logging initialization failed (config was loaded but the log file
    /// couldn't be created). json_mode is known from config; no guard exists.
    LogInitFailed {
        error: Box<dyn std::error::Error>,
        /// Resolved json_mode (flag OR config.json) for the error renderer.
        json_mode: bool,
    },
    /// Error occurred after logging was initialized. The guard must be held
    /// through error rendering so the output.error shadow-log event reaches
    /// the audit file (CKSPEC-OUT-004).
    PostConfig {
        guard: LogGuard,
        error: Box<dyn std::error::Error>,
        /// Resolved json_mode (flag OR config.json) for the error renderer.
        json_mode: bool,
    },
}

/// Resolve the final output mode from the explicit CLI flag and config/env json flag.
///
/// Precedence (SSOT — computed ONCE here, not separately in run and run_inner):
/// 1. Explicit `--output text` → human (overrides config/env in both directions).
/// 2. Explicit `--output json` → JSON.
/// 3. `config_json` (from config file or CKELETIN_JSON env) → JSON.
/// 4. Default → human.
fn resolve_output_mode(explicit: &Option<root::OutputFormat>, config_json: bool) -> bool {
    match explicit {
        Some(root::OutputFormat::Json) => true,
        Some(root::OutputFormat::Text) => false, // explicit text overrides config/env
        None => config_json,
    }
}

/// Parse args, injecting the runtime build-identity line as clap's `--version`
/// output. Keeps `BuildInfo::version_line()` the single formatter (SSOT) while
/// `--version` surfaces the baked commit/date/dirty. clap's `get_matches()` and
/// `Error::exit` handle `--version` / `--help` / parse errors by exiting.
fn parse_args(build: &BuildInfo) -> root::Cli {
    use clap::{CommandFactory, FromArgMatches};
    let matches = root::Cli::command()
        .version(build.version_line())
        .get_matches();
    match root::Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(e) => e.exit(),
    }
}

/// Envelope command id for this binary: the path without the program name.
pub(crate) fn command_id(words: &[&str]) -> String {
    output::command_id(root::APP_NAME, words)
}

/// Map a parsed `Commands` variant to its envelope id. A plain `match` so
/// adding a new subcommand is a compile error here until a name is assigned
/// — no silent "init" fallback. These commands are top-level, so the id is
/// the name alone (CKSPEC-OUT-003).
fn subcommand_name(command: &root::Commands) -> String {
    let word = match command {
        root::Commands::Ping => "ping",
        root::Commands::Version => "version",
        root::Commands::Catalog => "catalog",
    };
    command_id(&[word])
}

/// Inner run. On success returns `(LogGuard, ())` — the guard is returned to
/// the caller so it outlives the entire run() scope. On failure returns
/// `RunError`, which for post-config failures also carries the guard so the
/// outer run() can render the error while the audit worker is still alive
/// (fixing the CKSPEC-OUT-004 gap where error events were dropped because the
/// guard died before Output::error ran).
fn run_inner(cli: root::Cli, binary: &str, build: &BuildInfo) -> Result<(LogGuard, ()), RunError> {
    // A failed load must not prevent the caller from reading the output override.
    let config = Config::load(cli.config.as_deref(), "CKELETIN_")
        .map_err(|e| RunError::PreConfig { error: e })?;

    // Determine output mode ONCE (SSOT). Explicit CLI flag wins both directions;
    // config.json (from the file or environment) is the fallback.
    let json_mode = resolve_output_mode(&cli.output, config.json);

    // Determine log level: --verbose overrides config
    let log_level = if cli.verbose {
        "debug".to_string()
    } else {
        config.log_level.clone()
    };

    // Audit log (CKSPEC-OUT-004) is on by default; --no-audit turns it off for
    // this run. The path is resolved to a stable per-user location (default
    // ~/.config/<app>/logs/app.log) so it doesn't depend on the cwd.
    let audit_enabled = config.log_file_enabled && !cli.no_audit;
    let audit_path =
        logging::resolve_audit_path(&config.log_file_path, &config.log_location, binary);

    // Capture the first-run condition before the logger creates the directory.
    let notice = audit_path.parent()
        .filter(|dir| audit_enabled && !json_mode && !dir.as_os_str().is_empty() && logging::path_is_missing(dir))
        .map(|dir| {
            let file = audit_path.file_name().unwrap_or_default().to_string_lossy();
            format!(
                "note: writing audit logs under {}/ (files named {file}.<date>); \
                 this notice won't repeat; disable with --no-audit or log_file_enabled=false in config",
                dir.display()
            )
        });

    // Initialize logging — suppress stderr in JSON mode for clean output.
    // A logging init failure happens AFTER config load, so json_mode is
    // known. We don't have a guard yet (init failed), but we know the
    // correct json_mode for the error envelope. Map to PreConfig but
    // with json_mode captured via explicit_output for the outer handler.
    //
    // NOTE: For logging init failures, the guard doesn't exist, so the
    // error envelope's shadow-log event will NOT reach an audit file
    // (no worker is running). This is inherent — the audit infrastructure
    // failed to start — and documented as acceptable.
    let log_config = LogConfig {
        console_level: if json_mode {
            "off".to_string()
        } else {
            log_level
        },
        file_enabled: audit_enabled,
        file_path: audit_path.to_string_lossy().into_owned(),
        file_level: config.log_file_level.clone(),
        file_best_effort: config.log_file_best_effort,
    };
    // Use a temporary LogGuard-shaped error that carries json_mode so
    // the outer handler can render the error in the correct mode even
    // though no actual guard was created.
    let guard = logging::init(&log_config).map_err(|e| RunError::LogInitFailed {
        error: e,
        json_mode,
    })?;

    let output = match Output::from_project_dir(output_mode(json_mode), std::path::Path::new(".")) {
        Ok(output) => output,
        Err(message) => {
            return Err(RunError::PostConfig {
                guard,
                error: message.into(),
                json_mode,
            });
        }
    };

    if let Some(text) = notice {
        // A closed status stream must not panic or claim delivery. The command
        // still determines the exit code, just as on subsequent runs.
        let _ = output.message(
            &subcommand_name(&cli.command),
            &text,
            &mut std::io::stderr(),
        );
    }

    // Dispatch to command handler. On failure, wrap the error as PostConfig so
    // the caller receives the guard alongside the error — keeping the audit
    // worker alive through error rendering (CKSPEC-OUT-004 fix).
    let dispatch_result = match cli.command {
        root::Commands::Ping => ping::execute(&output).map_err(|e| Box::new(e) as _),
        root::Commands::Version => version::execute(&output, build).map_err(|e| Box::new(e) as _),
        root::Commands::Catalog => catalog::execute(&output).map_err(|e| Box::new(e) as _),
    };

    match dispatch_result {
        Ok(()) => Ok((guard, ())),
        Err(error) => Err(RunError::PostConfig {
            guard,
            error,
            json_mode,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_level_command_id_is_the_name_alone() {
        assert_eq!(command_id(&["ping"]), "ping");
        assert_eq!(command_id(&["version"]), "version");
        assert_eq!(command_id(&["catalog"]), "catalog");
        assert_eq!(command_id(&[root::APP_NAME, "ping"]), "ping");
        assert_eq!(subcommand_name(&root::Commands::Ping), "ping");
        assert_eq!(subcommand_name(&root::Commands::Version), "version");
        assert_eq!(subcommand_name(&root::Commands::Catalog), "catalog");
    }

    #[test]
    fn failure_code_returns_the_code_the_command_chose() {
        let chosen = output::ExitError::new("missing person", 4);
        let boxed: Box<dyn std::error::Error> = Box::new(chosen);
        assert_eq!(failure_code(boxed.as_ref()), 4);

        let zero = output::ExitError::new("no", 0);
        assert_eq!(failure_code(&zero), output::EXIT_FAILURE);

        let plain = std::io::Error::other("disk full");
        assert_eq!(failure_code(&plain), output::EXIT_FAILURE);
        assert!(output::status_agrees(&output::Status::Success, 0));
        assert!(output::status_agrees(
            &output::Status::Error,
            failure_code(boxed.as_ref())
        ));
    }
}
