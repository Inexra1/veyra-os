#!/bin/sh
# Inspect ISO boot entries and the embedded live payload; this is not a boot test.
set -eu

if [ "$#" -ne 1 ] || [ ! -s "$1" ]; then
    echo "Usage: $0 IMAGE.iso" >&2
    exit 2
fi

for tool in xorriso unsquashfs python3; do
    command -v "$tool" >/dev/null 2>&1 || {
        echo "Required tool not found: $tool" >&2
        exit 2
    }
done

iso=$(realpath "$1")
work=$(mktemp -d)
cleanup() {
    # xorriso preserves read-only directory modes from ISO9660. Restore owner
    # access only in the private extraction tree before removing its contents.
    chmod -R u+rwX "$work" 2>/dev/null || true
    rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

xorriso -abort_on FAILURE -indev "$iso" -report_el_torito plain > "$work/catalog"
cat "$work/catalog"
grep -Eq 'El Torito boot img : .*BIOS +y' "$work/catalog" || {
    echo "ISO has no recognized BIOS El Torito boot entry." >&2
    exit 1
}
grep -Eq 'El Torito boot img : .*UEFI +y' "$work/catalog" || {
    echo "ISO has no recognized UEFI El Torito boot entry." >&2
    exit 1
}

mkdir "$work/live"
xorriso -abort_on FAILURE -osirrox on -indev "$iso" \
    -extract /live "$work/live" >/dev/null
for pattern in vmlinuz initrd.img; do
    set -- "$work/live/$pattern"*
    [ -s "$1" ] || {
        echo "Missing live $pattern in ISO." >&2
        exit 1
    }
done

squashfs="$work/live/filesystem.squashfs"
[ -s "$squashfs" ] || {
    echo "Missing /live/filesystem.squashfs in ISO." >&2
    exit 1
}
unsquashfs -s "$squashfs"
unsquashfs -d "$work/root" "$squashfs" \
    etc/greetd/config.toml \
    var/lib/dpkg/status \
    usr/bin/veyra-session \
    usr/bin/veyra-panel \
    usr/bin/veyra-dock \
    usr/bin/veyra-launcher \
    usr/bin/veyra-settings \
    usr/bin/veyra-monitor \
    usr/bin/veyra-installer \
    usr/bin/veyra-info \
    usr/bin/veyra-doctor \
    usr/share/doc/deckcraft/ATTRIBUTION.md >/dev/null

for app in session panel dock launcher settings monitor installer info doctor; do
    [ -x "$work/root/usr/bin/veyra-$app" ] || {
        echo "Missing executable from embedded root filesystem: veyra-$app" >&2
        exit 1
    }
done
grep -Fxq 'user = "user"' "$work/root/etc/greetd/config.toml" || {
    echo "Embedded greetd config does not target the Debian live user." >&2
    exit 1
}
awk '
    /^Package: / { target = ($2 == "user-setup") }
    target && /^Status: install ok installed$/ { installed = 1 }
    END { exit !installed }
' "$work/root/var/lib/dpkg/status" || {
    echo "The live image must explicitly install user-setup; APT recommendations are disabled." >&2
    exit 1
}
cmp "$work/root/usr/share/doc/deckcraft/ATTRIBUTION.md" \
    "$(dirname -- "$0")/../packaging/third-party-docs/deckcraft-ATTRIBUTION.md" || {
    echo "Embedded DeckCraft attribution does not match the pinned upstream document." >&2
    exit 1
}

python3 "$(dirname -- "$0")/check-third-party-app-manifest.py" \
    "$(dirname -- "$0")/../packaging/third-party-apps.json" >/dev/null

echo "Verified BIOS/UEFI boot entries, kernel, initramfs, SquashFS, Veyra executables, greetd config and pinned DeckCraft attribution."
echo "This structural check does not boot the ISO or validate interactive operation."
