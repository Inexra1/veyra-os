#!/bin/sh
set -eu

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
temporary_directory=$(mktemp -d)
trap 'rm -rf "$temporary_directory"' EXIT HUP INT TERM

mkdir "$temporary_directory/bin"
cat > "$temporary_directory/bin/labwc" <<'SH'
#!/bin/sh
printf '%s\n' "$XDG_SESSION_TYPE" "$XDG_SESSION_DESKTOP" "$XDG_CURRENT_DESKTOP" "$@" > "$VEYRA_TEST_OUTPUT"
SH
chmod +x "$temporary_directory/bin/labwc"

output="$temporary_directory/output"
PATH="$temporary_directory/bin:$PATH" VEYRA_TEST_OUTPUT="$output" \
    sh "$repo_root/scripts/veyra-session" --test-argument

grep -qx 'wayland' "$output"
grep -qx 'veyra' "$output"
grep -qx 'Veyra' "$output"
grep -qx -- '--test-argument' "$output"
grep -Fq "grep -qw 'veyra.qemu_test=1' /proc/cmdline" "$repo_root/scripts/veyra-session"
grep -Fxq '    export GSK_RENDERER=cairo' "$repo_root/scripts/veyra-session"

echo "Veyra session environment, argument, and QEMU-only renderer checks passed."
