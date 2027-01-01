#!/usr/bin/env sh
set -eu

if [ "${1:-check}" != "check" ]; then
    echo "usage: scripts/validate-security-policy.sh check" >&2
    exit 2
fi

command -v rg >/dev/null 2>&1 || {
    echo "ripgrep (rg) is required for security policy validation" >&2
    exit 2
}

# Only exit 1 means no matches. Do not pipe away read errors or print secrets.
reject() {
    reason=$1
    allowed=$2
    shift 2
    matches=$(rg --no-config --hidden --no-heading --color never "$@") || {
        status=$?
        if [ "$status" -eq 1 ]; then return 0; fi
        echo "security policy scan failed: $reason" >&2
        exit "$status"
    }
    if [ -n "$allowed" ]; then
        printf '%s\n' "$matches" | grep -Ev "$allowed" >/dev/null || {
            status=$?
            if [ "$status" -eq 1 ]; then return 0; fi
            exit "$status"
        }
    fi
    echo "$reason" >&2
    exit 1
}

sources='crates tools tests fuzz/fuzz_targets'
reject "unsafe Rust block or declaration found" "" -U --glob '*.rs' \
    '\bunsafe\s*(fn|impl|trait|extern|\{)' $sources
reject "secret or key material structs must not derive Copy" "" -U --glob '*.rs' \
    '#\[derive\([^\]]*\bCopy\b[^\]]*\)\]\s*(?:#\[[^\]]+\]\s*)*(?:pub(?:\([^)]+\))?\s+)?struct\s+\w*(Secret|Key|Passphrase|Token|Vault|Credential|Master|Material|Derived|Wrapped|Session|Epoch)' $sources

reject "documentation contains non-Sagnir project wording" "" \
    'Sagaheim|Urdstack|Mimirroot|Nornvault|Wyrdgraph|Runeward' \
    README.md SECURITY.md CHANGELOG.md ROADMAP.md docs .github release-notes

trusted="$sources scripts .github .cargo README.md SECURITY.md CHANGELOG.md ROADMAP.md Cargo.toml deny.toml fuzz/Cargo.toml fuzz/deny.toml rust-toolchain.toml Containerfile containers"
reject "scanner:allow is only permitted in docs, release notes, or reviewed fixtures" "" \
    --glob '!scripts/validate-security-policy.sh' 'scanner:allow' $trusted

hardcoded_patterns='(password|passphrase|api_key|secret_key|private_key|signing_key|master_key|realm_key|encryption_key|auth_token|access_token|refresh_token|id_token|jwt_token|hmac_key|aes_key|rsa_key|dsa_key|ecdsa_key|wrap_key|kek|token|secret|bearer|private|credential)\s*[=:]\s*"[^"]+'
credential_patterns="$hardcoded_patterns|-----BEGIN [A-Z ]+PRIVATE KEY-----|eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}|Authorization:\s*Bearer\s+[A-Za-z0-9._~+/=-]+"
reject "possible hardcoded credential detected" 'scanner:allow' --multiline -i \
    --glob '*.rs' --glob '*.sh' --glob '*.py' --glob '*.toml' --glob '*.md' \
    --glob '*.yml' --glob '*.yaml' --glob 'Containerfile*' \
    -- "$credential_patterns" $trusted docs release-notes

reject "GitHub Actions must be pinned to immutable 40-character SHAs" \
    '@[0-9a-f]{40}([[:space:]]*(#.*)?)?$' --glob '*.yml' --glob '*.yaml' \
    '^\s*(-\s*)?uses:\s+' .github/workflows

for config in deny.toml fuzz/deny.toml; do
    cache=$(awk '/^\[/ { advisories = ($0 == "[advisories]") }
        advisories && /^db-path[[:space:]]*=/ { print }' "$config")
    if [ "$cache" != 'db-path = ".cargo-deny-advisory-dbs"' ]; then
        echo "$config must use the repository-local advisory database" >&2
        exit 1
    fi
done

for lock in Cargo.lock fuzz/Cargo.lock; do
    test -s "$lock"
    reject "zeroize is not admitted for Sagnir; use sanitization" "" '^name = "zeroize"$' "$lock"
done

for required in subtle sanitization; do
    grep -Fxq "name = \"$required\"" Cargo.lock || {
        echo "$required is required for the crypto boundary" >&2
        exit 1
    }
done
