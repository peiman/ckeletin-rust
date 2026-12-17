# Project task runner
# Framework tasks imported from .ckeletin/Justfile

import '.ckeletin/Justfile'

# Single gateway — all checks (CKSPEC-ENF-001)
check: ckeletin-check test coverage ckeletin-health ckeletin-health-lock
    @echo "All checks passed."

# Run tests. cargo-nextest is not the gate: a missing binary and a failed
# run must not look the same, and CI does not install nextest.
test:
    cargo test --workspace

# Auto-format all code (the write counterpart to `just ckeletin-fmt-check`)
fmt:
    cargo fmt --all

# TEST-002. Preserve the line floor and independently check Rust statements.
# Exclude the build-time conformance generator and the coverage tool itself.
coverage:
    #!/usr/bin/env bash
    set -euo pipefail
    report=$(mktemp)
    trap 'rm -f "$report"' EXIT
    cargo llvm-cov --locked --workspace --ignore-filename-regex '(\.ckeletin/conform/|crates/cli/examples/statement_coverage\.rs$)' --fail-under-lines 85 --json --output-path "$report"
    cargo run --locked --quiet -p cli --example statement_coverage -- "$report"

# Build release binary
build:
    cargo build --release

# Check direct dependencies for newer published versions (parity with
# ckeletin-go's `task check:deps:outdated`). Informational — not in `just check`.
outdated: ckeletin-outdated

# Initialize scaffold for a new project (run once after clone).
# `name` is validated by init.sh (lowercase alphanumeric + hyphens). Quoting
# prevents shell word-splitting on any character that passes that validation;
# init.sh rejects names that contain spaces or special characters first.
# Pass `force=true` to bypass the already-initialized guard (use with care).
init name force="false":
    .ckeletin/scripts/init.sh "{{name}}" "{{force}}"

# Smoke-test the scaffold init flow: copy → `just init` → build + test a fresh
# project in a temp dir. Slow (full from-scratch build) so it is #[ignore]d and
# not part of `just check`. Upstream-only — it asserts the `ping` worked example
# survives init, which is not true once a derived project replaces it. CI runs
# this on the ckeletin-rust repo itself (see .github/workflows/ci.yml).
init-smoke:
    cargo test -p ckeletin --test init_smoke -- --ignored
