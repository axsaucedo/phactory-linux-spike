#!/bin/sh
# iburst.sh <window-id> <spec>...: like burst.sh for iTerm2, which other
# programs also use: select our window, bring iTerm2 forward, check that our
# window is current, post the keys, give focus back.
KP=${RT_TMP:?}/sw/kp; W=$1; shift
ipid=$(pgrep -x iTerm2 | head -1)
front=$($KP front | cut -d' ' -f1)
timeout 3 osascript -e "tell application id \"com.googlecode.iterm2\" to select (window id $W)" >/dev/null
$KP activate $ipid
cur=$(timeout 3 osascript -e 'tell application id "com.googlecode.iterm2" to id of current window')
if [ "$cur" = "$W" ]; then $KP post $ipid "$@"; else echo "iburst: current window $cur, not $W; skipped" >&2; fi
sleep 0.15
[ "$front" != "$ipid" ] && $KP activate $front
exit 0
