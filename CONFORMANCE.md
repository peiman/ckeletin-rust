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
decision. For the latter two, explain the gap and why it remains. The gate
can check for an explanation. Reviewers must judge whether it is accurate
and whether a decision is missing from both records.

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

**ARCH-006 note.** `main.rs` supplies the binary name and package version, calls the command library and exits. The entry test checks the syntax of that bootstrap. Review the work done inside the command library separately.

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
| CKSPEC-ENF-003 | Document enforcement gaps | declared | Partial and manual decisions require a gap. Review the explanation. |
| CKSPEC-ENF-004 | Enforcement audit table | declared | The gate compares decisions with `conformance-mapping.toml`. `enforcement_audit.rs` checks the cargo-deny and commit message rows. |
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
| CKSPEC-AGENT-006 | Machine-readable command catalog | declared | The CLI test compares emitted JSON with visible clap paths recursively. Checks visible long flags, requiredness and value handling. Optional exclusive_groups and value_count omitted. |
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
| Four-layer architecture | Cargo workspace boundaries | compiler and tests | Full | trybuild and `entry_boundary.rs` | — |
| Directed dependencies | Cargo manifests and metadata for entry, commands, domain and infrastructure | compile-time and tests | Full | trybuild and `entry_boundary.rs` | — |
| CLI framework isolation | Cargo restricts clap to commands and the catalog adapter | compile-time and tests | Full | trybuild and `entry_boundary.rs` | — |
| Business logic isolation | domain Cargo.toml excludes infra deps | compile-time | Partial | trybuild import failures | Cargo separates crates. Module boundaries within the domain crate need design review. |
| Infrastructure independence | infra Cargo.toml excludes domain/cli | compile-time | Full | trybuild import failures | — |
| Dependency boundary allowlist | arch_allowlist.rs invariant tests | script | Full | tests assert exact dep sets | Adding a dep requires updating the allowlist |
| Output isolation (domain/infra) | clippy print_stdout/print_stderr = deny | linter | Full | probe verified (println! in domain → clippy error) | cli crate is exempt (presentation layer) |
| Package location enforcement | `package_location.rs` and `arch_allowlist.rs` | test | Partial | Loose files and renamed private dependency | The dependency walk uses the host and default features. Review other targets and features separately. |
| Entry point minimality | `entry_boundary.rs` checks bootstrap syntax | test | Partial | `catches_work_inside_the_entry` | The syntax check cannot judge the work delegated to commands. |
| Dependency injection over mocking | `mock_dependencies.rs` checks four exact package names | test | Partial | `checks_exact_package_names_only` | A package name cannot establish injection quality or whether an exception is justified. |
| Three-stream output separation | Output and CLI tests inspect stdout, stderr and the audit log | test | Partial | `output.rs` and `cli.rs` | Review new output paths that the sampled commands do not exercise. |
| Machine-readable output mode | CLI tests check JSON envelopes and exit codes | test | Partial | `cli.rs` | Review combinations and new commands outside the tested cases. |
| Code formatting | cargo fmt + lefthook | pre-commit | Full | — | No violation test |
| Lint standards | clippy -D warnings | pre-commit | Full | — | No violation test |
| License + advisory scanning | cargo-deny | `just check` and CI | Full | — | PR history checks licenses, bans and sources. Advisories run on the tip. No violation test. |
| Secret scanning | gitleaks | pre-commit and CI | Partial | `ci_temp.rs` checks the CI gate | The hook scans staged changes only when gitleaks is installed. CI scans history outside the scheduled run. |
| Coverage threshold | Line and statement floors for [the covered sources](README.md#coverage) | `just check` and CI | Full | — | See the documented exclusions. |
| Conformance completeness (fwd) | `just conform` fail-on-unmapped | CI (script) | Full | `find_unmapped_*` in conform | — |
| Conformance completeness (rev) | `just conform` fail-on-extra | CI (script) | Full | `find_extra_*` in conform | — |
| Dangling evidence anchors | `just conform` file/symbol check | CI (script) | Full | `dangling_anchor_*` in conform | — |
| CONFORMANCE.md header sync | `just conform` version+count check | CI (script) | Full | `conformance_md_header_parse_*` in conform | — |
| Enforcement inventory | `just conform` and `just conform-report` | script | Partial | `rejects_missing_or_substituted_decisions` | Matching names cannot establish that the mechanisms work or that every decision was recorded. |
| Conformance violation proof | `just conform` checks test files | CI (script) | Partial | `lacks_proof_*` in conform | References alone cannot show whether a test catches the intended fault. |
| Anchored evidence | `just conform` checks declaration anchors | CI (script) | Full | `anchored_declaration_passes`, `unanchored_declaration_is_rejected` | — |
| Conformance gate on release | `release.yml` publish `needs: conform` | CI | Full | — | — |
| Tag/version reconciliation | `release.yml` tag == CARGO_PKG_VERSION | CI | Full | — | — |
| Spec freshness vs. latest | scheduled `spec-drift.yml` opens an issue | CI (scheduled) | Full | — | Detects drift; reconciling it is a human action |
| Published report determinism | `just conform` report sync-check | CI (script) | Full | `report_projection_is_deterministic`, `sync_check_detects_drift` | — |
| Violation test drift guard | `violation_drift_guard.rs` byte-identity | script | Full | test asserts byte-identity | Adding a new violation file requires updating both copies |
| Build identity in version | `build.rs` bakes commit/date; honest "unknown" | script | Full | `version_command_json_has_fields` | — |
| Shadow logging | tracing events (data) + default-on audit | script | Full | output.rs + cli.rs audit tests | — |
| TDD / atomic commits / changelog curation | Maintainer review of changes and release text | honor system | Honor-system | N/A | A snapshot cannot show edit order, commit intent or human approval. |
| Conventional commits | lefthook | commit-msg | Partial | — | The optional hook checks only the subject and rejects breaking changes marked with `!`. The CI workflow has no subject check. |
| Scaffold init flow | `init_smoke` test | CI (upstream-only) | Full | `init_smoke` | — |

---

## Cross-Implementation Observations (Principle 10)

1. **Compile-time enforcement of architecture is real in Rust.** Cargo workspace crate boundaries make the compiler the linter; Go needs go-arch-lint. Both satisfy the requirements; `enforcement_level` makes the difference visible.

2. **Conformance reporting rots faster than code.** This report drifted from the code (the generator existed but the prose said it didn't; the spec advanced from v0.3.0 through v0.8.0). The fix is structural: `conformance-mapping.toml` is the SSOT, `just conform` validates it, CI gates it, and the new CONFORMANCE.md header sync check means a spec bump that updates the mapping without updating the prose fails the gate immediately — prose can no longer silently diverge.

3. **Honest partials beat false "met"s — then close them.** OUT-004 shadow logging was first reported `partial` (rather than claimed met-with-a-hedge), making the gap visible; it was then implemented properly and is now genuinely met. Truth-Seeking (Principle 1): surface the gap, don't bury it in a "when enabled" qualifier, then fix it.

4. **A scaffold's headline flow must be gated.** `just init` shipped broken (issue #1) because its guard test was `#[ignore]`d and never run in CI. The lesson for the spec: enforcement claims include the *scaffold's own* tooling, not just the generated project.

5. **Hermetic conform + a drift watcher beats live-fetch — a deliberate divergence.** ckeletin-go's `conform` live-fetches the spec, so its gate verifies against the latest spec but breaks when the network or the spec repo is down. ckeletin-rust instead gates against a *committed* `conformance/requirements.json` snapshot (reproducible, offline, deterministic) and pairs it with a scheduled `spec-drift.yml` that watches the live spec and files an issue when it advances. Both are defensible; the divergence is recorded here.

6. **Declarations and results have different evidence.** The generator checks the mapping and its anchors. A claim of verification requires an observation at the assessed revision. Human review of a final changelog may accept the draft unchanged.

7. **Evidence anchors must be live, not cited-and-forgotten.** Wave 2 found a stale anchor: OUT-004 cited `audit_log_written_by_default`, a test that no longer exists (it was renamed). The dangling anchor gate now catches this class automatically: every file-path anchor in the mapping must exist on disk, and `file.rs::fn_name` anchors must have the named symbol present in the file.
