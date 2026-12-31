#!/bin/sh
# The robustness battery, language-neutral. Usage:
#   battery/run.sh --daemon-cmd '<cmd with {sock} {state} {log} {restore}>' [--only soak,churn,faults,protofuzz,termfuzz,inputfuzz,restart]
#                  [--soak-seconds 600] [--scale 1] [--json out.json]
# The parts are implemented in ../runner/cmd/runner/battery.go; contestants
# read this script and the README only, not that file.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
"$HERE/../runner/build.sh"
exec "$HERE/../runner/bin/runner" battery "$@"
