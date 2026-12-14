#!/bin/sh
# Boot the ISO's live kernel/initramfs in QEMU and require a real Veyra Wayland
# session, layer-shell apps, a connected virtual display, and nonblank screen.
# This tests graphical userspace, but deliberately bypasses the ISO bootloader;
# BIOS/UEFI bootloader validation remains a separate acceptance test.
set -eu

if [ "$#" -lt 1 ] || [ "$#" -gt 2 ] || [ ! -s "$1" ]; then
    echo "Usage: $0 IMAGE.iso [ARTIFACT-DIRECTORY]" >&2
    exit 2
fi

iso=$(realpath "$1")
script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
artifact_dir=${2:-"$PWD/target/qemu-session-test"}
for tool in xorriso qemu-system-x86_64 python3 ps awk getconf tesseract; do
    command -v "$tool" >/dev/null 2>&1 || {
        echo "Required tool not found: $tool" >&2
        exit 2
    }
done
mkdir -p "$artifact_dir"
artifact_dir=$(realpath "$artifact_dir")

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
    chmod -R u+rwX "$work" 2>/dev/null || true
    rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

mkdir "$work/live"
xorriso_extract_log="$artifact_dir/VEYRA-QEMU-iso-extraction.log"
echo "Extracting live kernel/initramfs from $iso with xorriso."
if ! xorriso -abort_on FAILURE -osirrox on -indev "$iso" \
    -extract /live "$work/live" >"$xorriso_extract_log" 2>&1; then
    cat "$xorriso_extract_log" >&2
    exit 1
fi

set -- "$work"/live/vmlinuz*
kernel=$1
[ -s "$kernel" ] || { echo "Live kernel not found in ISO" >&2; exit 1; }
set -- "$work"/live/initrd.img*
initrd=$1
[ -s "$initrd" ] || { echo "Live initramfs not found in ISO" >&2; exit 1; }

host_cpu_count=$(nproc 2>/dev/null || getconf _NPROCESSORS_ONLN 2>/dev/null || echo 2)
host_cpu_count=${host_cpu_count:-2}
case "$host_cpu_count" in
    *[!0-9]*|'') host_cpu_count=2 ;;
esac
guest_cpu_count=$host_cpu_count
if [ "$host_cpu_count" -gt 2 ]; then
    guest_cpu_count=$((host_cpu_count - 1))
fi
if [ "$guest_cpu_count" -lt 1 ]; then
    guest_cpu_count=1
fi

host_mem_available_kib=$(awk '/^MemAvailable:/ { print $2; exit }' /proc/meminfo 2>/dev/null || true)
host_mem_total_kib=$(awk '/^MemTotal:/ { print $2; exit }' /proc/meminfo 2>/dev/null || true)
host_mem_available_kib=${host_mem_available_kib:-0}
host_mem_total_kib=${host_mem_total_kib:-0}
case "$host_mem_available_kib" in
    *[!0-9]*|'') host_mem_available_kib=0 ;;
esac
case "$host_mem_total_kib" in
    *[!0-9]*|'') host_mem_total_kib=0 ;;
esac
if [ "$host_mem_available_kib" -le 0 ]; then
    host_mem_available_kib=$host_mem_total_kib
fi
# Leave headroom for the host OS, QEMU overhead and the test harness.
guest_mem_mib=$((host_mem_available_kib * 3 / 4 / 1024))
host_min_reserve_mib=2048
max_guest_mem_mib=$(((host_mem_total_kib / 1024) - host_min_reserve_mib))
if [ "$max_guest_mem_mib" -lt 2048 ]; then
    max_guest_mem_mib=2048
fi
if [ "$guest_mem_mib" -gt "$max_guest_mem_mib" ]; then
    guest_mem_mib=$max_guest_mem_mib
fi
if [ "$guest_mem_mib" -lt 2048 ]; then
    guest_mem_mib=2048
fi

