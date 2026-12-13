#!/bin/sh
# Install the optional, pinned education/productivity/browser application set.
# The base live image remains small; this action is explicit and uses APT to
# resolve each vendor package's dependencies from Debian 13 Trixie.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
MANIFEST="$ROOT/packaging/third-party-apps.json"
PACKAGE_DIR=${VEYRA_THIRD_PARTY_DIR:-"$ROOT/target/third-party-apps"}

if [ "$(id -u)" -ne 0 ]; then
    echo "Run this installer as root, for example: sudo sh scripts/install-third-party-apps.sh" >&2
    exit 77
fi

[ -r /etc/os-release ] || {
    echo "This installer supports Debian 13 Trixie only." >&2
    exit 1
}
. /etc/os-release
[ "${ID:-}" = debian ] && [ "${VERSION_CODENAME:-}" = trixie ] || {
    echo "This installer supports Debian 13 Trixie only (detected ${PRETTY_NAME:-unknown})." >&2
    exit 1
}

for required_tool in apt-get dpkg dpkg-deb python3 sha256sum wc tr; do
    command -v "$required_tool" >/dev/null 2>&1 || {
        echo "$required_tool is required." >&2
        exit 127
    }
done
[ "$(dpkg --print-architecture)" = amd64 ] || {
    echo "The pinned optional vendor packages currently support Debian amd64 only." >&2
    exit 1
}
python3 "$ROOT/scripts/check-third-party-app-manifest.py" "$MANIFEST"

for app in wordcraft gridcraft deckcraft bluej brave; do
    package="$PACKAGE_DIR/$app.deb"
    [ -s "$package" ] || {
        echo "Missing $package. First run: sh scripts/prepare-third-party-apps.sh" >&2
        exit 1
    }
done

while IFS="$(printf '\t')" read -r app expected_sha expected_size package_name version_prefix; do
    [ -n "$app" ] || continue
    package="$PACKAGE_DIR/$app.deb"
    [ "$(wc -c < "$package" | tr -d ' ')" = "$expected_size" ] || {
        echo "$app: package size does not match the pinned release metadata." >&2
        exit 1
    }
    printf '%s  %s\n' "$expected_sha" "$package" | sha256sum --check
    [ "$(dpkg-deb --field "$package" Package)" = "$package_name" ] || {
        echo "$app: package control name does not match the reviewed manifest." >&2
        exit 1
    }
    actual_version=$(dpkg-deb --field "$package" Version)
    actual_architecture=$(dpkg-deb --field "$package" Architecture)
    [ "$actual_architecture" = amd64 ] || {
        echo "$app: expected amd64 package, got $actual_architecture." >&2
        exit 1
    }
    case "$actual_version" in
        "$version_prefix"|"$version_prefix"-*) ;;
        *) echo "$app: unexpected package version $actual_version." >&2; exit 1 ;;
    esac
done <<EOF
$(python3 - "$MANIFEST" <<'PY'
import json
import sys
with open(sys.argv[1], encoding="utf-8") as stream:
    manifest = json.load(stream)
for app in manifest["apps"]:
    print("\t".join(str(app[key]) for key in (
        "id", "sha256", "size_bytes", "package", "version_prefix",
    )))
PY
)
EOF

if [ "${VEYRA_CONFIRM_INSTALL:-}" != yes ]; then
    printf '%s\n' \
        "This installs WordCraft, GridCraft, DeckCraft, BlueJ, Brave and Debian's default-jdk." \
        "The applications are optional and will use their normal upstream package maintainers." \
        "Continue? [y/N] "
    IFS= read -r answer || answer=
    case "$answer" in
        y|Y|yes|YES) ;;
        *) echo "Installation cancelled."; exit 0 ;;
    esac
fi

set -- "$PACKAGE_DIR"/wordcraft.deb "$PACKAGE_DIR"/gridcraft.deb \
    "$PACKAGE_DIR"/deckcraft.deb "$PACKAGE_DIR"/bluej.deb "$PACKAGE_DIR"/brave.deb
apt-get update
DEBIAN_FRONTEND=noninteractive apt-get install --yes default-jdk "$@"

printf '\nOptional application install complete. Installed package versions:\n'
dpkg-query --show --showformat='${Package}\t${Version}\n' \
    default-jdk wordcraft gridcraft deckcraft bluej brave-browser
printf '\nLicense and third-party attribution documents are installed under /usr/share/doc.\n'
