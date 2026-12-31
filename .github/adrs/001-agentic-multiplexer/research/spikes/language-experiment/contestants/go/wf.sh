#!/bin/sh
# Run the referee's workflows against bin/ph. Usage: ./wf.sh [core|features|all] [runner flags...]
HERE=$(cd "$(dirname "$0")" && pwd)
LE=$HERE/../..
export PH_RUNNER_TMP=$(cd "$HERE/../../../../../../../.." && pwd)/tmp/runner
mkdir -p "$PH_RUNNER_TMP"
set=${1:-all}; shift
W=""
case $set in
  core) W="--workflows $LE/workflows/core";;
  features) W="--workflows $LE/workflows/features";;
  *) W="--workflows $LE/workflows/core --workflows $LE/workflows/features";;
esac
exec "$LE/runner/bin/runner" run --daemon-cmd "$HERE/bin/${PH_BIN:-ph} daemon {sock} {state} {log} {restore}" $W "$@"
