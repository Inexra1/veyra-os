#!/bin/sh
# Validate the static inputs for the Veyra live-build prototype.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
LIST="$ROOT/config/package-lists/veyra.list.chroot"
HOOK="$ROOT/config/hooks/normal/0900-veyra-greetd.hook.chroot"

[ -s "$LIST" ] || { echo "Missing Veyra live package list." >&2; exit 1; }
[ -s "$HOOK" ] || { echo "Missing Veyra live greetd hook." >&2; exit 1; }
INIT_PREFERENCE="$ROOT/config/archives/veyra-init.pref.chroot"
[ -s "$INIT_PREFERENCE" ] || { echo "Missing systemd-only APT preference." >&2; exit 1; }
LOCAL_DEB_HOOK="$ROOT/config/hooks/normal/0800-install-local-debs.hook.chroot"
[ -s "$LOCAL_DEB_HOOK" ] || { echo "Missing local Debian package installation hook." >&2; exit 1; }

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

for required in labwc greetd foot pcmanfm mako-notifier libglib2.0-0t64 live-boot live-config live-config-systemd systemd-sysv firmware-linux firmware-iwlwifi firmware-realtek firmware-intel-graphics intel-microcode; do
    grep -qx "$required" "$LIST" || {
        echo "Required live package missing: $required" >&2
        exit 1
    }
done

if grep -qx 'linux-image-amd64' "$LIST"; then
    echo "Kernel metapackage must be selected by live-build, not duplicated in the general package list." >&2
    exit 1
fi

grep -q 'greetd-config.toml.autologin.example' "$ROOT/packaging/build-deb.sh" || {
    echo "Debian package must include the live autologin template." >&2
    exit 1
}

# Keep the live boot username, greetd substitution and documented template aligned.
BUILD_SCRIPT="$ROOT/scripts/build-live-image.sh"
for required_option in --ignore-system-defaults --mode\ debian --distribution\ trixie --mirror-bootstrap --mirror-chroot --mirror-binary --mirror-chroot-security --mirror-binary-security --debian-installer\ none --security\ true --apt-recommends\ false --apt-indices\ false --firmware-chroot\ false --keyring-packages --linux-packages\ linux-image --linux-flavours\ amd64 --initramfs\ live-boot --initsystem\ systemd; do
    grep -Fq -- "$required_option" "$BUILD_SCRIPT" || {
        echo "Live build script is missing required Debian isolation option: $required_option" >&2
        exit 1
    }
done


grep -q -- '--bootappend-live .*username=user' "$BUILD_SCRIPT" || {
    echo "Live boot configuration must use the Debian live username 'user'." >&2
    exit 1
}
grep -q 's/user = "veyra"/user = "user"/' "$HOOK" || {
    echo "Live greetd hook must substitute the template account with 'user'." >&2
    exit 1
}
grep -q 'initial_session' "$ROOT/config/greetd/config.toml.autologin.example"
grep -q 'user = "veyra"' "$ROOT/config/greetd/config.toml.autologin.example"
sh -n "$ROOT/scripts/build-live-image.sh"
sh -n "$HOOK"
sh -n "$LOCAL_DEB_HOOK"
first=$(printf '%s\n' "$HOOK" "$LOCAL_DEB_HOOK" | LC_ALL=C sort | head -n 1)
[ "$first" = "$LOCAL_DEB_HOOK" ] || { echo "Install the template before configuring greetd." >&2; exit 1; }
grep -Fq -- '--archive-areas "main contrib non-free-firmware"' "$BUILD_SCRIPT"
grep -Fq 'config/includes.chroot/tmp/local-debs/' "$BUILD_SCRIPT" || {
    echo "Local Veyra package must be staged under includes.chroot, not packages.chroot." >&2
    exit 1
}
grep -Fq 'apt-get install --yes' "$LOCAL_DEB_HOOK" || {
    echo "Local package hook must install the staged Debian package." >&2
    exit 1
}
grep -q "Package: live-config-sysvinit sysvinit-core sysvinit initscripts sysv-rc" "$INIT_PREFERENCE"
grep -q "Pin-Priority: -1" "$INIT_PREFERENCE"
grep -q 'systemctl enable greetd.service' "$HOOK"
grep -q 'user = "veyra"' "$ROOT/config/greetd/config.toml.autologin.example" || {
    echo "Autologin template must retain the installer username placeholder." >&2
    exit 1
}
echo "Veyra live-build inputs are structurally valid."
