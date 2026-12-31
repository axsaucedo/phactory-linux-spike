#!/bin/sh
# Run a command with N processes keeping processors busy: busy.sh 12 command...
n=$1; shift; pids=
trap 'kill $pids 2>/dev/null' EXIT INT TERM
while [ "$n" -gt 0 ]; do sh -c 'while :; do :; done' & pids="$pids $!"; n=$((n - 1)); done
"$@"
