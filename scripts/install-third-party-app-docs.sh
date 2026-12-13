#!/bin/sh
# Install the separately pinned upstream documents omitted from vendor .debs.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
MODE=install
if [ "${1:-}" = "--check-only" ]; then
    MODE=check
    shift
fi
MANIFEST=${1:-"$ROOT/packaging/third-party-apps.json"}
PACKAGE_DIR=${2:-${VEYRA_THIRD_PARTY_DIR:-"$ROOT/target/third-party-apps"}}
CHECKER=${3:-"$ROOT/scripts/check-third-party-app-manifest.py"}
DESTDIR=${VEYRA_SUPPLEMENTAL_DOCS_DESTDIR:-${VEYRA_SUPPLEMENTAL_DOCS_TEST_DESTDIR:-}}

for required_tool in python3 sha256sum wc install; do
    command -v "$required_tool" >/dev/null 2>&1 || {
        echo "$required_tool is required to install supplemental app documents." >&2
        exit 127
    }
done
python3 "$CHECKER" "$MANIFEST"

while IFS="$(printf '\t')" read -r document_id asset expected_sha expected_size destination; do
    [ -n "$document_id" ] || continue
    source="$PACKAGE_DIR/$asset"
    [ -s "$source" ] || {
        echo "Missing staged supplemental document $source. First run scripts/prepare-third-party-apps.sh." >&2
        exit 1
    }
    [ "$(wc -c < "$source" | tr -d ' ')" = "$expected_size" ] || {
        echo "$document_id: staged document size does not match the reviewed source pin." >&2
        exit 1
    }
    printf '%s  %s\n' "$expected_sha" "$source" | sha256sum --check
    if [ -n "$DESTDIR" ]; then
        target_destination="${DESTDIR%/}$destination"
    else
        target_destination=$destination
    fi
    if [ "$MODE" = install ]; then
        install -D -m 0644 "$source" "$target_destination"
        [ "$(wc -c < "$target_destination" | tr -d ' ')" = "$expected_size" ] || {
            echo "$document_id: installed document size verification failed." >&2
            exit 1
        }
        printf '%s  %s\n' "$expected_sha" "$target_destination" | sha256sum --check
        printf 'INSTALLED_SUPPLEMENTAL_DOC=%s PATH=%s\n' "$document_id" "$target_destination"
    else
        printf 'VERIFIED_SUPPLEMENTAL_DOC=%s SOURCE=%s\n' "$document_id" "$source"
    fi
done <<EOF
$(python3 - "$MANIFEST" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as stream:
    manifest = json.load(stream)
for document in manifest["supplemental_docs"]:
    print("\t".join(str(document[key]) for key in (
        "id", "asset", "sha256", "size_bytes", "destination",
    )))
PY
)
EOF
