#!/bin/bash
# Open a small Ghostty of our own behind everything, run a script in it, and quit it by its pid.
# usage: window.sh NAME SECONDS_BEFORE_QUIT SCRIPT [ARG...]    from the worktree's root; logs go to ./tmp
# window-save-state must be the same as in the Ghostty in use: every Ghostty that starts writes it into the defaults they all share.
# The environment is empty but for the basics, so nothing in it can reach the real ph.
set -u
root=$PWD; name=$1; secs=$2; shift 2
cfg=$root/tmp/ghostty-$name.conf; mkdir -p "$root/tmp/room"
printf '%q ' "$@" > "$cfg.sh"
cat > "$cfg" <<C
command = direct:/bin/bash $cfg.sh
window-width = 40
window-height = 6
window-save-state = always
confirm-close-surface = false
quit-after-last-window-closed = false
auto-update = off
C
now() { python3 -c 'import datetime;print(datetime.datetime.now().strftime("%H:%M:%S.%f")[:-3])'; }
echo "$(now) front before: $(lsappinfo info -only name "$(lsappinfo front)")"
env -i HOME="$HOME" USER="$USER" LOGNAME="$USER" PATH=/usr/bin:/bin:/usr/sbin:/sbin SHELL=/bin/sh TMPDIR="$TMPDIR" \
  open -g -n -a Ghostty "$root/tmp/room" --args --config-default-files=false --config-file="$cfg"
pid=
for _ in $(seq 1 60); do pid=$(pgrep -f "MacOS/ghostty.*$cfg" | head -1); [ -n "$pid" ] && break; sleep 0.1; done
[ -n "$pid" ] || { echo "no window"; exit 1; }
echo "$(now) our ghostty is $pid"
sleep "$secs"
echo "$(now) front during: $(lsappinfo info -only name "$(lsappinfo front)")"
case "$(ps -o command= -p "$pid")" in *"$cfg"*) ;; *) echo "pid $pid is not ours any more"; exit 1;; esac
echo "$(now) kill -TERM $pid"; kill -TERM "$pid"
for _ in $(seq 1 100); do kill -0 "$pid" 2>/dev/null || break; sleep 0.1; done
kill -0 "$pid" 2>/dev/null && echo "$(now) $pid still there after 10 s" || echo "$(now) $pid is gone"
echo "$(now) front after: $(lsappinfo info -only name "$(lsappinfo front)")"
