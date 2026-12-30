<div align="center">

![ckeletin-rust](logo/ckeletin-rust-banner.png)

**AI-first Rust development framework. Ship production CLIs that the compiler keeps honest.**

<!-- Row 1: Build Quality -->
[![Build Status](https://github.com/peiman/ckeletin-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/peiman/ckeletin-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](LICENSE-MIT)
[![Rust](https://img.shields.io/badge/rust-1.96.0-orange)](rust-toolchain.toml)

<!-- Row 2: Project Metadata -->
[![Version](https://img.shields.io/github/v/release/peiman/ckeletin-rust)](https://github.com/peiman/ckeletin-rust/releases)
[![Last Commit](https://img.shields.io/github/last-commit/peiman/ckeletin-rust)](https://github.com/peiman/ckeletin-rust/commits/main)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg)](AGENTS.md)

<!-- Row 3: Community -->
[![GitHub stars](https://img.shields.io/github/stars/peiman/ckeletin-rust?style=social)](https://github.com/peiman/ckeletin-rust/stargazers)
[![Spec](https://img.shields.io/badge/spec-ckeletin-orange)](https://github.com/peiman/ckeletin)

</div>

The version badge is the application release. The framework version a derived project fetches is in `.ckeletin/VERSION`. It is 0.2.42.

---

## TL;DR

ckeletin-rust is an AI-first Rust CLI framework. The architecture is a Cargo workspace, so a layer that imports the wrong crate does not compile. You get production-ready infrastructure with an updatable framework layer, and your application crates stay yours.

- **The compiler is the architecture check** — domain may depend on serde only. Infrastructure re-exports the framework. Only the command library and catalog adapter use clap. A wrong import is a compile error, proved by trybuild
- **Updatable framework** — `.ckeletin/` updates through `just ckeletin-update`. Your crates are not replaced. A local edit under `.ckeletin/` stops the update
- **Agents read one guide** — `AGENTS.md` is the project guide. `CLAUDE.md` imports it and adds only Claude Code behavior. `just check` is the same gate in a hook and in CI
- **Ship with confidence** — 85% line and statement coverage, `cargo deny` on the license allow list, and `just check` before every commit
- **One command setup** — `just init my-app` renames the scaffold. Start from a clone

```bash
git clone https://github.com/peiman/ckeletin-rust.git && cd ckeletin-rust
just init my-app
just build && ./target/release/my-app ping
```

---

## Who Is This For?

**You use AI coding agents and need them to produce correct code.**
`AGENTS.md`, hooks, and crate boundaries mean an agent cannot put clap in the domain crate and have the build succeed. That is what agent-ready looks like in Rust.

**You want to make your own codebase agent-ready.**
Study the pattern: `AGENTS.md`, then behavioral rules, then hooks, then a gate the compiler and `just check` both enforce.

**Your boss needs a CLI by next sprint. You've never built one.**
Clone, `just init`, and the workspace, logging, JSON output, and update mechanism are already there.

**You're a senior dev who's tired of rebuilding the same scaffolding.**
The framework updates on its own schedule. Your `crates/` stay. The next `just ckeletin-update` brings the framework forward and leaves your commands alone.

---

## Agent-Ready Architecture

Most scaffolds produce code that AI agents can write *in* but not write *well in*. Agents guess at module boundaries and drift. ckeletin-rust solves this with **enforcement by the compiler** — the dependency direction is Cargo.toml, and violation tests fail the build when that direction is broken.

### The AI Configuration Stack

```
AGENTS.md          → Universal project guide (any AI assistant)
CLAUDE.md          → Claude Code-specific behavioral rules
lefthook.yml       → fmt, clippy, and gitleaks on commit
just check         → Single gateway: fmt, clippy, test, coverage, deny, health
```

**`AGENTS.md`** is the project guide every agent reads: commands, where code goes, hard rules, and troubleshooting. Provider files do not restate it.

**`CLAUDE.md`** imports `AGENTS.md` and adds only Claude Code behavior.

**Hooks and enforcement** close the loop. Pre-commit runs format, clippy, and a secret scan. `just check` runs the same quality gates regardless of who wrote the code. A domain import of clap, tracing, figment, or the framework crate does not compile.

### Why This Matters

- **Determinism**: `just check` always runs the same recipes. Agents do not invent a different `cargo test` line
- **Architectural memory**: the spec and `AGENTS.md` say why a boundary exists, so an agent does not "simplify" it away
- **Automated enforcement**: trybuild snapshots fail when a forbidden import compiles. There is no honor system
- **Framework evolution**: `just ckeletin-update` replaces `.ckeletin/` and does not edit `crates/`

### Using With AI Agents

**Claude Code**: Reads `CLAUDE.md`, which imports `AGENTS.md`.

**Cursor / Copilot / Codex**: Read `AGENTS.md` directly.

**The pattern is reusable.** The guide, then hooks, then a machine check works in any codebase. ckeletin-rust is the Rust reference for the [ckeletin spec](https://github.com/peiman/ckeletin).

---

## What You Get

ckeletin-rust is both a **scaffold** (clone, `just init`, ship) and a **framework** (`.ckeletin/` keeps updating):

```
my-app/
├── .ckeletin/              # FRAMEWORK — `just ckeletin-update` replaces it
│   ├── crate/src/          # config, logging, output, catalog, build info
│   ├── conform/            # conformance generator (upstream only)
│   ├── scripts/            # init and update scripts
│   └── Justfile            # ckeletin-* recipes
│
├── crates/
│   ├── domain/             # YOUR logic — serde only
│   ├── infrastructure/     # re-exports the framework crate
│   ├── commands/           # YOUR handlers and clap definitions
│   └── cli/                # Binary entry and integration tests
├── ckeletin-project.toml   # YOUR defaults and layer allowlists
├── Justfile                # YOUR aliases: check, test, build, init
└── deny.toml               # YOUR license and advisory policy
```

**The scaffold** gets you started: clone, `just init my-app`, add a command under `crates/`, ship.

**The framework** keeps working: config, tracing, the JSON envelope, and the update guard, replaced independently of your crates.

`ckeletin-project.toml` lives outside `.ckeletin/` and survives an update. That file is where project defaults and the layer allowlists belong.

## Built with ckeletin-rust? Show it

[![Built with ckeletin-rust](https://raw.githubusercontent.com/peiman/ckeletin-rust/main/logo/built-with-ckeletin-rust.svg)](https://github.com/peiman/ckeletin-rust)

This credit can be removed.

The image means this project is built on ckeletin-rust. It does not mean ckeletin-rust endorsed or reviewed the project. Use the image unchanged and link it to the repository above. The badge is a credit, not the licence notice.

Markdown:

```markdown
[![Built with ckeletin-rust](https://raw.githubusercontent.com/peiman/ckeletin-rust/main/logo/built-with-ckeletin-rust.svg)](https://github.com/peiman/ckeletin-rust)
```

HTML:

```html
<a href="https://github.com/peiman/ckeletin-rust">
  <img src="https://raw.githubusercontent.com/peiman/ckeletin-rust/main/logo/built-with-ckeletin-rust.svg" alt="Built with ckeletin-rust" height="20">
</a>
```

Plain text, for a file nobody renders:

```text
Built with ckeletin-rust · https://github.com/peiman/ckeletin-rust
```

Projects that use it are listed in [SHOWCASE.md](SHOWCASE.md).

---

## Quick Start

1. **Clone:**
   ```bash
   git clone https://github.com/peiman/ckeletin-rust.git
   cd ckeletin-rust
   ```
   Rust comes from `rust-toolchain.toml` (1.96.0). Install [just](https://github.com/casey/just).

2. **Initialize with your project name:**
   ```bash
   just init my-app
   ```
   The name is lowercase letters, digits, and hyphens, at most 15 characters. `just init` rewrites the binary name, the crate paths, and the CI temp prefix. A name that is already initialized is refused. `just init my-app true` overrides that guard.

3. **Build and run:**
   ```bash
   just build
   ./target/release/my-app ping
   ```

On this repository, before you initialize it:

```bash
just check
cargo run -p cli -- ping
cargo run -p cli -- --output json catalog
```

---

## Architecture

Cargo checks dependencies between the application layers.

- **Domain** — business types. serde only. A framework import does not compile
- **Infrastructure** — re-exports `.ckeletin/crate`. It does not import domain or clap
- **Commands** — the library parses with clap, calls domain logic and renders through `Output`
- **Entry** — the executable passes its identity to the command library and exits with the returned code
- **Framework** — `.ckeletin/crate`: config, logging, output, catalog, build identity
- **Public, optional** — declare `[layers] public` for a shared library. Domain and infrastructure may depend on it. It must not depend on domain, infrastructure, or the CLI

In new projects, add handlers under `crates/commands/src/` and wire them in `lib.rs`. The executable stays in `crates/cli`. Existing projects keep their layout when updating the framework.

If you use the optional `public_imports_cli.rs` test, copy it from `.ckeletin/tests/violations/` and set the import to your command library's Rust name. The compiler should report that the library is missing. A binary-only CLI has no library to import, so omit this test. The dependency allowlist applies in both layouts.

Other decisions that travel with the scaffold:

- **Dependency injection over mocking** — pass a writer. No mock framework
- **Three streams** — stdout for data, stderr for status, and an audit log file
- **JSON mode** — `--output json` on every command. The default envelope is the total shape from the spec
- **License allow list** — `cargo deny` allows MIT, Apache-2.0, BSD, and ISC. A license that is not on the list fails `just check`
- **Coverage** — `just coverage` fails under 85% line and statement coverage

Conformance against the spec is recorded in **[CONFORMANCE.md](CONFORMANCE.md)**. That file is the count and the evidence. This README does not repeat them.

---

## Key Features

- **Compile-time layers**: the workspace graph is the architecture
- **Structured logging**: tracing, with an audit file on by default. The file stays fail-closed. `log_file_best_effort = true` keeps the command running when the file cannot be written, and prints one stderr warning
- **Typed configuration**: figment. Flags, then environment, then the config file, then `[defaults]` in `ckeletin-project.toml`
- **Command catalog** — `catalog` walks the live clap tree. Integration tests check that each visible command path and long flag appears once in the emitted JSON, with matching requiredness and value handling.
- **Task runner**: one Justfile for check, test, fmt, build, and the framework recipes
- **Update guard**: uncommitted or locally committed framework edits stop `just ckeletin-update`
- **High test coverage**: 85% enforced in CI

---

## Getting Started

### Prerequisites

- **Rust**: the channel in `rust-toolchain.toml` (1.96.0). rustup installs it
- **just**: [casey/just](https://github.com/casey/just)
- **cargo-deny** and **cargo-llvm-cov** for `just check` (see [coverage](#coverage))
- **Git**: for version control and the update fetch

### Check the conformance subject

`just conform` reads the single-line `repository` string in the root
`[workspace.package]` table. Keep that declaration when renaming the project.
The reference checks its mapping. A derived workspace names its repository,
reports that it verified nothing and exits successfully. An absent or
ambiguous identity fails the command.

Use `CKELETIN_REQUIRE_REFERENCE=1 just conform` in automation that needs a
checked reference. A consumer skip then exits unsuccessfully. The release
workflow also compares the vendored spec with the current one.

### Build from Source

```bash
git clone https://github.com/peiman/ckeletin-rust.git
cd ckeletin-rust
just build
```

### Using the Scaffold

```bash
just init my-app
just check
just build
./target/release/my-app --version
```

`just init` starts a new git history, commits it, and tags `v0.0.0`. The commit uses `ckeletin-init` unless `GIT_AUTHOR_NAME` is already set. It does not write a name into the new repository.

---

## Configuration

Figment loads configuration in this order, highest first: CLI flags, environment variables prefixed with `CKELETIN_`, the config file, `[defaults]` in `ckeletin-project.toml`, then framework defaults. `just init` renames the `CKELETIN_` prefix to your project.

```toml
# ckeletin-project.toml
[defaults]
log_level = "debug"
```

```bash
export CKELETIN_LOG_LEVEL=debug
cargo run -p cli -- --output json ping
```

Project defaults never override a flag, an environment variable, or a config file.

---

## Commands

Built-in commands: `ping` (the worked example), `version` (build identity), and `catalog` (the machine-readable command tree). Global flags include `--output text|json`, `--config`, `--verbose`, and `--no-audit`.

Read `data.commands` for operations. Each entry in `data.parser_exits` lists the flags and commands that exit during parsing at a given path. An empty path means the root. For example, `--version` works there but fails after `ping`. The `version` command still returns a normal result. A project with root-only application options also emits `data.root_flags`. Pass those options before the command. These fields extend the shared catalog. Readers that reject unknown keys need updating.

Exit codes: `0` is success, including `--help` and `--version`. `1` is a command or startup failure that did not choose a code. `2` is a clap usage error, printed as plain text before the command runs, even when `--output json` is present. Any other non-zero code is the code that command chose. In `--output json`, `"status":"success"` exits 0 and `"status":"error"` exits non-zero. The envelope `command` field is the path without the program name. These commands are top-level, so the value is `ping`, `version`, or `catalog`.

```bash
cargo run -p cli -- ping
cargo run -p cli -- version
cargo run -p cli -- --output json catalog
just ckeletin-doctor
```

A new command touches the domain type, the CLI handler, the clap enum, and an integration test. `AGENTS.md` lists the files. Skipping one is a compile error.

---

## Development Workflow

Recipes in the root `Justfile` are the same ones CI runs:

```bash
just check     # fmt, clippy, test, coverage, deny, health (before every commit)
just test      # cargo test --workspace
just fmt       # cargo fmt --all
just build     # cargo build --release
just coverage  # 85% line and statement coverage
just ckeletin-doctor
```

### Coverage

Run `cargo install cargo-llvm-cov --version 0.8.7 --locked` for
`just check` and framework updates that invoke it. The pinned Rust toolchain
includes `llvm-tools-preview`. Run `just coverage` to check coverage alone.

Both lines and executable statements must reach 85%. The statement check
parses Rust source and reads execution counts from LLVM's JSON export.
It counts each initialized `let`, expression statement and statement macro
once, including nested statements on the same line. A block's final value,
empty statements, item declarations and uninitialized bindings add no
executable statement. Macro invocations count at the call site. The first
mapped region in each statement determines the hit. Unmapped statements
count as missed, including source for other targets.

The statement denominator covers the workspace packages' `src` trees,
including the CLI entry and shared runtime. Tests, examples, benches,
build scripts and the conformance generator are development tools or
test inputs outside the shipped application. The parser skips functions
marked `#[test]` and files, modules and functions marked `#[cfg(test)]`.
The line check also excludes the generator and the coverage tool itself.
Existing projects own their Justfile and application crates. A framework
update alone does not install this check.

CI also runs conformance, a secret scan, and the scaffold init smoke test. `just check` does not include the init smoke test. That test is slow and upstream-only.

---

## Framework Updates

Your crates and the framework layer are independent:

```bash
just ckeletin-update-dry-run
just ckeletin-update-check-compatibility
just ckeletin-update
```

| Framework (`.ckeletin/`) | Project (yours) |
|--------------------------|-----------------|
| `crate/` — config, logging, output | `crates/domain` — your types |
| `Justfile` — `ckeletin-*` recipes | `Justfile` — check, test, build, init |
| `scripts/` — init and update | `crates/commands` — your commands |
| `VERSION` — framework version | `ckeletin-project.toml` — defaults and allowlists |

The compatibility command tries the selected revision in a disposable copy.
Your check can read committed, staged and working versions of a project file
separately. A staged deletion remains staged even if you have created another
file at that path. The preview copies Git entries (paths, modes and object
IDs). It does not reproduce local index flags such as intent-to-add, Git
hooks or repository settings.

It refreshes the lockfile and runs `cargo check --workspace` even if your own
check builds only the CLI. It then writes the proposed `.ckeletin-imported`
in that copy and runs `just check`. A successful preview does not exercise
commit hooks or guarantee that the working tree is ready for replacement.

An update replaces `.ckeletin/` only. It stops when that tree has uncommitted changes, or a committed difference from the recorded version. `just ckeletin-update discard_local=true` discards a committed difference and says so. It does not discard uncommitted work.

An older updater can mistake a template credit in `Cargo.toml` for the
upstream repository. If it says the update does not apply, first check
`workspace.package.repository`. It must identify your own project.
Multiline strings and escapes need Python 3.11+ or `tomli` for TOML parsing.

For a one-time migration, use a separate, trusted checkout of the fixed
framework at the exact commit you want to install. Run these commands
from the consumer root with the usual `ckeletin-upstream` remote configured.
Set `checkout` to that absolute path and `revision` to its full commit ID.

```bash
recipe="$checkout/.ckeletin/Justfile"
just --working-directory "$PWD" --justfile "$recipe" ckeletin-update-dry-run "$revision"
just --working-directory "$PWD" --justfile "$recipe" ckeletin-update-check-compatibility "$revision"
just --working-directory "$PWD" --justfile "$recipe" ckeletin-update "$revision"
```

Continue only after each preceding command succeeds. This uses the new
identity check before downloading, preserving the local change checks.
Confirm the result shows `updated`, `kept: true` and your exact
`target_revision`. Subsequent updates use the ordinary project recipe.

In `just ckeletin-check-update json`, `update_available` compares versions.
`upstream_revision` identifies the Git commit used to read the upstream
version. Two commits can carry the same version. The update command resolves
its target separately. Check `target_revision` for the selected commit
and `kept` to see whether the replacement stayed in the project.
A stop before target selection has no target revision. A manual
continuation without the original selection reports a null revision.

Repeating `just ckeletin-update` for the recorded commit returns `up_to_date` when the framework tree matches. It leaves the lockfile and staged work untouched.

If replacement is interrupted, first confirm the updater has stopped. Save
the worktree and index, then inspect staged and unstaged changes against
the pre-update commit. If HEAD is unchanged, restore only the updater's
changes under `.ckeletin/` and to `Cargo.lock` from that commit in both
the index and worktree. Preserve unrelated edits and drafts. If HEAD moved,
inspect the commit before choosing what to retain. Rebuild with
`cargo build --workspace --locked` and run the previous application before
retrying. The upstream [consumer tests](https://github.com/peiman/ckeletin/tree/main/acceptance)
exercise this recovery after checkout.

The framework version and the application release tag are different sequences. `just ckeletin-update v0.4.0` follows an application tag that already exists. It does not look up `.ckeletin/VERSION`.

---

## Contributing

1. Fork and create a feature branch
2. Make the change and run `just check`
3. Commit with a [Conventional Commits](https://www.conventionalcommits.org/) subject
4. Open a PR against `main`

`AGENTS.md` is the guide for where the change belongs.

---

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
