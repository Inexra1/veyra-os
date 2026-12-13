#!/bin/sh
# Inspect the ISO itself, not live-build's staging tree. This is not a boot test.
set -eu
[ "$#" -eq 1 ] && [ -s "$1" ] || { echo "Usage: $0 IMAGE.iso" >&2; exit 2; }
work=$(mktemp -d)
cleanup() {
    # xorriso preserves read-only ISO directory modes. Restore owner access
    # only in this private extraction tree before removing its contents.
    chmod -R u+rwX "$work"
    rm -rf "$work"
}
trap cleanup EXIT

xorriso -abort_on FAILURE -indev "$1" -report_el_torito plain > "$work/catalog"
cat "$work/catalog"
grep -Eq 'El Torito boot img : .*BIOS +y' "$work/catalog"
grep -Eq 'El Torito boot img : .*UEFI +y' "$work/catalog"
xorriso -abort_on FAILURE -osirrox on -indev "$1" -extract /live "$work/live"
for file in vmlinuz initrd.img; do
    set -- "$work/live/$file"*
    test -s "$1" || { echo "Missing live $file" >&2; exit 1; }
done

fs="$work/live/filesystem.squashfs"
unsquashfs -s "$fs"
unsquashfs -d "$work/root" "$fs" etc/greetd/config.toml usr/bin/veyra-\*
for app in session panel dock launcher settings monitor installer info doctor; do
    test -x "$work/root/usr/bin/veyra-$app" || { echo "Missing executable: veyra-$app" >&2; exit 1; }
done
grep -Fxq 'user = "user"' "$work/root/etc/greetd/config.toml"
echo 'Verified boot catalog, kernel, initramfs, Veyra executables and greetd configuration.'