echo "QEMU profile: accel=tcg machine=q35 cpu=max guest_ram_mib=${guest_mem_mib} guest_cpus=${guest_cpu_count} host_cpus=${host_cpu_count} host_mem_available_kib=${host_mem_available_kib} host_mem_total_kib=${host_mem_total_kib} display=virtio-vga"
echo "QEMU note: resources sized from available host capacity with host headroom; no artificial CPU, RAM, disk, or I/O limits are applied; TCG does not emulate a fixed CPU frequency."
serial_log="$work/serial.log"
host_metrics="$work/qemu-host-metrics.log"
monitor_socket="$work/qemu-monitor.sock"
qmp_socket="$work/qemu-qmp.sock"
screenshot="$artifact_dir/VEYRA-QEMU-GUI.ppm"
qemu_start_epoch=$(date +%s)
qemu-system-x86_64 \
    -machine q35,accel=tcg \
    -cpu max \
    -m "$guest_mem_mib" \
    -smp "$guest_cpu_count" \
    -drive "file=$iso,if=none,id=liveiso,media=cdrom,readonly=on" \
    -device virtio-scsi-pci,id=scsi \
    -device scsi-cd,drive=liveiso,bus=scsi.0 \
    -vga virtio \
    -kernel "$kernel" \
    -initrd "$initrd" \
    -append "boot=live components console=ttyS0,115200n8 systemd.show_status=1 loglevel=4 veyra.qemu_test=1" \
    -display vnc=127.0.0.1:1 \
    -serial "file:$serial_log" \
    -device virtio-tablet-pci \
    -monitor "unix:$monitor_socket,server=on,wait=off" \
    -qmp "unix:$qmp_socket,server=on,wait=off" \
    -no-reboot \
    -no-shutdown \
    -netdev user,id=net0 \
    -device virtio-net-pci,netdev=net0 \
    >"$work/qemu.stderr" 2>&1 &
qemu_pid=$!
echo "Started QEMU process pid=$qemu_pid; waiting for guest graphical-session readiness."
qemu_is_running() {
    state=$(ps -p "$qemu_pid" -o stat= 2>/dev/null | awk 'NR == 1 { print $1 }')
    [ -n "$state" ] || return 1
    case "$state" in
        Z*|X*) return 1 ;;
        *) return 0 ;;
    esac
}

# Track the host-side QEMU process separately from guest measurements.
(
    max_rss=0
    max_cpu=0
    clock_ticks=$(getconf CLK_TCK)
    previous_ticks=$(awk '{ print $14 + $15 }' "/proc/$qemu_pid/stat" 2>/dev/null || echo 0)
    previous_time=$(date +%s)
    while qemu_is_running; do
        rss=$(ps -p "$qemu_pid" -o rss= 2>/dev/null || echo 0)
        awk -v n="$rss" -v m="$max_rss" 'BEGIN { exit !(n > m) }' && max_rss=$rss
        sleep 5
        if qemu_is_running; then
            current_ticks=$(awk '{ print $14 + $15 }' "/proc/$qemu_pid/stat" 2>/dev/null || echo "$previous_ticks")
            current_time=$(date +%s)
            elapsed=$((current_time - previous_time))
            if [ "$elapsed" -gt 0 ]; then
                cpu=$(awk -v old="$previous_ticks" -v new="$current_ticks" -v elapsed="$elapsed" -v hz="$clock_ticks" \
                    'BEGIN { printf "%.1f", 100 * (new - old) / (hz * elapsed) }')
                awk -v n="$cpu" -v m="$max_cpu" 'BEGIN { exit !(n > m) }' && max_cpu=$cpu
            fi
            previous_ticks=$current_ticks
            previous_time=$current_time
        fi
        {
            echo "VEYRA_QEMU_HOST_METRICS"
            echo "QEMU_peak_host_RSS_kB=$max_rss"
            echo "QEMU_peak_host_CPU_percent_of_one_logical_CPU=$max_cpu"
            echo "NOTE=Host QEMU process only; sampled 5-second host CPU/RSS, separate from guest measurements."
        } > "$host_metrics.tmp"
        mv "$host_metrics.tmp" "$host_metrics"
    done
    {
        echo "VEYRA_QEMU_HOST_METRICS"
        echo "QEMU_peak_host_RSS_kB=$max_rss"
        echo "QEMU_peak_host_CPU_percent_of_one_logical_CPU=$max_cpu"
        echo "NOTE=Host QEMU process only; sampled 5-second host CPU/RSS, separate from guest measurements."
    } > "$host_metrics.tmp"
    mv "$host_metrics.tmp" "$host_metrics"
) &
monitor_pid=$!

