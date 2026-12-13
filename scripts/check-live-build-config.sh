#!/bin/sh
# Validate the static inputs for the Veyra live-build prototype.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
LIST="$ROOT/config/package-lists/veyra.list.chroot"

[ -s "$LIST" ] || { echo "Missing Veyra live package list." >&2; exit 1; }
awk '
    /^[[:space:]]*#/ || /^[[:space:]]*$/ { next }
    {
        if ($0 ~ /[[:space:]]/) {
            print "Invalid package-list entry: " $0 > "/dev/stderr"
            bad = 1
        }
        if (seen[$0]++) {
            print "Duplicate package: " $0 > "/dev/stderr"
            bad = 1
        }
    }
    END { exit bad }
' "$LIST"

for required in labwc greetd foot pcmanfm mako live-boot live-config; do
    grep -qx "$required" "$LIST" || {
        echo "Required live package missing: $required" >&2
        exit 1
    }
done

sh -n "$ROOT/scripts/build-live-image.sh"
echo "Veyra live-build inputs are structurally valid."
