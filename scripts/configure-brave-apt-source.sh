#!/bin/sh
# Configure Brave's official stable repository with a source-scoped keyring.
# The keyring file is staged by prepare-third-party-apps.sh and is used only for Brave's source.
set -eu

if [ "$#" -ne 1 ] || [ ! -s "$1" ]; then
    echo "Usage: sh scripts/configure-brave-apt-source.sh BRAVE-ARCHIVE-KEYRING.gpg" >&2
    exit 2
fi

APT_ROOT=${VEYRA_APT_ROOT:-/}
case "$APT_ROOT" in
    /*) ;;
    *) echo "VEYRA_APT_ROOT must be an absolute path." >&2; exit 2 ;;
esac

if [ "$APT_ROOT" = / ] && [ "$(id -u)" -ne 0 ]; then
    echo "Configure the Brave APT source as root." >&2
    exit 77
fi
if [ "$APT_ROOT" = / ]; then
    APT_ROOT=
fi

for required_tool in grep install mkdir readlink rm; do
    command -v "$required_tool" >/dev/null 2>&1 || {
        echo "$required_tool is required." >&2
        exit 127
    }
done

KEYRING_RELATIVE=/usr/share/keyrings/brave-browser-archive-keyring.gpg
KEYRING_PATH="$APT_ROOT$KEYRING_RELATIVE"
SOURCE_DIR="$APT_ROOT/etc/apt/sources.list.d"
SOURCE_FILE="$SOURCE_DIR/brave-browser-release.sources"
LEGACY_SOURCE_FILE="$SOURCE_DIR/brave-browser-release.list"
GLOBAL_TRUST_LINK="$APT_ROOT/etc/apt/trusted.gpg.d/brave-browser-release.gpg"
BRAVE_APT_HOST=brave-browser-apt-release.s3.brave.com

mkdir -p "$(dirname -- "$KEYRING_PATH")" "$SOURCE_DIR"
install -m 0644 "$1" "$KEYRING_PATH"

# Do not silently add a duplicate source or keep a broad, unscoped Brave key.
for source in \
    "$APT_ROOT/etc/apt/sources.list" \
    "$SOURCE_DIR"/*.list \
    "$SOURCE_DIR"/*.sources; do
    [ -f "$source" ] || continue
    case "$source" in
        "$SOURCE_FILE"|"$LEGACY_SOURCE_FILE") continue ;;
    esac
    if grep -Fq "$BRAVE_APT_HOST" "$source"; then
        echo "A Brave repository is already configured in $source; consolidate it to brave-browser-release.sources or brave-browser-release.list before continuing." >&2
        exit 1
    fi
done

if [ -e "$SOURCE_FILE" ] && [ -e "$LEGACY_SOURCE_FILE" ]; then
    echo "Both $SOURCE_FILE and $LEGACY_SOURCE_FILE exist; keep only one Brave source definition." >&2
    exit 1
fi

if [ -e "$SOURCE_FILE" ]; then
    grep -Eiq '^[[:space:]]*URIs:[[:space:]]*https://brave-browser-apt-release\.s3\.brave\.com/?[[:space:]]*$' "$SOURCE_FILE" \
        && grep -Eiq '^[[:space:]]*Signed-By:[[:space:]]*/usr/share/keyrings/brave-browser-archive-keyring\.gpg([[:space:]]|$)' "$SOURCE_FILE" || {
        echo "$SOURCE_FILE exists but is not the expected source-scoped Brave configuration." >&2
        exit 1
    }
elif [ -e "$LEGACY_SOURCE_FILE" ]; then
    grep -Fq "$BRAVE_APT_HOST" "$LEGACY_SOURCE_FILE" \
        && grep -Eiq 'signed-by[[:space:]]*=[[:space:]]*/usr/share/keyrings/brave-browser-archive-keyring\.gpg' "$LEGACY_SOURCE_FILE" || {
        echo "$LEGACY_SOURCE_FILE exists but does not scope Brave's signing key to its repository." >&2
        exit 1
    }
else
    source_temporary="$SOURCE_FILE.tmp.$$"
    trap 'rm -f "$source_temporary"' EXIT HUP INT TERM
    cat > "$source_temporary" <<'EOF'
Types: deb
URIs: https://brave-browser-apt-release.s3.brave.com/
Suites: stable
Components: main
Architectures: amd64
Signed-By: /usr/share/keyrings/brave-browser-archive-keyring.gpg
EOF
    chmod 0644 "$source_temporary"
    mv "$source_temporary" "$SOURCE_FILE"
    trap - EXIT HUP INT TERM
fi

if [ -L "$GLOBAL_TRUST_LINK" ] \
    && [ "$(readlink "$GLOBAL_TRUST_LINK")" = "$KEYRING_RELATIVE" ]; then
    rm -f "$GLOBAL_TRUST_LINK"
fi

printf 'Brave stable APT source is configured with Signed-By: %s\n' "$KEYRING_RELATIVE"
