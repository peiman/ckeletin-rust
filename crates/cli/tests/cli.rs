use assert_cmd::Command;
use predicates::prelude::*;

/// Parse the stdout bytes from an assert_cmd assertion as a `serde_json::Value`.
/// Panics with a clear message if parsing fails — makes test failures readable.
fn parse_json_stdout(output: &assert_cmd::assert::Assert) -> serde_json::Value {
    let bytes = output.get_output().stdout.clone();
    serde_json::from_slice(&bytes).unwrap_or_else(|e| {
        panic!(
            "stdout is not valid JSON ({}): {}",
            e,
            String::from_utf8_lossy(&bytes)
        )
    })
}

fn cmd() -> Command {
    let mut c = Command::cargo_bin("ckeletin-rust").unwrap();
    // These tests don't care about the audit log; disable it so runs don't
    // write into the developer's real ~/.config dir. Audit-specific tests opt
    // back in via `audit_cmd`, redirecting the log to a temp dir.
    c.arg("--no-audit");
    c
}

/// A command with audit logging ENABLED but its base dir (XDG config home)
/// redirected into `xdg`, so the default `~/.config/<app>/logs` lands in a
/// temp dir instead of the developer's real config dir.
fn audit_cmd(xdg: &std::path::Path) -> Command {
    let mut c = Command::cargo_bin("ckeletin-rust").unwrap();
    c.env("XDG_CONFIG_HOME", xdg);
    c
}

#[test]
fn help_shows_usage() {
    cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("ckeletin-rust"));
}

#[test]
fn help_exits_zero_as_plain_text() {
    // OUT-002 exemption: clap exits 0 for help before run(), not as an envelope.
    let assert = cmd().arg("--help").assert().code(0);
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        !stdout.contains("\"status\""),
        "help stays plain text, got {stdout}"
    );
}

#[test]
fn version_flag_exits_zero_as_plain_text() {
    let assert = cmd().arg("--version").assert().code(0);
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        !stdout.contains("\"status\""),
        "--version stays plain text, got {stdout}"
    );
    assert!(!stdout.is_empty(), "version text must be present");
}

#[test]
fn usage_error_exits_two_as_plain_text() {
    // OUT-002 exemption: clap exits 2 for usage before run(), even if --output json
    // is present. The text is not an envelope.
    let assert = cmd()
        .args(["--output", "json", "--not-a-real-flag"])
        .assert()
        .code(2);
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        !stdout.contains("\"status\""),
        "usage errors stay plain text, got {stdout}"
    );
}

#[test]
fn unknown_subcommand_exits_two_as_plain_text() {
    let assert = cmd().args(["--output", "json", "nope"]).assert().code(2);
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        !stdout.contains("\"status\""),
        "unknown command stays plain text, got {stdout}"
    );
}

#[test]
fn version_command_human_mode() {
    cmd()
        .arg("version")
        .assert()
        .success()
        .stdout(predicate::str::starts_with(format!(
            "{}, commit ",
            env!("CARGO_PKG_VERSION")
        )))
        .stdout(predicate::str::contains("built"));
}

#[test]
fn version_command_json_has_fields() {
    let assert = cmd()
        .args(["--output", "json", "version"])
        .assert()
        .success();
    let v = parse_json_stdout(&assert);
    assert_eq!(
        v["command"], "version",
        "envelope command must be \"version\""
    );
    assert_eq!(v["data"]["version"], env!("CARGO_PKG_VERSION"));
    assert!(
        v["data"]["commit"].is_string(),
        "data.commit must be a string"
    );
    assert!(v["data"]["date"].is_string(), "data.date must be a string");
    if v["data"]["commit"] == "unknown" {
        assert_eq!(v["data"]["dirty"], "unknown");
    } else {
        assert!(v["data"]["dirty"].is_boolean());
    }
}

#[test]
fn version_flag_surfaces_build_identity() {
    // `--version` renders BuildInfo::version_line() (the single formatter),
    // injected at runtime in the command parser.
    cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("commit"));
}

#[test]
fn version_shows_version() {
    // Derive the expected version from the crate so this doesn't break on the
    // first version bump.
    cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            " {}, commit ",
            env!("CARGO_PKG_VERSION")
        )));
}

