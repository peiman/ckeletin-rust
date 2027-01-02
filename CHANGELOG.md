# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- The launcher test now runs the dependency check on real Cargo manifests. It accepts a development-only dependency and detects a bypassed production check. Existing applications can adopt the updated `crates/cli/tests/entry_boundary.rs` separately from framework updates.

- The enforcement audit covers 15 previously omitted decisions, including settings, catalog generation and update ownership. It identifies unmatched violation tests and other limits of the checks.

- JSON catalogs now distinguish root-only options and parser exits from inherited flags and dispatched commands. Strict decoders should allow `root_flags` and `parser_exits`. This change is in the application scaffold. Existing projects retain their own command and test code.

- The Rust reference checks now reject missing or duplicate audit decisions, unclear enforcement statuses and missing gaps before publishing a conformance report. A required mechanism or gap cannot consist solely of `TODO`, `TBD`, `N/A` or a dash, regardless of case.

- The conformance report targets spec 0.20.0. CL-001 separates the root changelog check from the review of which history maintainers treat as authoritative.

- The catalog omits the optional `exclusive_groups` and `value_count` fields. Callers cannot infer flag relationships or total positional counts from their absence.

- The v0.4.0 entry now explains how to migrate v0.3.0 applications and recover the lockfile after a failed framework update.

- The CLI tests check direct provider instructions in `AGENTS.md` even beside a file reference. Other wording needs review.

- `just check` now requires 85% statement coverage alongside the existing 85% line floor. Run `cargo install cargo-llvm-cov --version 0.8.7 --locked` before running checks or updating a newly scaffolded project.

- Adopt spec 0.17.0. Help, the version flag and usage errors exit before logging starts. The version command still writes an audit record.

- New projects define commands in `crates/commands`. The `cli` executable supplies the binary name and package version, then returns the command status. Build and run commands stay the same. Framework updates leave existing projects’ application crates in place.

- Consumer acceptance now tests upgrades from v0.4.0. It verifies that a framework edit committed locally stays protected even if it matches unreleased upstream work, and that restoring the original framework allows the upgrade to proceed.

### Fixed

- An empty audit path or `.` now reports a configuration error by default. Previously the log could appear one directory above the application and change that directory’s permissions. Set `log_file_path` to a filename or use `--no-audit` to turn logging off for one command.

- The entry test accepts the final exit call with or without a semicolon. Both forms must still forward the command status unchanged. Existing projects can adopt the change in `crates/cli/tests/entry_boundary.rs` independently of a framework update.

- The entry test now checks the binary source Cargo selects, even if an old `src/main.rs` remains. Existing projects can adopt the updated `crates/cli/tests/entry_boundary.rs` separately. Framework updates leave application tests in place.

- New projects show their own JSON environment variable in `--help`. For example, `just init north-star` produces a CLI that advertises and reads `NORTH_STAR_JSON`. Existing projects keep their own command sources.

- A project check that reads staged files now sees the staged content during update preview. Previously it saw the last commit, which could hide a refusal or reject an acceptable update. An exported `GIT_DIR` could also redirect preview writes into your staging area. The preview now clears repository-specific Git variables before creating its copy.

- The update preview now checks the entire workspace before running the project's check with the proposed revision. Previously a narrow check could pass even when installation would roll back a compile failure.

- The universal guide check rejects a missing or blank `AGENTS.md` independently of provider links. Reviewers still assess the instructions.

- The Rust placement regression test now fails if the workspace check ignores a private dependency or a loose source file, prints only a warning, or rejects the fixture for an unrelated reason.

- `just check` reports the dependency path when a public crate reaches a private layer through an allowed workspace helper. The check covers normal and build dependencies resolved for the host.

- The package placement check skips independent Cargo workspaces and vendored copies while still checking loose files beside them.

- Provider guide checks now catch links that still say `AGENTS.md` but point at another file, even when a working import is present.

- The executable dependency boundary is now reported as test-enforced. Cargo permits an extra direct domain dependency.

- Check the names of locked mock packages during workspace tests. Unrelated packages such as `double-ended` no longer fail conformance.

- Check the syntax of the CLI entry point so extra work and changed identity or status handling fail the workspace tests.

- The workspace test now rejects misplaced Rust files even when Cargo never compiles them.

- New CLIs honor the application’s JSON environment setting when configuration loading fails. An explicit output flag still takes precedence.

