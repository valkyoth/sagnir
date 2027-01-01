#!/usr/bin/env sh
set -eu
umask 077

CARGO_DENY_VERSION=0.22.3
CARGO_DENY_SHA256=39c10a2c29076ff15e0d74433ec96de99e81b24b8d96d1d45dd9cea2b6cfd506
CARGO_DENY_LOCK_SHA256=0882bda91e45f9bbe4648b9aeb30dd57a2721d5b02db67d94326d89361aea15d
CARGO_AUDIT_VERSION=0.23.0
CARGO_AUDIT_SHA256=956f85aedfb64db887ec38466f982fc2b1ae55de726d4a12f2fddd5b812c6446
CARGO_AUDIT_LOCK_SHA256=a42c47cfbf9459bbd8f7c47cff8cbe16221a32ea046b182a74c39712c99b8bc2

install_root="${CARGO_INSTALL_ROOT:-${CARGO_HOME:-$HOME/.cargo}}"
tmp_dir="$(mktemp -d "${TMPDIR:-/tmp}/sagnir-security-tools.XXXXXX")"
trap 'rm -rf "$tmp_dir"' EXIT INT TERM

install_verified_crate() {
    crate="$1"
    version="$2"
    expected_sha="$3"
    expected_lock_sha="$4"
    archive="$tmp_dir/$crate-$version.crate"
    expected_root="$crate-$version"

    curl -q --proto '=https' --proto-redir '=https' -fsSL \
        --max-time 120 --max-filesize 33554432 --retry 2 -A sagnir-release-gate \
        "https://crates.io/api/v1/crates/$crate/$version/download" \
        -o "$archive"

    printf '%s  %s\n' "$expected_sha" "$archive" | sha256sum --check
    tar -tzf "$archive" > "$archive.list"
    while IFS= read -r entry; do
        case "$entry" in
            "" | /* | ../* | */../* | .. | */..)
                echo "unsafe archive path in $archive: $entry" >&2
                exit 1
                ;;
            "$expected_root" | "$expected_root"/*)
                ;;
            *)
                echo "unexpected archive path in $archive: $entry" >&2
                exit 1
                ;;
        esac
    done < "$archive.list"
    tar -xzf "$archive" -C "$tmp_dir"
    # Upstream tool releases can ship vulnerable or yanked transitive pins.
    # Apply only the reviewed Cargo-generated delta, never resolve live in CI.
    lock="$tmp_dir/$expected_root/Cargo.lock"
    if [ ! -f "$lock" ] || [ -L "$lock" ]; then
        echo "missing or linked lockfile for $expected_root" >&2
        exit 1
    fi
    patch --batch --forward --fuzz=0 -i "scripts/tool-locks/$expected_root.patch" "$lock"
    printf '%s  %s\n' "$expected_lock_sha" "$lock" | sha256sum --check
    cargo install --locked --root "$install_root" --path "$tmp_dir/$expected_root"
}

install_verified_crate cargo-deny "$CARGO_DENY_VERSION" "$CARGO_DENY_SHA256" "$CARGO_DENY_LOCK_SHA256"
install_verified_crate cargo-audit "$CARGO_AUDIT_VERSION" "$CARGO_AUDIT_SHA256" "$CARGO_AUDIT_LOCK_SHA256"

audit="$install_root/bin/cargo-audit"
"$audit" audit --deny warnings --file "$tmp_dir/cargo-deny-$CARGO_DENY_VERSION/Cargo.lock"
python3 -I scripts/audit_tool_lock.py "$audit" "$tmp_dir/cargo-audit-$CARGO_AUDIT_VERSION"
