# Sourced by the three upstream-only recipes. A failure to read the subject
# is not evidence that the workspace belongs to a consumer.
expected=$1
recipe=$2
action=$3

# Read the scaffold's single-line workspace.package.repository declaration.
# Mentions in comments, dependency URLs and other tables carry no authority.
if [[ ! -f Cargo.toml ]] || ! repository=$(awk '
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
' Cargo.toml); then
    echo "Conformance failed. Cannot read workspace.package.repository in Cargo.toml and cannot determine the subject. Reference check verified nothing." >&2
    exit 1
fi

if [[ "${repository%.git}" != "https://github.com/$expected" ]]; then
    if [[ "${CKELETIN_REQUIRE_REFERENCE:-0}" == 1 ]]; then
        echo "Expected $expected, found $repository. Reference check verified nothing." >&2
        exit 1
    fi
    echo "Conformance subject: derived project ($repository). Reference check verified nothing."
    echo "$recipe is an upstream-only ckeletin-rust maintainer tool. This is a consumer repo — nothing to $action."
    exit 0
fi
unset CKELETIN_REQUIRE_REFERENCE
