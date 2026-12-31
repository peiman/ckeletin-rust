# Ckeletin Spec v0.20.0 — Rust Conformance Report

**Implementation:** ckeletin-rust
**Spec version:** 0.20.0
**Report date:** 2026-12-29
**Total:** 48 requirements mapped. Execution and human review are recorded separately.

This report is reconciled with `conformance-mapping.toml` (the machine-readable
source of truth) and is validated by `just conform` (`.ckeletin/conform/`),
which runs in CI. When prose and mapping disagree, the mapping wins and this
file is corrected to match.

The gate checks the header and compares the audit table with the mapping.
Every architecture title supplies a decision. For additional decisions, put
the name in `audit_decisions` under the relevant requirement and add a row
to the table. Use one line per row. The table owns the mechanisms, statuses
and gaps. Keep scope in the mechanism or gap column.

**Full** means the named check covers the stated boundary. **Partial** means
some part still needs review. **Honor-system** means people enforce the
decision. Name the tool and what it checks, or describe the manual process
if nothing is automated. For partial and manual decisions, explain what
people still review and why. The gate rejects empty cells and common
placeholders in the required mechanism and gap fields. Reviewers must judge
whether the explanation is specific and accurate, whether another check
could help and whether either record omits a decision.

---

## Architecture

| ID | Title | Status | Enforcement | Violation Test / Evidence |
|----|-------|--------|-------------|----------------|
| CKSPEC-ARCH-001 | Four-layer architecture | declared | test | Workspace structure; `crates/domain/tests/violations/domain_imports_infrastructure.rs` |
| CKSPEC-ARCH-002 | Directed dependencies | declared | compile-time | `domain_imports_infrastructure.rs`, `infra_imports_domain.rs`, `entry_boundary.rs` |
| CKSPEC-ARCH-003 | CLI framework isolation | declared | compile-time | `domain_imports_clap.rs`, `infra_imports_clap.rs`, `entry_boundary.rs` |
| CKSPEC-ARCH-004 | Business logic isolation | declared | compile-time | `domain_imports_figment.rs`, `domain_imports_tracing.rs` (see note) |
| CKSPEC-ARCH-005 | Infrastructure independence | declared | compile-time | `infra_imports_domain.rs` |
| CKSPEC-ARCH-006 | Entry point minimality | declared | test | `entry_boundary.rs` checks the bootstrap (see note) |
| CKSPEC-ARCH-007 | Package location enforcement | declared | test | `crates/cli/tests/package_location.rs` |

**Evidence:** `crates/domain/Cargo.toml` lists only `serde`. `crates/infrastructure/Cargo.toml` has no domain or cli dependency. Writing `use clap::Parser` in domain → compiler error E0432. Seven trybuild compile-fail tests (five domain + two infra) verify the boundaries on every `cargo test`. Dependency allowlist invariant tests in `.ckeletin/crate/tests/arch_allowlist.rs` make adding a forbidden dep a loud CI failure.

**ARCH-004 note:** the compile-time claim applies to the cross-crate boundary — domain cannot import infrastructure/cli, enforced by Cargo. Intra-crate module isolation within the single `domain` crate is enforced at design level: Rust cannot cheaply compile-time-enforce intra-crate module boundaries. The multi-crate split is the documented upgrade path when domain grows. Routed to spec feedback (Wave 4) for requirement calibration.

**ARCH-006 note.** `main.rs` supplies the binary name and package version, calls the command library and exits. The entry test reads the sole binary target from Cargo metadata and checks the syntax of its bootstrap, even if the source moves. Review the work done inside the command library separately.

**ARCH-007** checks files on disk, including loose sources Cargo never builds.
The framework checks direct declarations for public crates across targets.
The workspace test follows resolved normal and build dependencies from each
public crate through other workspace members to the configured private layers.
It uses the host platform and Cargo's default workspace feature resolution.
A helper's dev-only dependencies are outside that path. The walk stops at
external packages. The scaffold has no public crate by default, so a temporary
workspace exercises the check with a renamed private dependency and a loose
source file. Run `cargo test --locked -p cli --test package_location` to
replay it. The fixture runs the workspace test itself and requires a
failing status with the expected path. The restored workspace must pass.

---

## Enforcement

