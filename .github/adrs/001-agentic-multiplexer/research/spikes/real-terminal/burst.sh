#!/bin/sh
# burst.sh <pid> <spec>...: bring our window's app forward, post keys to it,
# then give focus back to whatever was frontmost. Keep bursts short.
KP=${RT_TMP:?}/sw/kp
pid=$1; shift
front=$($KP front | cut -d' ' -f1)
$KP activate $pid
$KP post $pid "$@"
sleep 0.15
[ "$front" != "$pid" ] && $KP activate $front
exit 0
