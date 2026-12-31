#!/bin/sh
# Run the referee's battery against bin/ph. Usage: ./battery.sh [battery flags...]
HERE=$(cd "$(dirname "$0")" && pwd)
export PH_RUNNER_TMP=$(cd "$HERE/../../../../../../../.." && pwd)/tmp/runner
mkdir -p "$PH_RUNNER_TMP"
exec "$HERE/../../battery/run.sh" --daemon-cmd "$HERE/bin/${PH_BIN:-ph} daemon {sock} {state} {log} {restore}" "$@"
