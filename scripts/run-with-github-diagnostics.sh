#!/usr/bin/env bash
# Run one command, retaining its output and surfacing a concise failure tail as
# a single GitHub annotation when raw Actions logs are unavailable to reviewers.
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
    diagnostic=$(tail -n 30 "$log_file")
    diagnostic=${diagnostic//%/%25}
    diagnostic=${diagnostic//$'\r'/%0D}
    diagnostic=${diagnostic//$'\n'/%0A}
    printf '::error title=%s::%s\n' "$label" "$diagnostic"
    printf '::endgroup::\n'
fi

exit "$status"
