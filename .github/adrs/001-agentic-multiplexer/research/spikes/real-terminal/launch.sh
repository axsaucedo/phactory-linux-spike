#!/bin/sh
# launch.sh ghostty|iterm <name> <command...>
# Opens a NEW window in a real terminal running <command> directly (no login
# shell rc), then gives focus back to whatever app was frontmost.
# Writes the wrapper to $RT_TMP/run/<name>.* . Ghostty: a separate instance
# (open -na) whose config file sets the command, so no "allow" prompt and it
# quits when the window closes. iTerm2: a .command file opened in the
# AppleScript "create window ... command" (window id saved to <name>.wid).
# close.sh closes the window again.
set -e
T=${RT_TMP:?set RT_TMP}; KP=$T/sw/kp
kind=$1; name=$2; shift 2
front=$($KP front | cut -d' ' -f1)
w=$T/run/$name
printf '#!/bin/sh\nexport AMUX_SOCK=%s CORE_SOCK=%s\nexec %s\n' "${AMUX_SOCK:-}" "${CORE_SOCK:-}" "$*" > $w.command
chmod +x $w.command
case $kind in
ghostty)
  printf 'command = %s\nquit-after-last-window-closed = true\nwindow-save-state = never\nconfirm-close-surface = false\n%s\n' "$w.command" "${GHOSTTY_EXTRA:-}" > $w.ghostty.conf
  open -na Ghostty --args --config-file=$w.ghostty.conf
  sleep 1.5 ;;
iterm)
  timeout 10 osascript -e "tell application id \"com.googlecode.iterm2\" to id of (create window with default profile command \"$w.command\")" > $w.wid
  sleep 0.5 ;;
esac
$KP activate $front
