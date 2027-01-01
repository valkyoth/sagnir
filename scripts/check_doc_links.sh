#!/usr/bin/env sh
set -eu

missing=0
for file in README.md SECURITY.md CHANGELOG.md ROADMAP.md docs/*.md release-notes/*.md .github/*.md fuzz/README.md security/pentest/*.md; do
    [ -f "$file" ] || continue
    links=$(rg --no-config -o --no-filename -r '$1' '(?:\]\(|href=")([^)"]+\.md)(?:#[^)" ]*)?[\)"]' "$file") || {
        status=$?
        if [ "$status" -eq 1 ]; then continue; fi
        exit "$status"
    }
    base="$(dirname "$file")"
    while IFS= read -r link; do
        case "$link" in
            http://*|https://*) continue ;;
        esac
        if [ ! -f "$base/$link" ]; then
            echo "missing doc link in $file: $link" >&2
            missing=1
        fi
    done <<EOF
$links
EOF
done

exit "$missing"
