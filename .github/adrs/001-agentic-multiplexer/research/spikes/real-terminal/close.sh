#!/bin/sh
# close.sh ghostty|iterm <name>: close a window opened by launch.sh
T=${RT_TMP:?}; w=$T/run/$2
case $1 in
ghostty) pkill -f "config-file=$w.ghostty.conf" ;;
iterm) timeout 6 osascript -e "tell application id \"com.googlecode.iterm2\" to close (window id $(cat $w.wid))" 2>/dev/null ;;
esac
