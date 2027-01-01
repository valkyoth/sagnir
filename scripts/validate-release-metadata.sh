#!/usr/bin/env sh
set -eu

if [ -e PENTEST.md ] || [ -L PENTEST.md ]; then
    echo "root PENTEST.md is scratch input and must not be committed" >&2
    exit 1
fi

test -s CHANGELOG.md
test -s SECURITY.md
test -s LICENSE
grep -q 'Sagnir' README.md

# Keep a floor independent of the files themselves and of checkout depth.
for version in 0.1.0 0.2.0 0.3.0 0.4.0 0.5.0 0.6.0 0.7.0 0.8.0 0.9.0 0.10.0 0.10.1; do
    scripts/validate-release-notes.sh "$version"
    scripts/validate-pentest-report.sh "v$version"
done

python3 -I scripts/check_tooling.py --metadata
