#!/usr/bin/env sh
set -eu

exec python3 -I scripts/generate_sbom.py
