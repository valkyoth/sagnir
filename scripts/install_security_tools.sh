#!/usr/bin/env sh
set -eu

CARGO_DENY_VERSION=0.22.3
CARGO_DENY_SHA256=39c10a2c29076ff15e0d74433ec96de99e81b24b8d96d1d45dd9cea2b6cfd506
CARGO_AUDIT_VERSION=0.23.0
CARGO_AUDIT_SHA256=956f85aedfb64db887ec38466f982fc2b1ae55de726d4a12f2fddd5b812c6446

tmp_dir="$(mktemp -d "${TMPDIR:-/tmp}/sagnir-security-tools.XXXXXX")"
trap 'rm -rf "$tmp_dir"' EXIT INT TERM

install_verified_crate() {
    crate="$1"
    version="$2"
    expected_sha="$3"
    archive="$tmp_dir/$crate-$version.crate"
    expected_root="$crate-$version"

    curl -fsSL -A sagnir-release-gate \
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
    cargo install --locked --path "$tmp_dir/$crate-$version"
}

install_verified_crate cargo-deny "$CARGO_DENY_VERSION" "$CARGO_DENY_SHA256"
install_verified_crate cargo-audit "$CARGO_AUDIT_VERSION" "$CARGO_AUDIT_SHA256"