#[test]
fn ping_human_mode() {
    cmd()
        .arg("ping")
        .assert()
        .success()
        .stdout(predicate::str::contains("Pong! ckeletin-rust is alive"));
}

#[test]
fn ping_json_mode_has_success_status() {
    let assert = cmd().args(["--output", "json", "ping"]).assert().code(0);
    let v = parse_json_stdout(&assert);
    assert_eq!(v["status"], "success");
    assert_eq!(v["command"], "ping");
}

#[test]
fn ping_json_mode_has_command_name() {
    let assert = cmd().args(["--output", "json", "ping"]).assert().success();
    let v = parse_json_stdout(&assert);
    assert_eq!(v["command"], "ping");
}

#[test]
fn ping_json_mode_has_data() {
    let assert = cmd().args(["--output", "json", "ping"]).assert().success();
    let v = parse_json_stdout(&assert);
    assert_eq!(
        v["data"]["message"], "ckeletin-rust is alive",
        "ping data.message must be the alive string"
    );
}

#[test]
fn ping_json_mode_no_stderr_noise() {
    cmd()
        .args(["--output", "json", "ping"])
        .assert()
        .success()
        .stderr(predicate::str::is_empty());
}

#[test]
fn no_subcommand_shows_error() {
    cmd().assert().failure();
}

#[test]
fn unknown_subcommand_fails() {
    cmd().arg("nonexistent").assert().failure();
}

// ── Error path tests (robustness) ─────────────────────────────

#[test]
fn json_mode_bad_config_produces_json_error_on_stdout() {
    // CKSPEC-OUT-002: errors in JSON mode MUST be JSON envelopes on stdout
    let assert = cmd()
        .args([
            "--output",
            "json",
            "--config",
            "/nonexistent/config.toml",
            "ping",
        ])
        .assert()
        .code(1);
    let v = parse_json_stdout(&assert);
    assert_eq!(v["status"], "error");
    assert_eq!(v["command"], "ping");
    // error is a structured object {code, message} (OUT-003 #40)
    assert!(
        v["error"]["message"].is_string(),
        "error envelope must carry a message string"
    );
    assert!(
        v["error"].get("code").is_some() && v["error"]["code"].is_null(),
        "error.code is present and null when there is no code"
    );
}

#[test]
fn json_mode_error_envelope_identifies_failing_subcommand() {
    // CKSPEC-OUT-003: the envelope's `command` field MUST identify
    // the failing subcommand so downstream consumers can correlate
    // envelopes to commands. A hardcoded placeholder (e.g. "init")
    // violates the spirit of this requirement even though the envelope
    // is structurally valid.
    let assert = cmd()
        .args([
            "--output",
            "json",
            "--config",
            "/nonexistent/config.toml",
            "ping",
        ])
        .assert()
        .failure();
    let v = parse_json_stdout(&assert);
    assert_eq!(v["status"], "error");
    assert_eq!(v["command"], "ping");
}

