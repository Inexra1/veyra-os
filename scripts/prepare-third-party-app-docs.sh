#!/bin/sh
# Fetch separately pinned upstream legal documents from immutable source archives.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
MANIFEST=${1:-"$ROOT/packaging/third-party-apps.json"}
OUTPUT_DIR=${2:-${VEYRA_THIRD_PARTY_DIR:-"$ROOT/target/third-party-apps"}}
CHECKER=${3:-"$ROOT/scripts/check-third-party-app-manifest.py"}
CURL=${CURL:-curl}

for required_tool in python3 sha256sum wc; do
    command -v "$required_tool" >/dev/null 2>&1 || {
        echo "$required_tool is required to prepare pinned third-party documents." >&2
        exit 127
    }
done
command -v "$CURL" >/dev/null 2>&1 || { echo "curl is required." >&2; exit 127; }
python3 "$CHECKER" "$MANIFEST"
mkdir -p "$OUTPUT_DIR"
OUTPUT_DIR=$(CDPATH= cd -- "$OUTPUT_DIR" && pwd)

while IFS="$(printf '\t')" read -r document_id repository ref source_path asset expected_sha expected_size; do
    [ -n "$document_id" ] || continue
    destination="$OUTPUT_DIR/$asset"
    temporary="$destination.part.$$"
    archive="$destination.archive.part.$$.tar.gz"
    url="https://codeload.github.com/$repository/tar.gz/$ref"

    if [ -s "$destination" ] \
        && [ "$(wc -c < "$destination" | tr -d ' ')" = "$expected_size" ] \
        && printf '%s  %s\n' "$expected_sha" "$destination" | sha256sum --check --status; then
        echo "Using verified cached upstream document: $document_id"
    else
        rm -f "$destination" "$temporary" "$archive"
        echo "Downloading official source archive: $repository@$ref (extracting $source_path)"
        "$CURL" --fail --location --retry 3 --retry-delay 2 \
            --connect-timeout 20 --max-time 300 \
            --output "$archive" "$url"
        python3 "$ROOT/scripts/extract-third-party-app-file.py" \
            "$archive" "$source_path" "$temporary"
        rm -f "$archive"
        [ "$(wc -c < "$temporary" | tr -d ' ')" = "$expected_size" ] || {
            echo "$document_id: downloaded byte size does not match the reviewed source pin." >&2
            rm -f "$temporary"
            exit 1
        }
        printf '%s  %s\n' "$expected_sha" "$temporary" | sha256sum --check
        mv "$temporary" "$destination"
    fi
    printf 'VERIFIED_SUPPLEMENTAL_DOC=%s SIZE_BYTES=%s SHA256=%s\n' \
        "$document_id" "$expected_size" "$expected_sha"
done <<EOF
$(python3 - "$MANIFEST" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as stream:
    manifest = json.load(stream)
for document in manifest["supplemental_docs"]:
    print("\t".join(str(document[key]) for key in (
        "id", "repository", "ref", "path", "asset", "sha256", "size_bytes",
    )))
PY
)
EOF
