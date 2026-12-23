# Sourced by the three upstream-only recipes. A failure to read the subject
# is not evidence that the workspace belongs to a consumer.
expected=$1
recipe=$2
action=$3

if ! repository=$(bash "$(dirname "${BASH_SOURCE[0]}")/workspace-repository.sh"); then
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