save_diagnostics() {
    [ ! -f "$serial_log" ] || cp "$serial_log" "$artifact_dir/VEYRA-QEMU-serial.log"
    [ ! -f "$host_metrics" ] || cp "$host_metrics" "$artifact_dir/VEYRA-QEMU-host-metrics.txt"
    [ ! -f "$work/qemu.stderr" ] || cp "$work/qemu.stderr" "$artifact_dir/VEYRA-QEMU-stderr.log"
    if [ -S "$monitor_socket" ]; then
        python3 - "$monitor_socket" "$screenshot" >"$artifact_dir/VEYRA-QEMU-screendump.log" 2>&1 <<'PY' || true
import os
import socket
import sys
import time

monitor_path, screenshot_path = sys.argv[1:]
with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as monitor:
    monitor.settimeout(10)
    monitor.connect(monitor_path)
    response = bytearray()
    while b"(qemu)" not in response:
        chunk = monitor.recv(4096)
        if not chunk:
            raise SystemExit("QEMU monitor closed before its prompt")
        response.extend(chunk)
    monitor.sendall(f"screendump {screenshot_path}\n".encode())
    response.clear()
    deadline = time.monotonic() + 10
    while b"(qemu)" not in response and time.monotonic() < deadline:
        try:
            chunk = monitor.recv(4096)
        except socket.timeout:
            break
        if not chunk:
            break
        response.extend(chunk)

if not os.path.isfile(screenshot_path):
    raise SystemExit("QEMU did not create a screenshot")
print(response.decode(errors="replace").strip())
print(f"Saved failure framebuffer to {screenshot_path}")
PY
    fi
    if [ -r /proc/meminfo ] && [ -r /proc/stat ]; then
        host_cpu_before=$(awk '/^cpu / { idle=$5+$6; total=0; for (i=2; i<=NF; i++) total+=$i; print total, idle }' /proc/stat)
        sleep 1
        host_cpu_after=$(awk '/^cpu / { idle=$5+$6; total=0; for (i=2; i<=NF; i++) total+=$i; print total, idle }' /proc/stat)
        set -- $host_cpu_before
        host_total_before=$1
        host_idle_before=$2
        set -- $host_cpu_after
        host_total_after=$1
        host_idle_after=$2
        {
            echo "Host_metrics_sampled_at_UTC=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
            awk '/MemTotal:/ { total=$2 } /MemAvailable:/ { available=$2 } END {
                printf "Host_RAM_total_kB=%d\nHost_RAM_available_kB=%d\nHost_RAM_used_kB=%d\n", total, available, total-available
            }' /proc/meminfo
            awk -v total_before="$host_total_before" -v idle_before="$host_idle_before" \
                -v total_after="$host_total_after" -v idle_after="$host_idle_after" \
                'BEGIN { delta=total_after-total_before; busy=(delta>0 ? (delta-(idle_after-idle_before))*100/delta : 0); printf "Host_CPU_busy_percent_over_1s=%.1f\n", busy }'
            echo "NOTE=Host-wide system measurements, separate from guest RAM/CPU and QEMU process RSS/CPU."
        } > "$artifact_dir/VEYRA-QEMU-host-system-metrics.txt"
    fi
}

