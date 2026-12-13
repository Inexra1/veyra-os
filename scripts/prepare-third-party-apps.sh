#!/bin/sh
# Download the five pinned x86_64 Debian assets, separately pinned DeckCraft
# attribution document, and Brave's official APT key. All staged files are
# checked against committed size and SHA-256 pins.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
MANIFEST="$ROOT/packaging/third-party-apps.json"
OUTPUT_DIR=${VEYRA_THIRD_PARTY_DIR:-"$ROOT/target/third-party-apps"}
CURL=${CURL:-curl}

command -v python3 >/dev/null 2>&1 || { echo "python3 is required." >&2; exit 127; }
command -v sha256sum >/dev/null 2>&1 || { echo "sha256sum is required." >&2; exit 127; }
command -v dpkg-deb >/dev/null 2>&1 || { echo "dpkg-deb is required." >&2; exit 127; }
command -v "$CURL" >/dev/null 2>&1 || { echo "curl is required." >&2; exit 127; }
python3 "$ROOT/scripts/check-third-party-app-manifest.py" "$MANIFEST"
mkdir -p "$OUTPUT_DIR"
OUTPUT_DIR=$(CDPATH= cd -- "$OUTPUT_DIR" && pwd)
cp "$MANIFEST" "$OUTPUT_DIR/source-manifest.json"

while IFS="$(printf '\t')" read -r app_id repository tag asset expected_sha expected_size package version_prefix; do
    [ -n "$app_id" ] || continue
    destination="$OUTPUT_DIR/$app_id.deb"
    temporary="$destination.part.$$"
    url="https://github.com/$repository/releases/download/$tag/$asset"

    if [ -s "$destination" ] \
        && [ "$(wc -c < "$destination" | tr -d ' ')" = "$expected_size" ] \
        && printf '%s  %s\n' "$expected_sha" "$destination" | sha256sum --check --status; then
        echo "Using verified cached package: $app_id"
    else
        rm -f "$destination" "$temporary"
        echo "Downloading official release asset: $repository $tag / $asset"
        "$CURL" --fail --location --retry 3 --retry-delay 2 \
            --connect-timeout 20 --max-time 900 \
            --output "$temporary" "$url"
        [ "$(wc -c < "$temporary" | tr -d ' ')" = "$expected_size" ] || {
            echo "$app_id: downloaded byte size does not match the pinned release metadata." >&2
            rm -f "$temporary"
            exit 1
        }
        printf '%s  %s\n' "$expected_sha" "$temporary" | sha256sum --check
        mv "$temporary" "$destination"
    fi

    actual_package=$(dpkg-deb --field "$destination" Package)
    actual_version=$(dpkg-deb --field "$destination" Version)
    actual_architecture=$(dpkg-deb --field "$destination" Architecture)
    [ "$actual_package" = "$package" ] || {
        echo "$app_id: expected Debian package $package, got $actual_package." >&2
        exit 1
    }
    case "$actual_version" in
        "$version_prefix"|"$version_prefix"-*) ;;
        *) echo "$app_id: unexpected Debian package version $actual_version." >&2; exit 1 ;;
    esac
    [ "$actual_architecture" = amd64 ] || {
        echo "$app_id: expected amd64 package, got $actual_architecture." >&2
        exit 1
    }
    printf 'VERIFIED_PACKAGE=%s VERSION=%s ARCH=%s SHA256=%s\n' \
        "$actual_package" "$actual_version" "$actual_architecture" "$expected_sha"
done <<EOF
$(python3 - "$MANIFEST" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as stream:
    manifest = json.load(stream)
for app in manifest["apps"]:
    print("\t".join(str(app[key]) for key in (
        "id", "repository", "tag", "asset", "sha256", "size_bytes",
        "package", "version_prefix",
    )))
PY
)
EOF

while IFS="$(printf '\t')" read -r document_id repository ref source_path asset expected_sha expected_size; do
    [ -n "$document_id" ] || continue
    destination="$OUTPUT_DIR/$asset"
    temporary="$destination.part.$$"
    url="https://api.github.com/repos/$repository/contents/$source_path?ref=$ref"

    if [ -s "$destination" ] \
        && [ "$(wc -c < "$destination" | tr -d ' ')" = "$expected_size" ] \
        && printf '%s  %s\n' "$expected_sha" "$destination" | sha256sum --check --status; then
        echo "Using verified cached upstream document: $document_id"
    else
        rm -f "$destination" "$temporary"
        echo "Downloading pinned upstream document: $repository@$ref / $source_path"
        "$CURL" --fail --location --retry 3 --retry-delay 2 \
            --connect-timeout 20 --max-time 120 \
            --header 'Accept: application/vnd.github.raw' \
            --output "$temporary" "$url"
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

KEYRING_DESTINATION="$OUTPUT_DIR/brave-browser-archive-keyring.gpg"
KEYRING_TEMPORARY="$KEYRING_DESTINATION.part.$$"
while IFS="$(printf '\t')" read -r keyring_url expected_sha expected_size; do
    [ -n "$keyring_url" ] || continue
    if [ -s "$KEYRING_DESTINATION" ] \
        && [ "$(wc -c < "$KEYRING_DESTINATION" | tr -d ' ')" = "$expected_size" ] \
        && printf '%s  %s\n' "$expected_sha" "$KEYRING_DESTINATION" | sha256sum --check --status; then
        echo "Using verified cached Brave APT keyring."
    else
        rm -f "$KEYRING_DESTINATION" "$KEYRING_TEMPORARY"
        echo "Downloading pinned Brave stable APT signing keyring over HTTPS."
        "$CURL" --fail --location --retry 3 --retry-delay 2 \
            --connect-timeout 20 --max-time 120 \
            --output "$KEYRING_TEMPORARY" "$keyring_url"
        [ "$(wc -c < "$KEYRING_TEMPORARY" | tr -d ' ')" = "$expected_size" ] || {
            echo "Brave's APT keyring byte size does not match the reviewed pin." >&2
            rm -f "$KEYRING_TEMPORARY"
            exit 1
        }
        printf '%s  %s\n' "$expected_sha" "$KEYRING_TEMPORARY" | sha256sum --check
        mv "$KEYRING_TEMPORARY" "$KEYRING_DESTINATION"
    fi
    printf 'STAGED_BRAVE_KEYRING=%s SIZE_BYTES=%s SHA256=%s\n' \
        "$KEYRING_DESTINATION" "$expected_size" "$expected_sha"
done <<EOF
$(python3 - "$MANIFEST" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as stream:
    manifest = json.load(stream)
keyring = manifest["brave_apt_keyring"]
print("\t".join(str(keyring[key]) for key in ("url", "sha256", "size_bytes")))
PY
)
EOF
echo "Pinned third-party Debian packages, DeckCraft attribution document and Brave keyring are staged in $OUTPUT_DIR. No packages have been installed."
