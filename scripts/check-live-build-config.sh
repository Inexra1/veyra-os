#!/bin/sh
# Validate the static inputs for the Veyra Debian 13 live-build image.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
LIST="$ROOT/config/package-lists/veyra.list.chroot"
INIT_PREFERENCE="$ROOT/config/archives/veyra-init.pref.chroot"
GREETD_HOOK="$ROOT/config/hooks/normal/0900-veyra-greetd.hook.chroot"
LOCAL_DEB_HOOK="$ROOT/config/hooks/normal/0800-install-local-debs.hook.chroot"
QEMU_TEST_HOOK="$ROOT/config/hooks/normal/0920-veyra-qemu-graphical-test.hook.chroot"
QEMU_TEST_REPORT="$ROOT/scripts/veyra-qemu-graphical-test"
QEMU_TEST_UNIT="$ROOT/config/systemd/veyra-qemu-graphical-test.service"
BUILD_SCRIPT="$ROOT/scripts/build-live-image.sh"
KERNEL_TEST="$ROOT/scripts/test-live-kernel-boot.sh"
IMAGE_VERIFY="$ROOT/scripts/verify-live-image.sh"

[ -s "$LIST" ] || { echo "Missing Veyra live package list." >&2; exit 1; }
[ -s "$INIT_PREFERENCE" ] || { echo "Missing systemd-only APT preference." >&2; exit 1; }
[ -s "$GREETD_HOOK" ] || { echo "Missing Veyra live greetd hook." >&2; exit 1; }
[ -s "$LOCAL_DEB_HOOK" ] || { echo "Missing local Debian package installation hook." >&2; exit 1; }
[ -s "$QEMU_TEST_HOOK" ] || { echo "Missing QEMU graphical-test hook." >&2; exit 1; }
[ -s "$QEMU_TEST_REPORT" ] || { echo "Missing QEMU graphical-session report script." >&2; exit 1; }
[ -s "$QEMU_TEST_UNIT" ] || { echo "Missing QEMU graphical-test systemd unit." >&2; exit 1; }
[ -s "$BUILD_SCRIPT" ] || { echo "Missing live-image build script." >&2; exit 1; }
[ -s "$KERNEL_TEST" ] || { echo "Missing QEMU live-kernel test script." >&2; exit 1; }
[ -s "$IMAGE_VERIFY" ] || { echo "Missing ISO contents verifier." >&2; exit 1; }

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

for required in labwc greetd foot pcmanfm mako-notifier procps libglib2.0-0t64 live-boot live-config live-config-systemd user-setup systemd-sysv firmware-linux firmware-iwlwifi firmware-realtek firmware-intel-graphics intel-microcode; do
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

# Install the Veyra package before the greetd hook reads its template.
first_hook=$(printf '%s\n' "$LOCAL_DEB_HOOK" "$GREETD_HOOK" | LC_ALL=C sort | head -n 1)
[ "$first_hook" = "$LOCAL_DEB_HOOK" ] || {
    echo "Install the Veyra package before configuring greetd." >&2
    exit 1
}
grep -Fq 'apt-get install --yes --no-install-recommends' "$LOCAL_DEB_HOOK" || {
    echo "The local package hook must respect the no-recommends policy." >&2
    exit 1
}
grep -Fq 'config/hooks/normal/*.hook.chroot' "$BUILD_SCRIPT" || {
    echo "The build script must stage all ordered chroot hooks." >&2
    exit 1
}

for required_input in \
    'config/includes.chroot/tmp/local-debs/' \
    'scripts/veyra-qemu-graphical-test' \
    'config/systemd/veyra-qemu-graphical-test.service'; do
    grep -Fq "$required_input" "$BUILD_SCRIPT" || {
        echo "Live build script does not stage required input: $required_input" >&2
        exit 1
    }
done

for required_option in \
    '--ignore-system-defaults' \
    '--mode debian' \
    '--distribution trixie' \
    '--mirror-bootstrap' \
    '--mirror-chroot' \
    '--mirror-binary' \
    '--mirror-chroot-security' \
    '--mirror-binary-security' \
    '--debootstrap-options "--include=ca-certificates"' \
    '--security true' \
    '--apt-recommends false' \
    '--apt-indices false' \
    '--firmware-chroot false' \
    '--keyring-packages "debian-archive-keyring"' \
    '--architecture amd64' \
    '--linux-packages linux-image' \
    '--linux-flavours amd64' \
    '--initramfs live-boot' \
    '--initsystem systemd' \
    '--binary-image iso-hybrid' \
    '--debian-installer none' \
    '--archive-areas "main contrib non-free-firmware"'; do
    grep -Fq -- "$required_option" "$BUILD_SCRIPT" || {
        echo "Live build script is missing required Debian 13 option: $required_option" >&2
        exit 1
    }
done

grep -q -- '--bootappend-live .*username=user' "$BUILD_SCRIPT" || {
    echo "Live boot configuration must use the Debian live username 'user'." >&2
    exit 1
}
grep -q 's/user = "veyra"/user = "user"/' "$GREETD_HOOK" || {
    echo "Live greetd hook must substitute the template account with 'user'." >&2
    exit 1
}
grep -q 'initial_session' "$ROOT/config/greetd/config.toml.autologin.example"
grep -q 'user = "veyra"' "$ROOT/config/greetd/config.toml.autologin.example"
grep -q 'systemctl enable greetd.service' "$GREETD_HOOK"
grep -q "Package: live-config-sysvinit sysvinit-core sysvinit initscripts sysv-rc" "$INIT_PREFERENCE"
grep -q "Pin-Priority: -1" "$INIT_PREFERENCE"

sh -n "$BUILD_SCRIPT"
sh -n "$KERNEL_TEST"
sh -n "$IMAGE_VERIFY"
sh -n "$QEMU_TEST_REPORT"
sh -n "$GREETD_HOOK"
sh -n "$LOCAL_DEB_HOOK"
sh -n "$QEMU_TEST_HOOK"

grep -Fq 'ConditionKernelCommandLine=veyra.qemu_test=1' "$QEMU_TEST_UNIT"
grep -Fq 'ExecStart=/usr/local/sbin/veyra-qemu-graphical-test' "$QEMU_TEST_UNIT"
grep -Fq 'systemctl enable veyra-qemu-graphical-test.service' "$QEMU_TEST_HOOK"
grep -Fq 'veyra.qemu_test=1' "$KERNEL_TEST"
grep -Fq 'VEYRA_GRAPHICAL_SESSION_REPORT_END' "$QEMU_TEST_REPORT"
grep -Fq 'VEYRA_GRAPHICAL_SESSION_REPORT_END' "$KERNEL_TEST"
grep -Fq 'Type=simple' "$QEMU_TEST_UNIT" || {
    echo "QEMU readiness reporting must not block graphical.target activation." >&2
    exit 1
}
grep -Fq 'VEYRA_GRAPHICAL_SESSION_RESULT=PASS' "$QEMU_TEST_REPORT"
grep -Fq 'WAYLAND_DISPLAY' "$QEMU_TEST_REPORT"
grep -Fq 'veyra-panel' "$QEMU_TEST_REPORT"
grep -Fq 'veyra-dock' "$QEMU_TEST_REPORT"
grep -Fq 'BIOS' "$IMAGE_VERIFY"
grep -Fq 'UEFI' "$IMAGE_VERIFY"

echo "Veyra Debian 13 live-build inputs are structurally valid."
