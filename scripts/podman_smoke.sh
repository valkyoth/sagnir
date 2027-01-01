#!/usr/bin/env sh
set -eu
umask 077

image="${SAGNIR_PODMAN_IMAGE:-localhost/sagnir-cli:dev}"
if [ "$(podman info --format '{{.Host.Security.Rootless}}')" != true ]; then
    echo "Sagnir smoke requires rootless Podman" >&2
    exit 1
fi
python3 -I scripts/check_tooling.py --images
podman build -f Containerfile -t "$image" .

project="$(mktemp -d "${TMPDIR:-/tmp}/sagnir-podman.XXXXXXXX")"
trap 'rm -rf "$project"' EXIT
run_cli() {
    podman run --rm --pull=never --userns=keep-id --read-only --network=none \
        --cap-drop=ALL --security-opt=no-new-privileges \
        -v "$project:/work:Z" -w /work "$image" "$@"
}

run_cli version
run_cli init --dry-run
test ! -e "$project/.saga"
run_cli init
store="$project/.saga"
before="$(sha256sum "$store/FORMAT" "$store/realm.toml" "$store/config.toml")"
run_cli init
after="$(sha256sum "$store/FORMAT" "$store/realm.toml" "$store/config.toml")"
test "$before" = "$after"
