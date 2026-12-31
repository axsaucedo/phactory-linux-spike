#!/bin/sh
# What each split runs: the next pane that has no split yet. Notes its tty, so
# signals can be written to this split and no other.
# args: <ph> <socket> <folder>
n=1; while ! mkdir "$3/split$n" 2>/dev/null; do n=$((n+1)); done
tty >"$3/split$n/tty"
p=$(sed -n "${n}p" "$3/panes")
PH_SOCK=$2 exec "$1" attach "$p"
