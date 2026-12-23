#!/usr/bin/env bash
# Read from the consumer's working directory, even with an external recipe.
# The scaffold's single-line declaration also works on older Macs. When TOML
# strings could contain a decoy table, only a TOML parser can decide.
set -eu
if grep -Fq -e '"""' -e "'''" -e '\' Cargo.toml; then
    exec python3 -IB - <<'PYTHON'
try:
    import tomllib
except ImportError:
    try:
        import tomli as tomllib
    except ImportError:
        raise SystemExit("Install Python 3.11+ or tomli to read multiline or escaped TOML.")
try:
    with open("Cargo.toml", "rb") as manifest:
        value = tomllib.load(manifest)["workspace"]["package"]["repository"]
    if not isinstance(value, str) or not value or any(c.isspace() for c in value):
        raise ValueError()
except (OSError, KeyError, TypeError, ValueError):
    raise SystemExit("Cannot read workspace.package.repository in Cargo.toml.")
print(value)
PYTHON
fi
awk '
    /^[[:space:]]*\[/ {
        package_table = ($0 ~ /^[[:space:]]*\[[[:space:]]*workspace[.]package[[:space:]]*\][[:space:]]*(#.*)?$/)
    }
    package_table && /^[[:space:]]*repository[[:space:]]*=/ {
        sub(/^[[:space:]]*repository[[:space:]]*=[[:space:]]*/, "")
        if (!match($0, /^"[^"\\[:space:]]+"|^\047[^\047[:space:]]+\047/)) exit 1
        value = substr($0, 2, RLENGTH-2)
        if (substr($0, RLENGTH+1) !~ /^[[:space:]]*(#.*)?$/) exit 1
        count++
    }
    END { if (count != 1) exit 1; print value }
' Cargo.toml
