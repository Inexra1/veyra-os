#!/bin/sh
# Boot the ISO's real live kernel/initramfs in QEMU and verify the graphical
# systemd target plus greetd startup. This deliberately bypasses the bootloader;
# BIOS/UEFI bootloader validation remains a separate VM test.
set -eu

if [ "$#" -ne 1 ] || [ ! -s "$1" ]; then
    echo "Usage: $0 IMAGE.iso" >&2
    exit 2
fi

iso=$(realpath "$1")
for tool in xorriso qemu-system-x86_64 qemu-img timeout; do
    command -v "$tool" >/dev/null 2>&1 || {
        echo "Required tool not found: $tool" >&2
        exit 2
    }
done

work=$(mktemp -d)
qemu_pid=
cleanup() {
    if [ -n "$qemu_pid" ]; then
        kill "$qemu_pid" 2>/dev/null || true
        wait "$qemu_pid" 2>/dev/null || true
    fi
    rm -rf "$work"
}
trap cleanup EXIT HUP INT TERM

mkdir "$work/live"
xorriso -abort_on FAILURE -osirrox on -indev "$iso" \
    -extract /live "$work/live" >/dev/null 2>&1

set -- "$work"/live/vmlinuz*
kernel=$1
[ -s "$kernel" ] || { echo "Live kernel not found in ISO" >&2; exit 1; }
set -- "$work"/live/initrd.img*
initrd=$1
[ -s "$initrd" ] || { echo "Live initramfs not found in ISO" >&2; exit 1; }

# A disposable 32 GiB virtual disk is attached to exercise disk discovery.
# QEMU applies a combined read/write throughput ceiling of 50,000,000 B/s.
disk_image="$work/veyra-test-disk.qcow2"
qemu-img create -q -f qcow2 "$disk_image" 32G

serial_log="$work/serial.log"
qemu-system-x86_64 \
    -machine q35,accel=tcg \
    -cpu max \
    -m 4096 \
    -smp 4,sockets=1,cores=2,threads=2 \
    -drive "file=$disk_image,if=virtio,format=qcow2,cache=none,bps=50000000" \
    -kernel "$kernel" \
    -initrd "$initrd" \
    -append "boot=live components console=ttyS0,115200n8 systemd.show_status=1 loglevel=4" \
    -cdrom "$iso" \
    -display none \
    -serial "file:$serial_log" \
    -monitor none \
    -no-reboot \
    -no-shutdown \
    -netdev user,id=net0 \
    -device virtio-net-pci,netdev=net0 \
    >"$work/qemu.stderr" 2>&1 &
qemu_pid=$!

# TCG is intentionally used so this also works on runners without KVM.
# Give the live userspace up to ten minutes to reach its graphical target.
deadline=$(( $(date +%s) + 600 ))
while [ "$(date +%s)" -lt "$deadline" ]; do
    if grep -Eqi 'Reached target.*(graphical|Graphical Interface)' "$serial_log" 2>/dev/null &&
       grep -Eqi 'Started.*(greetd|Greeter daemon)' "$serial_log" 2>/dev/null; then
        echo "QEMU live-kernel smoke test passed."
        echo "Observed systemd graphical target and greetd startup."
        grep -Ei 'Reached target.*(graphical|Graphical Interface)|Started.*(greetd|Greeter daemon)' "$serial_log" | tail -10
        exit 0
    fi
    if ! kill -0 "$qemu_pid" 2>/dev/null; then
        echo "QEMU exited before the live graphical target was reached." >&2
        cat "$work/qemu.stderr" >&2
        [ ! -f "$serial_log" ] || tail -100 "$serial_log" >&2
        exit 1
    fi
    sleep 5
done

echo "Timed out waiting for graphical.target and greetd startup." >&2
cat "$work/qemu.stderr" >&2
[ ! -f "$serial_log" ] || tail -160 "$serial_log" >&2
exit 1
