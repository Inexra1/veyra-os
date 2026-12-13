#!/bin/sh
# Download only the five pinned x86_64 Debian assets in the reviewed manifest.
# Every archive is checked against a committed SHA-256 from GitHub's official
# release-asset metadata before it can be used for installation or CI tests.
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

echo "Verified third-party Debian packages are staged in $OUTPUT_DIR. No packages have been installed."
