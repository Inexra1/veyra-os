#!/bin/sh
# Write a small, verifiable metadata record for a built Veyra ISO.
# Usage: sh scripts/write-image-manifest.sh IMAGE.iso OUTPUT.txt
set -eu

if [ "$#" -ne 2 ]; then
    echo "Usage: $0 IMAGE.iso OUTPUT.txt" >&2
    exit 2
fi

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
ISO=$1
OUTPUT=$2

case "$ISO" in
    /*) ;;
    *) ISO="$PWD/$ISO" ;;
esac
case "$OUTPUT" in
    /*) ;;
    *) OUTPUT="$PWD/$OUTPUT" ;;
esac

[ -f "$ISO" ] && [ -r "$ISO" ] || {
    echo "ISO does not exist or is not readable: $ISO" >&2
    exit 1
}
command -v sha256sum >/dev/null 2>&1 || {
    echo "sha256sum is required." >&2
    exit 127
}
command -v stat >/dev/null 2>&1 || {
    echo "stat is required." >&2
    exit 127
}

VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$ROOT/Cargo.toml" | head -n 1)
[ -n "$VERSION" ] || {
    echo "Could not determine Veyra version from Cargo.toml." >&2
    exit 1
}
ARCH=${VEYRA_ARCH:-amd64}
COMMIT=${VEYRA_BUILD_COMMIT:-$(git -C "$ROOT" rev-parse HEAD)}
BUILT_AT=$(date -u '+%Y-%m-%dT%H:%M:%SZ')
BYTES=$(stat -c '%s' "$ISO")
CHECKSUM=$(sha256sum "$ISO" | awk '{print $1}')
mkdir -p "$(dirname -- "$OUTPUT")"

{
    printf 'Veyra OS version: %s\n' "$VERSION"
    printf 'Architecture: %s\n' "$ARCH"
    printf 'Image file: %s\n' "$(basename -- "$ISO")"
    printf 'Image size (bytes): %s\n' "$BYTES"
    printf 'SHA-256: %s\n' "$CHECKSUM"
    printf 'Source commit: %s\n' "$COMMIT"
    printf 'Build completed (UTC): %s\n' "$BUILT_AT"
} > "$OUTPUT"

printf 'Wrote image metadata: %s\n' "$OUTPUT"