| ID | Title | Status | Evidence |
|----|-------|--------|----------|
| CKSPEC-ENF-001 | Automated enforcement required | declared | Lefthook runs fmt and clippy at `pre-commit` and checks the subject at `commit-msg`. `just check` runs cargo-deny locally and in CI. |
| CKSPEC-ENF-002 | Enforcement ladder | declared | compile-time (architecture), linter (OUT-005), CI (coverage, conform, init-smoke) |
| CKSPEC-ENF-003 | Document enforcement gaps | declared | The gate checks for a mechanism and requires gap text for partial and manual decisions. Review the scope and reasoning. |
| CKSPEC-ENF-004 | Enforcement audit table | declared | The gate compares decisions with `conformance-mapping.toml`. `enforcement_audit.rs` checks hook and gate wiring and samples decisions independently of the mapping. |
| CKSPEC-ENF-005 | Conformance mapping completeness | declared | `just conform` is hermetic by default; checks both directions (spec IDs not in mapping, AND mapping IDs not in spec) |
| CKSPEC-ENF-006 | Violation tests for enforcement claims | declared | 7 trybuild violation tests; `just conform` verifies each declared violation-test file exists and flags unproven above-honor claims |
| CKSPEC-ENF-007 | Automatic feedback signals | declared | The report flags missing checks and violation tests and prompts review of weaker enforcement. |
| CKSPEC-ENF-008 | Anchored conformance evidence | declared | `just conform` **exits non-zero** on any declaration with no check, violation test, or written `violation_evidence`; unit tests `anchored_met_passes` / `unanchored_met_is_rejected` |
| CKSPEC-ENF-009 | Conformance gate on release | declared | `.github/workflows/release.yml` gates `publish` on the `conform` job (`needs:`); scheduled `spec-drift.yml` watches the live spec |
| CKSPEC-ENF-010 | Published machine-readable conformance report | declared | Deterministic `conformance-report.json` projected from the mapping; `just conform` sync-checks it (fails on drift); unit tests `report_projection_is_deterministic` / `sync_check_detects_drift` |
| CKSPEC-ENF-011 | Tooling robustness to nested checkouts | declared | Explicit Cargo members and nested project tests for scaffold and audit-path checks. Other tools remain unverified. |

**Generator:** `just conform` runs the `ckeletin-conform` crate (`.ckeletin/conform/`). It loads the committed `conformance/requirements.json` snapshot (hermetic — no network; `--refresh` re-fetches from the spec repo), checks both completeness directions (ENF-005), enforces the anchoring gate (ENF-008), validates dangling evidence anchors (file paths and test symbols), sync-checks the published report (ENF-010), checks CONFORMANCE.md header version/count, runs each mapped check with failure output surfaced, verifies declared violation-test files exist (ENF-006), and emits feedback signals (ENF-007). Gated by the CI `conform` job.

**ENF-005 (bidirectional, corrected):** the generator now checks BOTH directions: spec IDs absent from the mapping (unmapped requirements) AND mapping IDs not in the spec (stale/invented IDs that inflate totals). Both directions fail the gate. Evidence text corrected from "live, with vendored fallback" to the accurate "hermetic by default, `--refresh` for deliberate update."

**ENF-006** requires a violation test or a written explanation for enforcement claims above the honor system. Existence alone does not establish that the check exercises the requirement.

**ENF-008** requires evidence for each declaration. The family assessment reports which obligations have independently verified results and which need review.

**ENF-009 release gate (updated):** `release.yml` is tag-triggered (`v*`); its `publish` job declares `needs: conform`. A new step asserts the pushed tag (`vX.Y.Z`) equals the cli package's `CARGO_PKG_VERSION` — preventing the historical incident where `v0.2.0` was cut from package version `0.1.0`. Tag-namespace note: future ckeletin framework pins may use a `ckeletin-v*` prefix to distinguish from binary release tags.

**ENF-010 published report:** `conformance-report.json` at the repo root is a deterministic projection of `conformance-mapping.toml` — sorted keys, alphabetical fields, no timestamp.

---

## Testing

