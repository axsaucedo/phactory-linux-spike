#!/bin/sh
# Run workflows against the -race daemon; race reports land in tmp/race/.
HERE=$(cd "$(dirname "$0")" && pwd)
R=$(cd "$HERE/../../../../../../../.." && pwd)/tmp/race
rm -rf "$R"; mkdir -p "$R"
GORACE="log_path=$R/race" PH_BIN=ph-race "$HERE/wf.sh" "$@"; rc=$?
if ls "$R"/race* >/dev/null 2>&1; then echo "RACES FOUND:"; grep -h -A12 "WARNING: DATA RACE" "$R"/race* | head -80; exit 1; fi
echo "no races reported"; exit $rc