#[test]
fn json_mode_error_has_no_stderr() {
    // JSON mode: stderr must be clean even on errors
    cmd()
        .args([
            "--output",
            "json",
            "--config",
            "/nonexistent/config.toml",
            "ping",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::is_empty());
}

#[test]
fn human_mode_error_goes_to_stderr() {
    // Human mode: errors go to stderr, not stdout. The default code is 1
    // when the failure does not choose one.
    cmd()
        .args(["--config", "/nonexistent/config.toml", "ping"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("Error"));
}

#[test]
fn json_verbose_no_stderr_leak() {
    // --json + --verbose: verbose must not leak debug logs to stderr
    cmd()
        .args(["--output", "json", "--verbose", "ping"])
        .assert()
        .success()
        .stderr(predicate::str::is_empty());
}

// ── Audit log tests (CKSPEC-OUT-004 — audit on by default) ──
// Audit defaults to ~/.config/<app>/logs; these redirect XDG_CONFIG_HOME to a
// temp dir so the log lands there, not in the developer's real config dir.
// The "ckeletin-rust" path segment is the binary name (CARGO_BIN_NAME), which
// `just init` renames alongside this file.

#[test]
fn audit_log_written_under_config_home_by_default() {
    let tmp = tempfile::tempdir().unwrap();
    audit_cmd(tmp.path()).arg("ping").assert().success();
    assert!(
        tmp.path().join("ckeletin-rust/logs").is_dir(),
        "audit log should be created under <config>/<app>/logs by default"
    );
}

#[test]
fn empty_audit_path_fails_without_writing_in_the_parent_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let config = write_config(
        tmp.path(),
        "log_file_enabled = true\nlog_file_best_effort = false\nlog_location = \"config\"\nlog_file_path = \"\"\n",
    );
    let home = tmp.path().join("config");
    let result = audit_cmd(&home)
        .arg("--config")
        .arg(config)
        .args(["--output", "json", "ping"])
        .assert()
        .code(1);
    let response = parse_json_stdout(&result);
    assert_eq!(response["status"], "error");
    assert!(response["error"].to_string().contains("log_file_path"));
    assert!(
        !home.exists(),
        "an invalid path must fail before creating files"
    );
}

#[test]
fn no_audit_flag_disables_the_log_file() {
    let tmp = tempfile::tempdir().unwrap();
    audit_cmd(tmp.path())
        .args(["--no-audit", "ping"])
        .assert()
        .success();
    assert!(
        !tmp.path().join("ckeletin-rust").exists(),
        "--no-audit should write no audit log"
    );
}

#[test]
fn first_run_prints_audit_notice_to_stderr() {
    let tmp = tempfile::tempdir().unwrap();
    audit_cmd(tmp.path())
        .arg("ping")
        .assert()
        .success()
        .stderr(predicate::str::contains("audit log"));
}

#[test]
fn audit_notice_is_silent_on_later_runs() {
    let tmp = tempfile::tempdir().unwrap();
    // First run creates the log dir and prints the one-time notice.
    audit_cmd(tmp.path()).arg("ping").assert().success();
    // Second run: the dir already exists, so no notice.
    audit_cmd(tmp.path())
        .arg("ping")
        .assert()
        .success()
        .stderr(predicate::str::contains("audit log").not());
}

#[test]
fn json_mode_suppresses_the_audit_notice() {
    let tmp = tempfile::tempdir().unwrap();
    audit_cmd(tmp.path())
        .args(["--output", "json", "ping"])
        .assert()
        .success()
        .stderr(predicate::str::is_empty());
}

#[test]
fn audit_log_content_contains_output_success_event_and_data() {
    // CKSPEC-OUT-004: the audit log MUST contain at least the data rendered to the user.
    // This test asserts the seam between logging::init, the shadow-log tracing event,
    // and the file appender — a one-token bug in run_inner wiring could silently drop
    // all shadow events while every other test stays green.
    let tmp = tempfile::tempdir().unwrap();
    audit_cmd(tmp.path()).arg("ping").assert().success();

    // The daily roller creates files named "<prefix>.<YYYY-MM-DD>" in the logs dir.
    let log_dir = tmp.path().join("ckeletin-rust").join("logs");
    assert!(log_dir.is_dir(), "log directory must exist");

    let log_files: Vec<_> = std::fs::read_dir(&log_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().to_string_lossy().contains("app.log"))
        .collect();
    assert!(
        !log_files.is_empty(),
        "at least one app.log.* file must exist in {log_dir:?}"
    );

    // Read all log file content and search for the shadow-log event.
    let content: String = log_files
        .iter()
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .collect();

    assert!(
        content.contains("note: writing audit logs under"),
        "missing first-run notice in the audit log"
    );
    assert!(
        content.contains("output.success"),
        "audit log must contain the output.success event, got:\n{content}"
    );
    assert!(
        content.contains("ckeletin-rust is alive"),
        "audit log must contain the rendered ping data, got:\n{content}"
    );
}

#[test]
fn json_audit_contains_the_complete_catalog() {
    let tmp = tempfile::tempdir().unwrap();
    let result = audit_cmd(tmp.path())
        .args(["--output", "json", "catalog"])
        .assert()
        .success();
    let expected = parse_json_stdout(&result);
    let logs = tmp.path().join("ckeletin-rust").join("logs");
    for entry in std::fs::read_dir(logs).unwrap() {
        let log = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for line in log.lines() {
            let record: serde_json::Value = serde_json::from_str(line).unwrap();
            let fields = &record["fields"];
            if fields["message"] == "output.success" && fields["command"] == "catalog" {
                let payload: serde_json::Value =
                    serde_json::from_str(fields["data"].as_str().unwrap()).unwrap();
                assert_eq!(payload, expected["data"]);
                return;
            }
        }
    }
    panic!("missing catalog audit event");
}

// ── Build identity tests (CKSPEC-OUT-006) ─────────────────────────────────
// Per capture-before-declare discipline: the SHA shape is an external-system
// (git) constant. This test asserts the real baked commit is a valid SHA
// (not "unknown") when a .git directory is present in the workspace. It runs
// in CI and dev builds but is skipped in tarball builds without a .git dir.

#[test]
fn version_json_commit_is_real_sha_not_unknown() {
    // Gate: only run when the workspace has a .git directory — this rules out
    // tarball/package builds where git data is unavailable by design.
    let workspace_git = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent() // crates/cli → crates
        .and_then(|p| p.parent()) // crates → workspace root
        .map(|r| r.join(".git"))
        .filter(|p| p.exists());

    if workspace_git.is_none() {
        eprintln!("SKIP version_json_commit_is_real_sha: no .git directory, tarball build");
        return;
    }

    let assert = cmd()
        .args(["--output", "json", "version"])
        .assert()
        .success();
    let v = parse_json_stdout(&assert);
    let commit = v["data"]["commit"]
        .as_str()
        .expect("data.commit must be a string");
    // Strip optional -dirty suffix, then assert the remainder is an abbreviated
    // hex SHA. Length is 7..=40 rather than exactly 7: `git describe --abbrev=7`
    // emits MORE digits when needed for uniqueness, and core.abbrev overrides
    // or repo growth must not break this test.
    let sha = commit.strip_suffix("-dirty").unwrap_or(commit);
    assert_ne!(
        sha, "unknown",
        "data.commit must NOT be \"unknown\" in a git workspace; \
         build.rs git describe must have succeeded"
    );
    assert!(
        (7..=40).contains(&sha.len()),
        "commit SHA must be 7-40 chars, got {sha:?}"
    );
    assert!(
        sha.chars().all(|c| c.is_ascii_hexdigit()),
        "commit SHA must be hex [0-9a-f], got {sha:?}"
    );
}

// ── Error-envelope subcommand identification (CKSPEC-OUT-003) ──────────────
// The exhaustive match in subcommand_name() prevents wrong names at compile
// time, but the string VALUES could still be copy-paste wrong. These tests
// assert that a failed run of each subcommand produces the correct command
// name in the error envelope — extending the existing ping coverage.

#[test]
fn json_mode_error_envelope_identifies_version_subcommand() {
    let assert = cmd()
        .args([
            "--output",
            "json",
            "--config",
            "/nonexistent/config.toml",
            "version",
        ])
        .assert()
        .failure();
    let v = parse_json_stdout(&assert);
    assert_eq!(
        v["command"], "version",
        "error envelope command must be \"version\""
    );
}

#[test]
fn json_mode_error_envelope_identifies_catalog_subcommand() {
    let assert = cmd()
        .args([
            "--output",
            "json",
            "--config",
            "/nonexistent/config.toml",
            "catalog",
        ])
        .assert()
        .failure();
    let v = parse_json_stdout(&assert);
    assert_eq!(
        v["command"], "catalog",
        "error envelope command must be \"catalog\""
    );
}

// ── Output-mode precedence tests (CKSPEC-OUT-002 + SSOT) ──────────────────
//
// CLI flag must be distinguishable from the default when config/env activates
// JSON. Explicit --output text must win over config json=true or CKELETIN_JSON.

fn write_config(dir: &std::path::Path, content: &str) -> std::path::PathBuf {
    let path = dir.join("config.toml");
    std::fs::write(&path, content).unwrap();
    path
}

#[test]
fn config_json_true_ping_emits_json_envelope() {
    // Config json=true → success output must be a JSON envelope.
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path(), "json = true\nlog_file_enabled = false\n");
    Command::cargo_bin("ckeletin-rust")
        .unwrap()
        .args(["--no-audit", "--config", cfg.to_str().unwrap(), "ping"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"status\": \"success\""))
        .stdout(predicate::str::contains("\"command\": \"ping\""));
}