- New CLIs audit the first-run log notice after writing it. A closed status stream no longer causes a panic.

- New projects refresh build identity after unstaged edits and restores. Existing applications can copy the updated crates/commands/build.rs. Version output now explicitly marks an unknown tree state.
- The optional public-library test now imports the command crate itself. The scaffold test checks that the import compiles when the dependency is added and that the allowlist rejects it.

- `--version` and `version` report the executable's version even when the command library has a different one. In new projects, `ckeletin-doctor` reads the same environment prefix as the application when locating the audit log.

- Conformance checks every release date, order, category and comparison link.

## [0.4.0] - 2026-12-13

**Upgrading a v0.3.0 application to framework 0.2.42 requires a migration.**
Start on a clean branch and save a copy of `Cargo.lock` outside the checkout.
The stock application fails to compile after a framework-only update. The old
updater can regenerate the lockfile during rollback. If the update fails,
restore your saved lockfile and run `cargo build --workspace --locked` on
the previous version before retrying.

Before updating, adapt the application to the new fields and CI checks.
The [tested demo migration](https://github.com/peiman/ckeletin/blob/43c7bdf21c31076572156ab6dd7364b804a23821/acceptance/released.py#L64-L112)
uses these defaults for the stock application.

- In `crates/cli/src/catalog.rs`, give flags empty `aliases` and set `value_type`
  and `help_heading` to `None`. Give commands empty `aliases`, `positional_args`
  and `valid_args`, with `help_heading` set to `None`. Set `external_subcommands`
  to `false` on commands and the root catalog.
- In `crates/cli/src/main.rs`, set `file_best_effort` to `false` in the logging configuration.
- Adapt the v0.4.0 CI workflow to your project, including the secret scan gate.
  Use your project's temporary directory prefix in `.github/CI_TEMP_PREFIX`
  and the workflows. Copy `.github/gitleaks_8.30.1.sha256` from v0.4.0.

### Changed

- Fresh application checks now run on macOS and Windows before the full Linux migration and lifecycle gate.

- Upstream PRs exercise the candidate in fresh and migrated applications, including recovery after an interrupted checkout. Conformance now targets spec 0.15.0.

- **`deny.toml` allows the Zlib licence.** Zlib is a permissive, MIT-like licence. ratatui 0.30 depends on foldhash, which is Zlib-licensed, so without it a project that adds a TUI fails `cargo deny`. New projects get this default; an existing project adds `"Zlib"` to its own `deny.toml` when it adds ratatui.

- The README says the version badge is the application release, and names framework 0.2.42. The "built with" credit sits after the project story.

### Added

- **A "built with ckeletin-rust" credit.** The image is `logo/built-with-ckeletin-rust.svg`. The copy-paste lines are in the README. The project list is `SHOWCASE.md`.

- **Framework 0.2.40.** A command chooses the non-zero exit for an error with
  `ExitError`. The process exits with that code. In `--output json`,
  `success` exits 0 and `error` exits non-zero. `--help` and `--version`
  still exit 0. A clap usage error still exits 2 as plain text, before the
  command runs. The envelope `command` value is the path without the program
  name. `ping`, `version`, and `catalog` stay top-level names.

### Changed

- The README follows the ckeletin-go shape: a banner, badges, and the same sections. The mark is the ckeletin-go art, recolored rust orange, with GO replaced by RUST. The loose tools are rusty. The background stays transparent.

### Fixed

- **Framework 0.2.42.** Windows can compile the CI cleanup fixture when initializing a new application.

- Framework configuration tests now use explicit defaults. Applications can set JSON output or a log level in `ckeletin-project.toml` without breaking the update check.

- Repeating `just ckeletin-update` for the recorded commit returns `up_to_date` when the framework tree matches. It leaves the lockfile and staged work untouched.

- A failed stdout write or flush fails the command before the audit log records success. Version JSON reports an unknown working tree when the commit is unknown.
- The reference release checks the complete vendored manifest against the published spec. Local conformance remains offline.

- Compatibility checks now run in an isolated project copy. Updates preserve unrelated staged work and refuse local lockfile changes. The conformance gate rejects unmet requirements. JSON audit entries include the serialized payload. Invalid project settings return a structured error in JSON mode.

- **serde_json 1.0.157 and serde 1.0.230.** `cargo deny` failed on RUSTSEC-2026-0649, -0650 and -0659 (serde_json 1.0.154) and on yanked serde, serde_core and serde_derive 1.0.229. Lockfile only.

- **Framework 0.2.41.** A failed framework update can be run again. `just ckeletin-update-continue` reads the previous version from the last commit when no environment is set. The `check_failed` message prints that command with the values filled in.

- **Framework 0.2.39.** With a bin-only cli, the drift guard no longer says
  to copy `public_imports_cli` back over the project file. That file is not
  a case. Remove it. A cli package with a `[lib]` target or `src/lib.rs` is
  still compared.
- **Framework 0.2.38.** `just ckeletin-doctor` reads `LOG_FILE_PATH` and
  `LOG_LOCATION` with the environment prefix from the consumer's
  `Config::load` call. That prefix is the second argument, and every call
  must pass the same string literal. The scaffold prefix `CKELETIN_` remains
  when there is no call. An absolute path stays absolute.
- **Framework 0.2.37.** A public crate must not name domain, infrastructure,
  or the CLI in dependencies, dev-dependencies, build-dependencies, or the
  same tables under `[target]`. `package = "domain"` counts as domain.
  `[allowlists] public` stays the normal dependencies, so trybuild is not
  an extra entry. Remove `public_imports_cli` and do not compile_fail it
  when the cli crate has no library. Copy that file only when a declared
  cli package has a `[lib]` target or `src/lib.rs`.
- **Framework 0.2.36.** The update compares `.ckeletin/` with the commit
  recorded in `.ckeletin-imported`, or with the commit that introduced that
  version. A later commit that keeps the version is not the baseline.
  `just ckeletin-doctor` reports the consumer binary's audit log. A failed
  update streams `just check` and puts the compiler or test diagnostic in
  `reason`. The health lock test builds a small crate. A secret-scan gate
  may take `needs.*.result` from the step's `env`. Code that builds
  `LogConfig` sets `file_best_effort` (`false` stays fail-closed). The
  imported failure report applies when updating from 0.2.36 onward.
- **Framework 0.2.35.** An optional `[layers] public` in
  `ckeletin-project.toml` is a shared library: domain and infrastructure may
  depend on it, and it must not depend on domain, infrastructure, or the CLI.
  `log_file_best_effort = true` keeps a command running when the audit file
  cannot be written, with one stderr warning. The default stays fail-closed.
  The secret-scan gate and the per-commit slice are checked by behavior.
  A commit without `just ckeletin-deny-history` runs `cargo deny check
  licenses bans sources`. A failed check after an update quotes the changelog
  entries that name a file the update does not replace.
- **Framework 0.2.34.** The test temp folder resolves `/tmp`. The health-lock
  timeout reads `CKELETIN_HEALTH_LOCK_TIMEOUT`. A root `.gitleaks.toml` is the
  scan config when it exists, and git and dir scans need both ignore
  fingerprints. The update says when `lefthook.yml` has no gitleaks command.
  `[output] envelope = "prose"` writes the older JSON shape. The default
  stays the total envelope. CI uses a project temp prefix, accepts both
  `always()` forms and an action-pinned just, and does not require the job
  name `per-commit`. `secret-scan-gate` is the check to require. The gitleaks
  install is checksummed and does not use sudo. `just init` renames the CI
  temp prefix to the new project. The notice still stays silent
  when `CI` is set (CKSPEC-UPD-001).
- **Framework 0.2.33.** Per-commit CI checks licenses, bans, and sources.
  Advisories stay on the tip. A dry run fetches one ref. A failed `just check`
  after an update puts the gate output in `CKELETIN_UPDATE_RESULT` `reason`.
  An update from 0.2.30 that re-resolved `Cargo.lock` is repaired with
  `git checkout HEAD -- Cargo.lock` and `cargo update -p ckeletin`. The catalog
  walk in `.ckeletin/catalog-clap` fills the optional fields clap can derive.
- **Dependencies.** rstest 0.28.0, sha2 0.11.1, thiserror 2.0.21, ureq 3.5.0,
  rustls-webpki 0.103.16, and webpki-roots 1.0.10.
- **Framework 0.2.32.** `just check` prints `.ckeletin/UPDATE_NOTE` from
  upstream when a newer framework version is available. The update and the
  dry run print that note before they change the tree. A leftover
  `.ckeletin/cache/` is named with `rm -rf .ckeletin/cache`.
- **Framework 0.2.31.** `just ckeletin-update commit=false` applies the
  framework and does not commit. The compatibility check reports the committed
  version, leaves an uncommitted update in place, and restores `Cargo.lock`
  from HEAD. An existing lockfile is refreshed with `cargo update -p ckeletin`.
  The update-check stamp is kept out of `.ckeletin/`. If an update on 0.2.30
  stops because the uncommitted path is `.ckeletin/cache/`, delete that
  directory and run `just ckeletin-update` again. The local-change warning
  prints `just ckeletin-update discard_local=true`.

### Changed
- **Framework 0.2.30.** `just ckeletin-update` stops when `.ckeletin/` has
  uncommitted changes or a committed local difference. `discard_local=true`
  discards only a committed difference. `[defaults]` in `ckeletin-project.toml`
  overrides a framework config default and survives an update.
- **Framework 0.2.29.** `just check` tells you when upstream `.ckeletin/VERSION`
  is a newer semver. The notice does not fail the build. `just ckeletin-check-update json`
  still prints `current`, `latest`, and `update_available`, and a local version
  ahead of upstream is not an update.

## [0.3.0] - 2026-10-16

Git tag `v0.2.0` (`a7a6c08`) was cut while the package version was still 0.1.0.
It is not a version in this changelog. The entries below are everything since 0.1.0.

### Fixed
- **Workhorse consumer feedback (#55–#61), framework 0.2.28.** Health checks
  use their own Cargo target so they do not wait on the parent build lock.
  `just test` is `cargo test` only. `just init` supplies a process-local git
  identity. Workspace tests run under a private home and temp directory.
  CI jobs use a short per-job temp root and delete it on the way out. Pull
  requests run fmt, clippy, `cargo check`, and `cargo deny` on every commit.
  The allowlist example no longer names `serde_yaml`.

### Security
- **rustls 0.23.46** clears RUSTSEC-2026-0285. Direct bumps: clap 4.6.7,
  serde 1.0.229, serde_json 1.0.154, toml 1.1.8, trybuild 1.0.122.
  Actions: checkout v7.0.1, cache v6.1.0, upload-artifact v7.0.2.

### Added
- **Machine-readable command catalog (CKSPEC-AGENT-006)** (#25/#26): `catalog`
  subcommand derives a JSON catalog directly from the live clap command tree —
  the catalog and the parser share one tree so structural drift is impossible.
  Spec advanced to v0.8.0 adding this requirement; implementation immediately
  met it. Framework bump to 0.2.16.
- **Update compatibility check** (#16): `just ckeletin-update-check-compatibility`
  applies a candidate framework update, runs the full `just check` gate, and
  restores the original framework via a trap (interrupt-safe). Mirrors
  ckeletin-go's `task ckeletin:update:check-compatibility`. Upstream self-guard
  prevents the update recipes from running on the upstream repo itself.
- **Doctor and version recipes** (#17): `just ckeletin-doctor [json]`
  reports the dev environment (framework version, toolchain, tool presence)
  and accepts `json` (positional) for machine-readable output: `just ckeletin-doctor json`.
  `just ckeletin-version` mirrors ckeletin-go's `task version`.
- **Secret scanning with gitleaks** (#18): `just ckeletin-secrets` scans the
  working tree for hardcoded secrets. Gated via the `secret-scan` CI job and
  the lefthook pre-commit hook; excluded from `just check` so a missing
  gitleaks binary never blocks the build gate.
- **SBOM generation and vulnerability scanning** (#19): `just ckeletin-sbom`
  emits a CycloneDX 1.5 SBOM (`sbom.cdx.json`) via cargo-cyclonedx;
  `just ckeletin-sbom-scan` scans it with grype, failing on High severity.
  Both are advisory/standalone — not part of `just check`.
- **SAST: clippy hardening and cargo-geiger** (#20): additional clippy lints
  deny'd workspace-wide (`cast_possible_truncation`, `lossy_float_literal`,
  `dbg_macro`, `todo`, etc.); `float_cmp` scoped to `--lib --bins` only
  (test assertions against 0.0/1.0 are idiomatic and should not be denied).
  `just ckeletin-geiger` reports the `unsafe` surface (advisory, never gates).
- **Fuzzing worked example with bolero** (#21): `fuzz_ping` target under
  `crates/domain/tests/`; exercises bolero's generative testing on stable
  toolchain via `just ckeletin-fuzz`. Pedagogical template — not a meaningful
  guard for the trivial shipped type.
- **Agent-drivable update/diagnostic surface** (#23): `just ckeletin-check-update`
  accepts `json` as a positional argument (`just ckeletin-check-update json`) and emits
  `{"current","latest","update_available"}` for autonomous agents. `just ckeletin-update`
  now emits a machine-readable `CKELETIN_UPDATE_RESULT={"status","from","to","committed","rolled_back"}`
  verdict on every exit path.
- **Conformance brought up to spec v0.7.0** (#14, framework 0.2.6): 39
  requirements all met, adopting the published-report aggregation model.
  Four new requirements: CKSPEC-OUT-006 (build identity), CKSPEC-ENF-008
  (anchored evidence), CKSPEC-ENF-009 (release gate), CKSPEC-ENF-010
  (published machine-readable report). `conformance-report.json` is now a
  deterministic artifact the spec-repo can aggregate; `just conform` sync-checks
  it and fails on drift.
- `Output::message(command, msg, writer)` — framework helper for
  no-structured-data success paths (e.g. "no recorded history
  yet"). Human mode writes the sentence + newline; JSON mode wraps
  in `data: {"message": msg}` so downstream JSON consumers always
  find a structured object in the `data` slot (never a raw string
  blob). Framework version bumped to 0.2.2. Regression tests in
  `.ckeletin/crate/src/output.rs`.
- `--no-audit` global flag and on-by-default audit logging
  (CKSPEC-OUT-004). The audit log (`logs/app.log`) is written by
  default and shadow-logs the rendered data; `Output::success`/`message`/`error`
  all emit it. A one-time first-run notice on stderr (human mode only) names
  the log directory and the filename pattern (stem + date suffix), and points
  at the off-switches. `logs/` is gitignored.

### Changed
- **Monday CI runs `just check`.** The Check job is no longer skipped on the
  weekly schedule, so a new advisory fails that run against a frozen
  `Cargo.lock`. GitHub still disables scheduled workflows after 60 days
  without a commit; this job does not reset that clock.
- **`just ckeletin-update` now enforces two-tier validation** (#22/#30):
  Tier 1 (`cargo check`) rolls back fully on compile failure. Tier 2
  (`just check`) leaves the tree dirty on failure so you can fix forward —
  previously, auto-committing a red `just check` was a real failure mode.
  `CKELETIN_UPDATE_RESULT` verdict emitted on every exit path (updated/
  compile_failed/check_failed with committed/rolled_back booleans).
- **`ckeletin-health` exits non-zero on broken workspace** (#30): previously
  `just check` could succeed on an uncompilable workspace if `ckeletin-health`
  ran last but the check step didn't fail the gate. Now health explicitly
  propagates a `cargo check --workspace` failure.
- **`just conform` no-ops in consumer repos** (#24): previously the recipe
  errored when `conformance/requirements.json` was absent (consumer repos have
  no spec). Now it exits 0 with an explanatory message. Same guard added to
  `conform-refresh` and `conform-report`.
- Audit log defaults to `~/.config/<app>/logs/` (XDG-style, uniform across
  platforms) instead of `./logs/` relative to the working directory. A new
  `log_location` config field selects `"config"` (default) or `"platform"`
  (OS-native app-data dir); an absolute `log_file_path` overrides both.
- Dependency maintenance (Dependabot batch, #15): bumped `toml` 0.8 → 1 in
  the conformance generator; patch bumps for `serde_json`, `clap`,
  `assert_cmd`, `tracing-appender`; CI actions: `actions/checkout` v4 → v6,
  `actions/cache` v4 → v5.
- Pinned the Rust toolchain to 1.96.0 via `rust-toolchain.toml`.
- Conformance reporting reconciled to spec v0.4.0 (35/35 met, was 32/3
  deferred against a stale v0.3.0 snapshot).

### Fixed
- **Audit-stream integrity and output-mode SSOT** (#31): output mode was
  computed independently in two places, producing a mixed-mode binary
  (success = JSON envelope, error = human stderr) when `--output json` was
  activated via config/env. Now computed once in `main.rs::resolve_output_mode`
  (SSOT). The `LogGuard` is now carried in `RunError::PostConfig` so the audit
  worker stays alive through `Output::error`, ensuring error shadow-log events
  reach the audit file. `--output text` now correctly overrides `json=true`
  config in both directions.
- **Reachable panic in audit logging → typed error** (#31): `tracing_appender::
  rolling::daily` panicked (exit 101) when the audit file couldn't be created
  in an existing directory (e.g. after a `sudo` run left a root-owned log file).
  Replaced with `RollingFileAppender::builder()` (returns `Result`); all
  failures flow to the caller as a clean error envelope + exit 1.
- **Invalid log level strings are now startup errors** (#31): previously a
  misspelled `log_level` or `log_file_level` was silently ignored, potentially
  emptying the audit stream without warning. `logging::init` now validates the
  level string and returns `Err` on anything not in
  `trace|debug|info|warn|error|off`.
- **Audit log directory and files get restricted permissions** (#31, Unix):
  directory created with mode 0700; initial log file set to 0600. Audit
  contents are per-user and must not be world-readable.
- **`just ckeletin-update` apply step is true wholesale replacement** (#30):
  replaced `git checkout <ref> -- .ckeletin/` with `git restore --source=<ref>
  --staged --worktree -- .ckeletin/`, which deletes files absent from the
  source ref. The previous command left upstream-deleted files in place — a
  latent-broken "replaced wholesale" promise that would have surfaced on the
  first file deletion upstream.
- **Canonical Apache-2.0 license** (#29): previous `LICENSE-APACHE` was an
  abridged paraphrase missing the patent-litigation termination clause, §9
  indemnification condition, and APPENDIX. Replaced with the verbatim canonical
  text. A `license_integrity` test pins the SHA-256 so the file cannot silently
  drift again.
- **Framework crate version sync** (#29): framework crate `version` in
  `.ckeletin/crate/Cargo.toml` now matches `.ckeletin/VERSION`. A
  `version_sync` test enforces the invariant going forward.
- **Build identity self-heals after `git init`** (#31, scaffold): `build.rs`
  is re-run after the initial commit during `just init`, so the first build
  bakes real identity rather than "unknown". Emits `cargo:warning=` when
  degrading to "unknown" so the degradation is visible at build time.
- Error envelope in JSON mode now correctly identifies the failing subcommand
  via a `subcommand_name` helper with an exhaustive `match` — no silent "init"
  fallback.
- `just init <name>` now produces a project that compiles and is a committed
  git repository. The init script previously stripped the `ping` demo command,
  leaving an empty `Commands` enum that `main.rs` could not match exhaustively.

### Security
- **Supply-chain hardening** (#27): all GitHub Actions in ci/release/spec-drift
  SHA-pinned to full commit SHAs with `# vX.Y.Z` comments; grype install
  replaced from `curl | sudo sh` with a checksummed download; GitHub token
  permissions scoped to least-privilege per workflow job.
- **Deny yanked crates** (#5): `yanked = "deny"` added to `[advisories]` in
  `deny.toml` so yanked transitive dependencies fail `just check`.
- Bumped `rustls-webpki` 0.103.12 → 0.103.13 (RUSTSEC-2026-0104: reachable
  panic parsing certificate revocation lists, pulled in transitively via
  `.ckeletin/conform` → `ureq` → `rustls`).

## [0.1.0] - 2026-04-13

### Added
- Cargo workspace with 3-crate architecture (domain, infrastructure, cli)
- Compile-time architecture enforcement via crate boundaries
- Violation tests proving crate boundaries hold (trybuild compile-fail tests)
- Output system with standardized JSON envelope and human-readable mode
- Shadow logging — every output operation logged to audit stream
- Three-stream output: stdout (data), stderr (status), log file (audit)
- Layered configuration via figment (defaults → TOML → env vars)
- tracing-based logging with stderr and optional JSON file layers
- Ping example command demonstrating full 4-layer pipeline
- Integration tests via assert_cmd
- Pre-commit hooks via lefthook (fmt, clippy, conventional commits)
- License and advisory checking via cargo-deny
- CI pipeline via GitHub Actions (calls `just check` — SSOT with local)
- AGENTS.md universal agent guide
- CLAUDE.md provider-specific guide

[Unreleased]: https://github.com/peiman/ckeletin-rust/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/peiman/ckeletin-rust/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/peiman/ckeletin-rust/compare/v0.1.0...v0.3.0
[0.1.0]: https://github.com/peiman/ckeletin-rust/releases/tag/v0.1.0
