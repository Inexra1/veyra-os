#!/bin/sh
set -eu

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

check_manifest() {
    manifest=$1

    if [ ! -f "$manifest" ]; then
        printf 'Missing package manifest: %s\n' "$manifest" >&2
        return 1
    fi

    awk -v file="$manifest" '
        /^[[:space:]]*#/ || /^[[:space:]]*$/ { next }
        /^[a-z0-9][a-z0-9+.-]*$/ {
            if (seen[$0]++) {
                printf "%s: duplicate package: %s\n", file, $0 > "/dev/stderr"
                failed = 1
            }
            count++
            next
        }
        {
            printf "%s:%d: invalid package entry: %s\n", file, NR, $0 > "/dev/stderr"
            failed = 1
        }
        END {
            if (count == 0) {
                printf "%s: no package entries found\n", file > "/dev/stderr"
                failed = 1
            }
            exit failed
        }
    ' "$manifest"
}

check_manifest "$repo_root/config/packages/desktop-base.txt"
check_manifest "$repo_root/config/packages/desktop-recommended.txt"

printf 'Package manifest syntax checks passed.\n'