#[test]
fn config_json_true_plus_output_text_overrides_to_human() {
    // Explicit --output text must override config json=true (flag > config precedence).
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path(), "json = true\nlog_file_enabled = false\n");
    let out = Command::cargo_bin("ckeletin-rust")
        .unwrap()
        .args([
            "--no-audit",
            "--output",
            "text",
            "--config",
            cfg.to_str().unwrap(),
            "ping",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(out).unwrap();
    // Human mode: plain text, not a JSON envelope.
    assert!(
        !stdout.contains("{\"status\"") && !stdout.contains("\"status\""),
        "explicit --output text must produce human output even when config json=true, got: {stdout}"
    );
    assert!(
        stdout.contains("Pong!"),
        "human output must contain the ping message, got: {stdout}"
    );
}

#[test]
fn config_json_true_plus_output_text_is_human_via_config_path() {
    // Same code path as config_json_true_plus_output_text_overrides_to_human but
    // named to emphasise it exercises the config-file code path. Kept as a
    // distinct test to document the separation.
    let tmp = tempfile::tempdir().unwrap();
    let cfg = write_config(tmp.path(), "json = true\nlog_file_enabled = false\n");
    let out = Command::cargo_bin("ckeletin-rust")
        .unwrap()
        .args([
            "--no-audit",
            "--output",
            "text",
            "--config",
            cfg.to_str().unwrap(),
            "ping",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(out).unwrap();
    assert!(
        !stdout.contains("\"status\""),
        "explicit --output text must override config json=true, got: {stdout}"
    );
    assert!(
        stdout.contains("Pong!"),
        "human output must contain the ping message, got: {stdout}"
    );
}

#[test]
fn advertised_json_setting_selects_json_unless_overridden() {
    const SETTING: &str = "CKELETIN_JSON";
    cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains(format!("{SETTING}=true")));

    // Even a project that defaults to JSON must prove the setting takes effect.
    let tmp = tempfile::tempdir().unwrap();
    let config = write_config(tmp.path(), "json = false\n");
    let out = cmd()
        .env(SETTING, "true")
        .args(["--config", config.to_str().unwrap(), "ping"])
        .assert()
        .success();
    assert_eq!(parse_json_stdout(&out)["status"], "success");

    cmd()
        .env(SETTING, "true")
        .args(["--output", "text", "ping"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Pong!"))
        .stdout(predicate::str::contains("\"status\"").not());
}

#[test]
fn config_json_true_error_path_is_json_envelope() {
    // Error path with config json=true must emit a JSON error envelope on stdout.
    //
    // Trigger: config file sets json=true AND log_file_enabled=true with an
    // unwritable log path (/dev/null/cannot-create-dir/app.log). logging::init
    // fails post-config-load with json_mode already known as true, so the
    // LogInitFailed variant carries json_mode=true → error renders as JSON.
    //
    // The config-file mechanism is used for ALL trigger parameters (not env vars)
    // so the test holds after `just init` renames the env prefix. Config keys
    // (json, log_file_enabled, log_file_path) are not affected by the rename.
    let tmp = tempfile::tempdir().unwrap();
    let bad_audit = "/dev/null/cannot-create-dir/app.log";
    let cfg = write_config(
        tmp.path(),
        &format!("json = true\nlog_file_enabled = true\nlog_file_path = \"{bad_audit}\"\n"),
    );
    Command::cargo_bin("ckeletin-rust")
        .unwrap()
        .args(["--config", cfg.to_str().unwrap(), "ping"])
        .assert()
        .failure()
        .stdout(predicate::str::contains("\"status\": \"error\""))
        .stdout(predicate::str::contains("\"command\": \"ping\""))
        .stderr(predicate::str::is_empty());
}

#[test]
fn best_effort_audit_log_keeps_the_command_and_warns_on_stderr() {
    // Opt-in. The same unwritable path that fails closed must not fail the
    // command, must not touch the JSON envelope on stdout, and must name the
    // path, the cause, and how to turn the log off — once, on stderr.
    let tmp = tempfile::tempdir().unwrap();
    let bad_audit = "/dev/null/cannot-create-dir/app.log";
    let cfg = write_config(
        tmp.path(),
        &format!(
            "json = true\nlog_file_enabled = true\nlog_file_best_effort = true\nlog_file_path = \"{bad_audit}\"\n"
        ),
    );
    let asserted = Command::cargo_bin("ckeletin-rust")
        .unwrap()
        .args(["--config", cfg.to_str().unwrap(), "ping"])
        .assert()
        .success();
    let output = asserted.get_output();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stdout.contains("\"status\": \"success\""),
        "stdout must stay the JSON envelope, got: {stdout}"
    );
    assert!(
        !stdout.contains("warning:"),
        "the audit warning must not land on stdout, got: {stdout}"
    );
    assert!(stderr.contains(bad_audit), "stderr: {stderr}");
    assert!(
        stderr.contains("not a directory") || stderr.contains("not being written"),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("log_file_enabled=false") && stderr.contains("--no-audit"),
        "stderr: {stderr}"
    );
    assert_eq!(
        stderr.matches("warning:").count(),
        1,
        "one warning only, got: {stderr}"
    );
}

// --- catalog command (CKSPEC-AGENT-006: machine-readable command catalog) ---

#[test]
fn catalog_json_is_a_success_envelope() {
    let assert = cmd()
        .args(["--output", "json", "catalog"])
        .assert()
        .success();
    let v = parse_json_stdout(&assert);
    assert_eq!(v["status"], "success");
    assert_eq!(v["command"], "catalog");
}

// A leaf name alone cannot distinguish e.g. invoice validate from customer validate.
fn check_flags(
    node: &serde_json::Value,
    field: &str,
    flags: &[commands::VisibleFlag],
    owner: &str,
) -> Result<(), String> {
    let list = node[field]
        .as_array()
        .ok_or_else(|| format!("{owner}: missing {field}"))?;
    for flag in flags {
        let label = format!("{owner} --{}", flag.long);
        let mut matches = list
            .iter()
            .filter(|f| f["long"].as_str() == Some(&flag.long));
        let item = matches
            .next()
            .ok_or_else(|| format!("{label}: missing flag"))?;
        if matches.next().is_some() {
            return Err(format!("{label}: duplicate flag"));
        }
        for (key, expected) in [
            ("required", flag.required),
            ("takes_value", flag.takes_value),
        ] {
            if item[key].as_bool() != Some(expected) {
                return Err(format!("{label}: expected {key}={expected}"));
            }
        }
    }
    if list.len() != flags.len() {
        return Err(format!("{owner}: unexpected {field}"));
    }
    Ok(())
}

fn check_catalog_paths(
    data: &serde_json::Value,
    paths: &[commands::VisibleCommand],
) -> Result<(), String> {
    let mut exits = data["parser_exits"].as_array().cloned().unwrap_or_default();
    for row in paths {
        let path = &row.path;
        let mut node = data;
        for (index, name) in path.iter().enumerate() {
            let mut matches = node["commands"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|item| item["name"].as_str() == Some(name.as_str()));
            node = matches
                .next()
                .ok_or_else(|| format!("missing visible command {}", path[..=index].join(" ")))?;
            if matches.next().is_some() {
                return Err(format!(
                    "duplicate catalog command {}",
                    path[..=index].join(" ")
                ));
            }
        }
        let owner = path.join(" ");
        if node["name"] != row.name || node["description"] != row.description {
            return Err(format!("wrong name or description at {owner}"));
        }
        if path.is_empty() {
            check_flags(node, "global_flags", &row.flags, "global")?;
            if !row.root_flags.is_empty() || node.get("root_flags").is_some() {
                check_flags(node, "root_flags", &row.root_flags, "root")?;
            }
        } else {
            check_flags(node, "flags", &row.flags, &owner)?;
        }
        // Every expected child must match once above. Equal cardinality at
        // every parent then excludes unknown subtrees, including duplicates.
        let children = paths
            .iter()
            .filter(|c| c.path.len() == path.len() + 1 && c.path.starts_with(path))
            .count();
        if node["commands"].as_array().map(Vec::len) != Some(children) {
            return Err(format!("unexpected children at {owner}"));
        }
        if !row.exits.is_empty() || !row.exit_commands.is_empty() {
            let index = exits
                .iter()
                .position(|e| e["path"] == serde_json::json!(path))
                .ok_or_else(|| format!("missing parser exits at {owner}"))?;
            let exit = exits.swap_remove(index);
            check_flags(&exit, "flags", &row.exits, &owner)?;
            let commands = exit["commands"]
                .as_array()
                .ok_or("missing parser commands")?;
            if commands.len() != row.exit_commands.len()
                || row
                    .exit_commands
                    .iter()
                    .any(|name| commands.iter().filter(|c| c["name"] == *name).count() != 1)
            {
                return Err(format!("unexpected parser commands at {owner}"));
            }
        }
    }
    if !exits.is_empty() {
        return Err("unexpected parser exits".into());
    }
    Ok(())
}

#[test]
fn catalog_rejects_missing_nested_path() {
    let paths = ["customer", "invoice"].map(|parent| commands::VisibleCommand {
        path: vec![parent.to_owned(), "validate".to_owned()],
        name: "validate".into(),
        ..Default::default()
    });
    let mut data = serde_json::json!({"commands": [
        {"name": "customer", "commands": [{"name": "validate", "description":"", "flags":[], "commands":[]}]},
        {"name": "invoice", "commands": []}
    ]});
    assert_eq!(
        check_catalog_paths(&data, &paths),
        Err("missing visible command invoice validate".to_owned())
    );
    data["commands"][1]["commands"] =
        serde_json::json!([{"name": "validate", "description":"", "flags":[], "commands":[]}]);
    check_catalog_paths(&data, &paths).unwrap();
}

#[test]
fn catalog_rejects_wrong_local_flag() {
    let paths = [commands::VisibleCommand {
        path: vec!["invoice".to_owned(), "validate".to_owned()],
        flags: vec![commands::VisibleFlag {
            long: "label".to_owned(),
            required: false,
            takes_value: true,
        }],
        name: "validate".into(),
        ..Default::default()
    }];
    let flag = serde_json::json!({"long": "label", "required": false, "takes_value": true});
    let mut data = serde_json::json!({"commands": [
        {"name": "customer", "commands": [{"name": "validate", "flags": [flag]}]},
        {"name": "invoice", "commands": [{"name": "validate", "description":"", "flags": [], "commands":[]}]}
    ]});
    for (flags, error) in [
        (serde_json::json!([]), "missing flag"),
        (serde_json::json!([flag, flag]), "duplicate flag"),
        (
            serde_json::json!([{"long":"label","takes_value":true}]),
            "expected required=false",
        ),
        (
            serde_json::json!([{"long":"label","required":false,"takes_value":false}]),
            "expected takes_value=true",
        ),
    ] {
        data["commands"][1]["commands"][0]["flags"] = flags;
        assert_eq!(
            check_catalog_paths(&data, &paths),
            Err(format!("invoice validate --label: {error}"))
        );
    }
    data["commands"][1]["commands"][0]["flags"] = serde_json::json!([flag]);
    check_catalog_paths(&data, &paths).unwrap();
}

#[test]
fn catalog_json_lists_every_subcommand() {
    // Preserve the scaffold smoke checks even if a command disappears from both surfaces.
    let assert = cmd()
        .args(["--output", "json", "catalog"])
        .assert()
        .success();
    let v = parse_json_stdout(&assert);
    check_catalog_paths(&v["data"], &commands::visible_commands()).unwrap();
    let commands = v["data"]["commands"]
        .as_array()
        .expect("data.commands must be array");
    let names: Vec<&str> = commands.iter().filter_map(|c| c["name"].as_str()).collect();
    assert!(
        names.contains(&"ping"),
        "catalog must list ping, got: {names:?}"
    );
    assert!(
        names.contains(&"version"),
        "catalog must list version, got: {names:?}"
    );
    assert!(
        names.contains(&"catalog"),
        "catalog must list catalog (self), got: {names:?}"
    );
}

#[test]
fn catalog_json_reports_global_flags_with_takes_value() {
    // Required-core schema: global flags listed once at top level, each with a
    // normalized takes_value bool. --output takes a value; --verbose does not.
    let assert = cmd()
        .args(["--output", "json", "catalog"])
        .assert()
        .success();
    let v = parse_json_stdout(&assert);
    let flags = v["data"]["global_flags"]
        .as_array()
        .expect("data.global_flags must be array");
    let output_flag = flags
        .iter()
        .find(|f| f["long"] == "output")
        .expect("--output must be in global_flags");
    assert_eq!(
        output_flag["takes_value"], true,
        "--output must take a value"
    );
    let verbose_flag = flags
        .iter()
        .find(|f| f["long"] == "verbose")
        .expect("--verbose must be in global_flags");
    assert_eq!(
        verbose_flag["takes_value"], false,
        "--verbose must not take a value"
    );
}

#[test]
fn catalog_human_mode_renders_a_readable_tree() {
    cmd()
        .arg("catalog")
        .assert()
        .success()
        .stdout(predicate::str::contains("Commands:"))
        .stdout(predicate::str::contains("ping"));
}

#[test]
fn hardening_malformed_project_uses_json_error() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("ckeletin-project.toml"), "[defaults\n").unwrap();
    let result = cmd()
        .current_dir(dir.path())
        .args(["--output", "json", "ping"])
        .assert()
        .failure();
    let error = parse_json_stdout(&result);
    assert_eq!(error["command"], "ping");
    assert_eq!(error["status"], "error");
    assert!(error["data"].is_null());
    assert!(error["error"]["message"].is_string());
}

#[cfg(unix)]
#[test]
fn readonly_stdout_fails_the_command() {
    let sink = std::fs::File::open("/dev/null").unwrap();
    let result = std::process::Command::new(assert_cmd::cargo::cargo_bin!("ckeletin-rust"))
        .args(["--no-audit", "--output", "json", "ping"])
        .stdout(sink)
        .status()
        .unwrap();
    assert!(!result.success());
}

#[test]
fn catalog_rejects_inventions() {
    let output = cmd()
        .args(["--output", "json", "catalog"])
        .assert()
        .success();
    let data = &parse_json_stdout(&output)["data"];
    let paths = commands::visible_commands();
    check_catalog_paths(data, &paths).unwrap();
    let mut extra = data.clone();
    extra["commands"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "name":"phantom", "description":"Unregistered", "commands":[], "flags":[]
        }));
    assert!(
        check_catalog_paths(&extra, &paths).is_err(),
        "invented command"
    );
    for pointer in ["/global_flags", "/commands/0/flags"] {
        let mut extra = data.clone();
        extra
            .pointer_mut(pointer)
            .unwrap()
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"long":"phantom", "takes_value":false, "required":false}));
        assert!(
            check_catalog_paths(&extra, &paths).is_err(),
            "invented flag at {pointer}"
        );
    }
    let mut changed = data.clone();
    changed["commands"][0]["description"] = serde_json::json!("fiction");
    assert!(check_catalog_paths(&changed, &paths).is_err());
    check_catalog_paths(data, &paths).unwrap();
}

#[test]
fn catalog_distinguishes_parser_exits_from_dispatch() {
    let output = cmd()
        .args(["--output", "json", "catalog"])
        .assert()
        .success();
    let data = &parse_json_stdout(&output)["data"];
    let exits = data["parser_exits"]
        .as_array()
        .expect("discover parser exits");
    let root = exits
        .iter()
        .find(|row| row["path"] == serde_json::json!([]))
        .unwrap();
    assert!(
        root["commands"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"] == "help")
    );
    for control in ["help", "version"] {
        assert!(
            root["flags"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["long"] == control)
        );
        assert!(
            !data["global_flags"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["long"] == control)
        );
        cmd().arg(format!("--{control}")).assert().success();
    }
    cmd().args(["ping", "--version"]).assert().failure();
    cmd().args(["ping", "--help"]).assert().success();
    cmd().args(["help", "ping"]).assert().success();
}
