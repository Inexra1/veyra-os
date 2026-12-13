#!/bin/sh
# Boot the ISO's live kernel/initramfs and collect guest + host resource metrics.
# This deliberately bypasses the ISO bootloader; BIOS/UEFI testing is separate.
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
monitor_pid=
cleanup() {
    if [ -n "$monitor_pid" ]; then
        kill "$monitor_pid" 2>/dev/null || true
        wait "$monitor_pid" 2>/dev/null || true
    fi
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

# Disposable 32 GiB disk; combined read/write throughput is capped at 50 MB/s.
disk_image="$work/veyra-test-disk.qcow2"
qemu-img create -q -f qcow2 "$disk_image" 32G

serial_log="$work/serial.log"
host_metrics="$work/qemu-host-metrics.log"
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

# Sample the host-side QEMU process. RSS is host memory occupied by QEMU;
# %CPU is host scheduler usage, not a guest CPU utilization measurement.
(
    max_rss=0
    max_cpu=0
    while kill -0 "$qemu_pid" 2>/dev/null; do
        stats=$(ps -p "$qemu_pid" -o %cpu=,rss= 2>/dev/null || true)
        if [ -n "$stats" ]; then
            set -- $stats
            cpu=$1
            rss=$2
            awk -v n="$rss" -v m="$max_rss" 'BEGIN { exit !(n > m) }' && max_rss=$rss
            awk -v n="$cpu" -v m="$max_cpu" 'BEGIN { exit !(n > m) }' && max_cpu=$cpu
        fi
        {
            echo "VEYRA_QEMU_HOST_METRICS"
            echo "QEMU_peak_host_RSS_kB=$max_rss"
            echo "QEMU_peak_host_CPU_percent=$max_cpu"
            echo "NOTE=Host-side QEMU process metrics; not guest RAM/CPU percentages."
        } > "$host_metrics.tmp"
        mv "$host_metrics.tmp" "$host_metrics"
        sleep 5
    done
    {
        echo "VEYRA_QEMU_HOST_METRICS"
        echo "QEMU_peak_host_RSS_kB=$max_rss"
        echo "QEMU_peak_host_CPU_percent=$max_cpu"
        echo "NOTE=Host-side QEMU process metrics; not guest RAM/CPU percentages."
    } >> "$host_metrics"
) &
monitor_pid=$!

# Wait up to ten minutes for graphical.target, greetd and the in-guest report.
deadline=$(( $(date +%s) + 600 ))
while [ "$(date +%s)" -lt "$deadline" ]; do
    if grep -Eqi 'Reached target.*(graphical|Graphical Interface)' "$serial_log" 2>/dev/null &&
       grep -Eqi 'Started.*(greetd|Greeter daemon)' "$serial_log" 2>/dev/null &&
       grep -q 'VEYRA_GUEST_RESOURCE_REPORT_END' "$serial_log" 2>/dev/null; then
        echo "QEMU live-kernel smoke test passed."
        echo "Observed systemd graphical target, greetd startup and guest resource report."
        grep -Ei 'Reached target.*(graphical|Graphical Interface)|Started.*(greetd|Greeter daemon)|VEYRA_GUEST_RESOURCE_REPORT|Guest_RAM_|Guest_CPU_|Top_processes|^ *[0-9]+ ' "$serial_log" | tail -40
        if [ -s "$host_metrics" ]; then cat "$host_metrics"; fi
        exit 0
    fi
    if ! kill -0 "$qemu_pid" 2>/dev/null; then
        echo "QEMU exited before the resource report was collected." >&2
        cat "$work/qemu.stderr" >&2
        [ ! -f "$serial_log" ] || tail -160 "$serial_log" >&2
        exit 1
    fi
    sleep 5
done

echo "Timed out waiting for graphical.target, greetd and guest resource report." >&2
cat "$work/qemu.stderr" >&2
[ ! -f "$serial_log" ] || tail -200 "$serial_log" >&2
exit 1