| ID | Title | Status | Evidence |
|----|-------|--------|----------|
| CKSPEC-TEST-001 | Test-driven development | declared | Honor system; git history shows test+impl atomicity |
| CKSPEC-TEST-002 | Minimum coverage threshold | declared | `just check` requires 85% of executable statements and 85% of lines. See [coverage scope](README.md#coverage). |
| CKSPEC-TEST-003 | Dependency injection over mocking | declared | Writer injection in `Output`; `mock_dependencies` checks four exact package names in `Cargo.lock` |
| CKSPEC-TEST-004 | Atomic test commits | declared | Honor system; git history |
| CKSPEC-TEST-005 | Exercise the candidate in a generated application | declared | Consumer acceptance runs the shared suite against the PR head |

---

## Output

| ID | Title | Status | Enforcement | Evidence |
|----|-------|--------|-------------|----------|
| CKSPEC-OUT-001 | Three-stream output separation | declared | script | stdout (data), stderr (status via tracing), file (audit) |
| CKSPEC-OUT-002 | Machine-readable output mode | declared | script | `--output json`; `crates/cli/tests/cli.rs` verifies the JSON envelope on stdout |
| CKSPEC-OUT-003 | Standardized output envelope | declared | script | `Envelope { status, command, data, error }`; `output::tests::envelope_*` |
| CKSPEC-OUT-004 | Shadow logging | declared | script | Commands audit rendered data by default. Early clap exits leave the audit log untouched. `--no-audit` opts out. |
| CKSPEC-OUT-005 | Output isolation from business logic | declared | linter | `print_stdout = "deny"` + `print_stderr = "deny"` in domain/infra/.ckeletin/crate `[lints.clippy]` (see note) |
| CKSPEC-OUT-006 | Build identity in version output | declared | script | `version` and `--version` share the executable's version and Git metadata. `just init-smoke` tests an independently versioned executable. |

**OUT-004:** every `Output` method shadow-logs the rendered data to the audit layer. File audit logging is on by default, active in both human and JSON modes. Tests: `audit_log_written_under_config_home_by_default`, `no_audit_flag_disables_the_log_file`, and `audit_log_content_contains_output_success_event_and_data` in `crates/cli/tests/cli.rs`.

**OUT-005 note (corrected from compile-time to linter):** domain and infrastructure previously had no lint preventing `println!` — only the absence of `std::io` imports via the Cargo dependency boundary. Wave 2 added `[lints.clippy] print_stdout = "deny" / print_stderr = "deny"` to `crates/domain/Cargo.toml`, `crates/infrastructure/Cargo.toml`, and `.ckeletin/crate/Cargo.toml`. This fires at `cargo clippy` time (the `linter` enforcement rung), not just at link time. The cli crate is exempt as the designated presentation layer. Verified: adding `println!("x")` to domain produces `error: use of println!` and fails `just ckeletin-clippy`.

---

## Agent Readiness

| ID | Title | Status | Evidence |
|----|-------|--------|----------|
| CKSPEC-AGENT-001 | Universal agent guide | declared | `crates/cli/tests/universal_guide.rs` checks for a readable, nonblank root guide |
| CKSPEC-AGENT-002 | No provider-specific content in universal guide | declared | The guide test checks direct provider instructions. Other wording needs review. |
| CKSPEC-AGENT-003 | Provider-specific guides follow provider guidance | declared | `CLAUDE.md` references `AGENTS.md` |
| CKSPEC-AGENT-004 | Agent guide completeness | declared | Review the instructions against real build, test and troubleshooting tasks |
| CKSPEC-AGENT-005 | CLI as the agent interface | declared | `--output json` machine-readable mode; no protocol layer required |
| CKSPEC-AGENT-006 | Machine-readable command catalog | declared | CLI tests compare dispatch paths and flags in both directions. Root options and parser exits are separate. Optional exclusive_groups and value_count omitted. |
| CKSPEC-AGENT-007 | Scaffold artifact ownership boundary | declared | `init.sh` strips upstream-only evidence/prose at scaffold time, keeps `.ckeletin/` + `ckeletin-project.toml`, and keeps upstream-only-applicability artifacts inert (slug-guarded conform recipes, `github.repository`-gated spec-drift); asserted by `init_smoke` |

---

## Changelog

| ID | Title | Status |
|----|-------|--------|
| CKSPEC-CL-001 | CHANGELOG.md in repository root | declared |
| CKSPEC-CL-002 | Keep a Changelog format | declared |
| CKSPEC-CL-003 | ISO 8601 dates | declared |
| CKSPEC-CL-004 | Semantic Versioning | declared |
| CKSPEC-CL-005 | Unreleased section | declared |
| CKSPEC-CL-006 | Human review before release | declared |
| CKSPEC-CL-007 | Version comparison links | declared |

---

## Framework Updates

| ID | Title | Status | Evidence |
|----|-------|--------|----------|
| CKSPEC-UPD-001 | Notice when a newer framework version exists | declared | `ckeletin-health` runs `check-framework-update.sh`; semver of `.ckeletin/VERSION`; non-fatal; off in CI; `framework_update_notice.rs` |
| CKSPEC-UPD-002 | One command updates only the framework | declared | `just ckeletin-update` replaces `.ckeletin/` only and stops on a local framework difference; `discard_local=true` discards a committed difference; dry-run and check-compatibility; `update_mechanism.rs` |
| CKSPEC-UPD-003 | Machine-readable update status | declared | `just ckeletin-check-update json` and `CKELETIN_UPDATE_RESULT`, including `reason` and `discarded` on a stop |
| CKSPEC-UPD-004 | Project defaults survive a framework update | declared | `[defaults]` in repo-root `ckeletin-project.toml`, embedded by `Config::load`; unknown keys fail; other tables ignored |
| CKSPEC-UPD-005 | Preserve consumer work and make updates recoverable | declared | Update tests cover replay, staged files and rollback. The shared suite stops the updater during checkout and verifies recovery |

---

## Enforcement Audit Table (CKSPEC-ENF-004)

| Decision | Mechanism | Level | Status | Violation Test | Gap |
|----------|-----------|-------|--------|----------------|-----|
| Four-layer architecture | Cargo workspace and `entry_boundary.rs` | compiler and tests | Partial | trybuild and entry dependency tests | Crate boundaries cannot establish which layer owns a calculation. |
| Directed dependencies | Cargo manifests and `entry_boundary.rs` | compiler and tests | Partial | trybuild and entry dependency tests | Review paths through intermediate crates. The entry test reads direct dependencies only. A graph walk could flag indirect edges, but classifying a new crate requires a layer assignment. |
| CLI framework isolation | Cargo and the runtime parser denylist in `arch_allowlist.rs` | compiler and tests | Partial | trybuild checks direct clap imports | The runtime check recognizes four dependency keys. Aliases and target tables can escape it. |
| Business logic isolation | domain Cargo.toml excludes infra deps | compile-time | Partial | trybuild import failures | Cargo separates crates. Module boundaries within the domain crate need design review. |
| Infrastructure independence | Infrastructure manifest excludes domain and commands | compiler and tests | Partial | trybuild rejects domain and clap imports | Review indirect dependencies and changes to the re-export shim. Cargo allows a helper crate to expose types from its own dependencies. A dependency graph alone cannot identify which types the shim should expose. |
| Dependency boundary allowlist | `arch_allowlist.rs` compares normal dependency keys with project lists and public exceptions | test | Partial | Extra and missing keys | Keys alone miss renamed packages and target tables. Review the reasons for exceptions. |
| Output isolation (domain/infra) | Clippy denies print_stdout and print_stderr in domain, infrastructure and runtime | linter | Partial | Print macros trigger the lints | Direct writer calls bypass these lints. Commands and entry lack them. |
| Package location enforcement | `package_location.rs` and `arch_allowlist.rs` | test | Partial | Loose files and renamed private dependency | The dependency walk uses the host and default features. Review other targets and features separately. |
| Nested checkout boundaries | `package_location.rs` and `scaffold_leftover_guard.rs` | test | Partial | Foreign tree beside owned sources | Marker fixtures cover selected layouts and scanners. |
| Entry point minimality | `entry_boundary.rs` checks the source Cargo selects for the executable against the expected call to `commands::run` and exit forwarding | test | Partial | `catches_work_inside_the_entry`, `checks_the_declared_binary_even_when_main_rs_remains` | Review the work delegated to commands. The same call can hide different logic. Tests can cover known cases, but deciding which layer owns a calculation requires design context. |
| Dependency injection over mocking | `mock_dependencies.rs` checks four exact package names | test | Partial | `checks_exact_package_names_only` | A package name cannot establish injection quality or whether an exception is justified. |
| Three-stream output separation | Output and CLI tests inspect stdout, stderr and the audit log | test | Partial | `output.rs` and `cli.rs` | Review new output paths that the sampled commands do not exercise. |
| Machine-readable output mode | CLI tests check JSON envelopes, command names and exit codes after parsing | test | Partial | `cli.rs` | Help, version flags and usage errors exit before dispatch. Review new commands and flag combinations. |
| Typed output and errors | `Output::success` requires Serialize and Display. Output tests cover the total envelope and message helper | compiler and tests | Partial | `json_message_wraps_text_in_structured_data_field` | A bare string still type-checks. The optional prose style changes the envelope. |
| Layered configuration | `config.rs` tests project defaults, file and environment precedence. CLI tests check overrides | test | Partial | `unknown_project_default_key_fails_load` | Review new application settings and precedence combinations outside the sampled options. |
| Parser-derived catalog | `cli.rs` compares dispatch paths and long flags in both directions and separates root options and parser exits | test | Partial | `catalog_rejects_inventions` | Review aliases, short forms, positional arguments and option combinations. The catalog comparison uses long flags. More parser tests could cover specific combinations, but valid combinations depend on the command. |
| Code formatting | cargo fmt | optional hook, `just check` and CI | Full | — | No violation test |
| Lint standards | clippy -D warnings | optional hook, `just check` and CI | Full | — | No violation test |
| License + advisory scanning | cargo-deny | `just check` and CI | Full | — | PR history checks licenses, bans and sources. Advisories run on the tip. No violation test. |
| Secret scanning | gitleaks | pre-commit and CI | Partial | `ci_temp.rs` checks the CI gate | The hook scans staged changes only when gitleaks is installed. CI scans history outside the scheduled run. |
| Dependency risk reporting | CycloneDX and Grype fail on High or above outside scheduled runs | CI | Partial | — | The scan uses the selected binary package. Scheduled and manual cargo-geiger reports are advisory. |
| Coverage threshold | 85% each for lines and statements in [covered sources](README.md#coverage) | `just check` and CI | Full | `exact_statement_floor` | See the documented exclusions. |
| Generated application checks | Pinned native and consumer jobs test the PR head | CI | Partial | `consumer_acceptance.rs` checks job wiring | Examples cover selected platforms and customizations. Wiring alone cannot establish behavior. |
| Test isolation | Cargo runner gives test processes private home, temp and Git settings | script and tests | Partial | `test_runner.rs` | Tests in the same process still share state. |
| Shared quality gate | `just check` runs workspace tests, quality checks, coverage and health locally and in CI | script and CI | Partial | `ci_temp.rs` checks the historical subset | PR history runs a subset. Running the full gate locally before every commit is voluntary. |
| Conformance completeness (fwd) | `just conform` fail-on-unmapped | CI (script) | Full | `find_unmapped_*` in conform | — |
| Conformance completeness (rev) | `just conform` fail-on-extra | CI (script) | Full | `find_extra_*` in conform | — |
| Dangling evidence anchors | `just conform` checks violation test paths and recognizes selected file and function references in prose | script | Partial | `dangling_anchor_*` | Prose paths need a slash and a recognized suffix. Shell and Python paths are missed. |
| CONFORMANCE.md header sync | `just conform` compares the first version and requirement count matches | script | Partial | `conformance_md_header_parse_*` | Matches can occur outside the header. Report generation skips this comparison. |
| Enforcement inventory | `just conform` and `just conform-report` | script | Partial | `rejects_missing_or_substituted_decisions` | Matching names cannot establish that the mechanisms work or that every decision was recorded. |
| Conformance violation proof | `just conform` requires a violation test or evidence above honor system | script | Partial | `lacks_proof_*` | References alone cannot show whether a test catches the intended fault. |
| Anchored evidence | `just conform` requires a check, violation test or evidence for declarations | script | Partial | `unanchored_declaration_is_rejected` | A nonblank command or explanation can be irrelevant. |
| Conformance gate on release | `release.yml` requires current spec bytes and `just conform` before reference publication | CI | Full | — | Derived releases announce that reference checks do not apply. |
| Tag/version reconciliation | `release.yml` compares the tag with the first binary package version and checksums the first binary. `version_sync.rs` compares the runtime crate with .ckeletin/VERSION | CI and tests | Partial | `crate_version_matches_version_file` | Multiple binaries make the selected application depend on metadata order. |
| Spec freshness vs. latest | `spec-drift.yml` opens an issue on version drift | scheduled CI | Partial | — | Same-version content changes need the release comparison. Reconciliation is manual. |
| Published report determinism | `just conform` report sync-check | CI (script) | Full | `report_projection_is_deterministic`, `sync_check_detects_drift` | — |
| Violation test drift guard | `violation_drift_guard.rs` compares the first matching copy per template | test | Partial | Byte comparison and separate public CLI library check | Unpaired files and additional copies can escape comparison. Consumers can opt out of byte checks. |
| Compiler snapshot stability | `rust-toolchain.toml` pins rustc for trybuild diagnostics | toolchain and tests | Partial | Compile-fail snapshots | Review snapshot changes and keep CI pins aligned when upgrading Rust. |
| Build identity in version | `build.rs` samples Git and warns on fallback to unknown | build script and tests | Partial | `version_json_commit_is_real_sha_not_unknown` | SHA shape cannot establish repository identity. The test skips archives. |
| Shadow logging | Output events and default-on audit with an opt-in best-effort mode | test | Partial | `cli.rs` and `logging_permissions.rs` | The nonblocking queue can drop events. New files after rotation inherit the process umask. |
| TDD / atomic commits / changelog curation | Maintainer review of changes and release text | honor system | Honor-system | N/A | A snapshot cannot show edit order, commit intent or human approval. |
| Conventional commits | lefthook | commit-msg | Partial | — | The optional hook checks only the subject and rejects breaking changes marked with `!`. The CI workflow has no subject check. |
| Changelog structure | `just conform` checks release sections, versions, dates and links | script | Partial | `checks_every_release` | Syntax cannot establish whether the recorded history is accurate. |
| Universal and provider guides | `universal_guide.rs`, `provider_instructions.rs` and `provider_guides.rs` | test | Partial | `rejects_directives_beside_references` | Pattern checks cannot judge completeness or recognize every provider instruction. |
| Consumer identity | `scaffold_leftover_guard.rs` scans the consumer's functional files for the scaffold name | test | Partial | `consumer_leftover_in_workflow_fails_with_location` | Only selected files are checked. The guard skips upstream, comments and repository conditions. Review release paths after renaming. |
| Scaffold init flow | `init_smoke` initializes, tags and tests a stock project | upstream CI | Partial | `init_produces_committed_compilable_project` | A fresh example cannot establish that customized projects survive upgrades. |
| Update notices | `framework_update_notice.rs` checks version comparisons, JSON and opt-outs | test | Partial | Older and offline upstream fixtures | Offline checks can stay silent. Fixtures cannot bound real network delays. |
| Framework ownership | `update_mechanism.rs` checks replacement of .ckeletin and preservation of project work. `framework_purity.rs` checks known literals. `framework-local-diff.sh` exempts the upstream from self-update | test | Partial | Local edit and staged file fixtures, `update_guard.rs` | Identity depends on workspace repository metadata. Updates also maintain Cargo.lock and the import record. Review project-specific migrations and new identity literals. |
| Update recovery | `update_mechanism.rs` checks disposable previews, local differences, status and compile rollback | test | Partial | `update_compile_fail_rolls_back_cleanly` | Project gate failures keep the candidate for repair. Installed updater versions and custom gates differ. |

---

## Cross-Implementation Observations (Principle 10)

1. **Compile-time enforcement of architecture is real in Rust.** Cargo workspace crate boundaries make the compiler the linter; Go needs go-arch-lint. Both satisfy the requirements; `enforcement_level` makes the difference visible.

2. **Conformance reporting rots faster than code.** This report drifted from the code (the generator existed but the prose said it didn't; the spec advanced from v0.3.0 through v0.8.0). The fix is structural: `conformance-mapping.toml` is the SSOT, `just conform` validates it, CI gates it, and the new CONFORMANCE.md header sync check means a spec bump that updates the mapping without updating the prose fails the gate immediately — prose can no longer silently diverge.

3. **Honest partials beat false "met"s — then close them.** OUT-004 shadow logging was first reported `partial` (rather than claimed met-with-a-hedge), making the gap visible; it was then implemented properly and is now genuinely met. Truth-Seeking (Principle 1): surface the gap, don't bury it in a "when enabled" qualifier, then fix it.

4. **A scaffold's headline flow must be gated.** `just init` shipped broken (issue #1) because its guard test was `#[ignore]`d and never run in CI. The lesson for the spec: enforcement claims include the *scaffold's own* tooling, not just the generated project.

5. **Hermetic conform + a drift watcher beats live-fetch — a deliberate divergence.** ckeletin-go's `conform` live-fetches the spec, so its gate verifies against the latest spec but breaks when the network or the spec repo is down. ckeletin-rust instead gates against a *committed* `conformance/requirements.json` snapshot (reproducible, offline, deterministic) and pairs it with a scheduled `spec-drift.yml` that watches the live spec and files an issue when it advances. Both are defensible; the divergence is recorded here.

6. **Declarations and results have different evidence.** The generator checks the mapping and its anchors. A claim of verification requires an observation at the assessed revision. Human review of a final changelog may accept the draft unchanged.

7. **Evidence anchors must be live, not cited-and-forgotten.** Wave 2 found a stale anchor: OUT-004 cited `audit_log_written_by_default`, a test that no longer exists (it was renamed). The dangling anchor gate now catches this class automatically: every file-path anchor in the mapping must exist on disk, and `file.rs::fn_name` anchors must have the named symbol present in the file.
