#!/bin/sh
# Functional smoke test for the ISO metadata writer.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

printf 'veyra-test-image\n' > "$TMP/sample.iso"
VEYRA_BUILD_COMMIT=ci-test-commit \
    sh "$ROOT/scripts/write-image-manifest.sh" \
    "$TMP/sample.iso" "$TMP/BUILD-INFO.txt"

grep -qx 'Veyra OS version: 0.1.0' "$TMP/BUILD-INFO.txt"
grep -qx 'Architecture: amd64' "$TMP/BUILD-INFO.txt"
grep -qx 'Image file: sample.iso' "$TMP/BUILD-INFO.txt"
grep -qx 'Image size (bytes): 17' "$TMP/BUILD-INFO.txt"
grep -qx 'Source commit: ci-test-commit' "$TMP/BUILD-INFO.txt"
grep -Eq '^SHA-256: [0-9a-f]{64}$' "$TMP/BUILD-INFO.txt"
grep -Eq '^Build completed \(UTC\): [0-9]{4}-[0-9]{2}-[0-9]{2}T' "$TMP/BUILD-INFO.txt"

if sh "$ROOT/scripts/write-image-manifest.sh" "$TMP/missing.iso" "$TMP/missing.txt" 2>/dev/null; then
    echo "Manifest writer unexpectedly accepted a missing ISO." >&2
    exit 1
fi

echo "ISO metadata writer tests passed."