# Wait for the guest-side report, which checks the live user, greetd config,
# compositor process, Wayland socket, panel, dock, notifications and DRM output.
deadline=$(( $(date +%s) + 1200 ))
graphical_ready_epoch=
monitor_interaction_started=0
while [ "$(date +%s)" -lt "$deadline" ]; do
    if [ -z "$graphical_ready_epoch" ] \
        && grep -q 'VEYRA_GRAPHICAL_DESKTOP_READY=PASS' "$serial_log" 2>/dev/null; then
        graphical_ready_epoch=$(date +%s)
    fi
    if [ "$monitor_interaction_started" -eq 0 ] \
        && grep -q 'VEYRA_MONITOR_UI_READY=PASS' "$serial_log" 2>/dev/null; then
        monitor_interaction_started=1
        if ! python3 "$script_dir/test-veyra-monitor-qemu.py" \
            "$monitor_socket" "$qmp_socket" "$serial_log" "$artifact_dir"; then
            echo "Interactive Veyra Monitor QEMU acceptance failed." >&2
            save_diagnostics
            exit 1
        fi
    fi
    if grep -q 'VEYRA_GRAPHICAL_SESSION_REPORT_END' "$serial_log" 2>/dev/null; then
        break
    fi
    if grep -q 'VEYRA_GRAPHICAL_SESSION_RESULT=FAIL' "$serial_log" 2>/dev/null; then
        echo "Guest reported that the graphical session is not ready." >&2
        [ ! -f "$serial_log" ] || tail -160 "$serial_log" >&2
        save_diagnostics
        exit 1
    fi
    if ! qemu_is_running; then
        echo "QEMU exited before the graphical-session report was collected." >&2
        cat "$work/qemu.stderr" >&2
        [ ! -f "$serial_log" ] || tail -160 "$serial_log" >&2
        save_diagnostics
        exit 1
    fi
    sleep 5
done

if ! grep -q 'VEYRA_GRAPHICAL_SESSION_REPORT_END' "$serial_log" 2>/dev/null; then
    echo "Timed out waiting for a verified Wayland session and resource report." >&2
    cat "$work/qemu.stderr" >&2
    [ ! -f "$serial_log" ] || tail -200 "$serial_log" >&2
    save_diagnostics
    exit 1
fi

if ! grep -q 'VEYRA_GRAPHICAL_SESSION_RESULT=PASS' "$serial_log" 2>/dev/null; then
    echo "Guest completed its report without passing the two-minute idle stability checks." >&2
    [ ! -f "$serial_log" ] || tail -160 "$serial_log" >&2
    save_diagnostics
    exit 1
fi
if [ -z "$graphical_ready_epoch" ]; then
    echo "Guest completed its report without a graphical-ready timestamp." >&2
    save_diagnostics
    exit 1
fi
graphical_startup_seconds=$((graphical_ready_epoch - qemu_start_epoch))
printf 'QEMU_graphical_session_startup_seconds=%s\n' \
    "$graphical_startup_seconds" \
    | tee "$artifact_dir/VEYRA-QEMU-startup-time.txt"

# Capture and inspect the guest's actual VNC framebuffer. A text login prompt
# cannot pass the separate in-guest compositor/client readiness checks above.
if ! python3 - "$monitor_socket" "$screenshot" <<'PY'
import socket
import sys
import time

monitor_path, screenshot_path = sys.argv[1:]
with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as monitor:
    monitor.settimeout(10)
    monitor.connect(monitor_path)
    greeting = bytearray()
    while b"(qemu)" not in greeting:
        chunk = monitor.recv(4096)
        if not chunk:
            raise SystemExit("QEMU monitor closed before its prompt")
        greeting.extend(chunk)
    monitor.sendall(f"screendump {screenshot_path}\n".encode())
    response = bytearray()
    deadline = time.monotonic() + 10
    while b"(qemu)" not in response and time.monotonic() < deadline:
        try:
            chunk = monitor.recv(4096)
        except socket.timeout:
            break
        if not chunk:
            break
        response.extend(chunk)

with open(screenshot_path, "rb") as image:
    data = image.read()

