#!/bin/sh
# ikeys.sh <window-id>: the key battery for iTerm2, which other programs may
# also be using. Before every key, make sure our window is iTerm2's current
# window; stop if it cannot be.
KP=${RT_TMP:?}/sw/kp; W=$1
ipid=$(pgrep -x iTerm2 | head -1)
for k in ret shift+ret ctrl+ret opt+ret tab shift+tab bs opt+bs ctrl+a ctrl+shift+a opt+b opt+f ctrl+opt+b esc up shift+up ctrl+left opt+left cmd+left cmd+right f1 f3 shift+f3 f12 ctrl+i ctrl+m ctrl+shift+ret space shift+space ctrl+space; do
  cur=$(timeout 3 osascript -e "tell application id \"com.googlecode.iterm2\"
if (id of current window) is not $W then select (window id $W)
return id of current window
end tell")
  [ "$cur" = "$W" ] || { echo "abort: current window $cur" >&2; exit 1; }
  $KP post $ipid $k sleep:60 text:# sleep:60
done
