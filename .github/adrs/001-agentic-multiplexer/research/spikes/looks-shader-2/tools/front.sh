#!/bin/sh
# Log every change of the frontmost app until killed: front.sh <file>. Reads only; no AppleScript.
last=; while :; do f=$(lsappinfo info -only name,pid "$(lsappinfo front)" | tr '\n' ' '); [ "$f" = "$last" ] || { echo "$(date +%T) $f" >> "$1"; last=$f; }; sleep 0.1; done