# Parse the P6 header without consuming any binary pixel bytes as whitespace.
index = 0
def token():
    global index
    while index < len(data):
        if data[index:index + 1] == b"#":
            newline = data.find(b"\n", index)
            if newline < 0:
                raise SystemExit("Invalid PPM comment")
            index = newline + 1
        elif data[index:index + 1] in b" \t\r\n":
            index += 1
        else:
            break
    start = index
    while index < len(data) and data[index:index + 1] not in b" \t\r\n":
        index += 1
    if start == index:
        raise SystemExit("Incomplete PPM header")
    return data[start:index]

if token() != b"P6":
    raise SystemExit("QEMU screenshot is not a binary PPM image")
width = int(token())
height = int(token())
maximum = int(token())
if index >= len(data) or data[index:index + 1] not in b" \t\r\n":
    raise SystemExit("Invalid PPM pixel delimiter")
if data[index:index + 2] == b"\r\n":
    index += 2
else:
    index += 1
pixels = data[index:]
expected_bytes = width * height * 3
if width < 320 or height < 200 or maximum != 255 or len(pixels) != expected_bytes:
    raise SystemExit("QEMU screenshot has invalid dimensions or pixel data")

sampled_colors = {
    pixels[offset:offset + 3]
    for offset in range(0, len(pixels), 3 * 97)
}
nonblack = sum(
    1 for offset in range(0, len(pixels), 3)
    if pixels[offset:offset + 3] != b"\0\0\0"
)
mean_luma = sum(
    0.2126 * pixels[offset] + 0.7152 * pixels[offset + 1] + 0.0722 * pixels[offset + 2]
    for offset in range(0, len(pixels), 3)
) / (width * height)
nonblack_percent = nonblack * 100.0 / (width * height)
print(
    f"Framebuffer evidence: {width}x{height}, {len(sampled_colors)} sampled colors, "
    f"nonblack_pixels={nonblack} ({nonblack_percent:.2f}%), mean_luma={mean_luma:.2f}"
)

# A compact luminance raster helps distinguish a truly blank display from a
# parser/threshold problem when the binary screenshot itself is not accessible.
levels = " .:-=+*#%@"
raster_width = 64
raster_height = 24
for row in range(raster_height):
    y = min(height - 1, int((row + 0.5) * height / raster_height))
    chars = []
    for column in range(raster_width):
        x = min(width - 1, int((column + 0.5) * width / raster_width))
        offset = (y * width + x) * 3
        luma = 0.2126 * pixels[offset] + 0.7152 * pixels[offset + 1] + 0.0722 * pixels[offset + 2]
        chars.append(levels[min(len(levels) - 1, int(luma * (len(levels) - 1) / 255))])
    print("FRAMEBUFFER_ASCII=" + "".join(chars))

if len(sampled_colors) < 8 or nonblack < (width * height) // 100:
    raise SystemExit(
        "QEMU framebuffer is blank or has insufficient rendered content: "
        f"sampled_colors={len(sampled_colors)} nonblack_percent={nonblack_percent:.2f} "
        f"mean_luma={mean_luma:.2f}"
    )

print(f"Captured Veyra QEMU framebuffer: {width}x{height}, {len(sampled_colors)} sampled colors")
PY
then
    save_diagnostics
    exit 1
fi

save_diagnostics
cat "$artifact_dir/VEYRA-QEMU-host-metrics.txt"
echo "QEMU graphical-session smoke test passed with a connected display, Wayland socket, greetd, labwc, panel, dock, notifications, and rendered framebuffer."
grep -E 'VEYRA_GRAPHICAL_SESSION_RESULT=|VEYRA_GRAPHICAL_CHECK_|Guest_RAM_|Guest_CPU_|Guest_process_|QEMU_CPU_frequency_note|QEMU_physical_RAM_timings_note|Top_processes|^ *[0-9]+ ' "$artifact_dir/VEYRA-QEMU-serial.log" | tail -60
