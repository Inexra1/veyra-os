#!/usr/bin/env bash
# Run one command, retaining its output and surfacing its tail as check annotations
# when GitHub Actions logs are otherwise unavailable to reviewers.
set -euo pipefail

if [ "$#" -lt 2 ]; then
    echo "Usage: $0 LABEL COMMAND [ARG ...]" >&2
    exit 2
fi

label=$1
shift
log_dir=${RUNNER_TEMP:-/tmp}
log_file="$log_dir/veyra-${label}.log"

set +e
"$@" 2>&1 | tee "$log_file"
status=${PIPESTATUS[0]}
set -e

if [ "$status" -ne 0 ]; then
    printf '::group::Failure output for %s (exit %s)\n' "$label" "$status"
    while IFS= read -r line; do
        line=${line//%/%25}
        line=${line//$'\r'/%0D}
        line=${line//$'\n'/%0A}
        printf '::error title=%s::%s\n' "$label" "$line"
    done < <(tail -n 50 "$log_file")
    printf '::endgroup::\n'
fi

exit "$status"
