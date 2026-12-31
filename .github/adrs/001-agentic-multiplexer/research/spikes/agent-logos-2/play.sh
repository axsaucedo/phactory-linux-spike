#!/bin/sh
# An agent's state on the logo of its tool, live. Run it yourself in a terminal: it opens ONE Ghostty window in front of you.
#   ./play.sh         in Ghostty, with our shader (the key s switches it off)
#   ./play.sh tmux    the same window with a tmux of its own in it, which shows the characters instead of pictures
#   ./play.sh here    no window: in the terminal you are in, for example iTerm2
# It builds this branch's ph into this worktree's target/, and runs it with a home, a folder and a socket of its own.
# Your ~/.ph, your daemon, your tmux and your configs are not touched. Your Ghostty font and theme are read.
how=${1:-window}
case $how in window|tmux|here) ;; *) echo "usage: $0 [tmux|here]" >&2; exit 1;; esac
[ -n "$PLAY_BACK" ] || { [ -t 0 ] && [ -t 1 ]; } || { echo "run this yourself, in a terminal: it opens a window in front of you" >&2; exit 1; }
here=$(cd "$(dirname "$0")" && pwd -P); W=$(git -C "$here" rev-parse --show-toplevel); D=$W/tmp/play; SOCK=$HOME/.ph-logos2.sock; PH=$W/target/release/ph
[ -e "$SOCK" ] && { echo "$SOCK is there already: is another play.sh open?" >&2; exit 1; }
echo "building..."; make -s -C "$W" build tools >"$W/tmp/play-build.log" 2>&1 || { tail -20 "$W/tmp/play-build.log"; exit 1; }

rm -rf "$D"; mkdir -p "$D/bin" "$D/home/.ph" "$D/room"
for t in claude codex copilot; do cp "$W/target/tools/release/phfake" "$D/bin/$t"; done
# The official logos, where a real build would have them: in the folder logos/ of ph's own folder.
official=$W/tmp/agent-logos/official; ln -s "$official" "$D/home/.ph/logos"
[ -f "$official/claude.pam" ] || echo "no logos in $official (official.sh makes them): official will look like own"

# What everything of ours runs with, and nothing else of your environment.
ours="env -i HOME=$D/home PATH=$D/bin:/usr/bin:/bin:/usr/sbin:/sbin TERM=xterm-256color LANG=en_US.UTF-8 SHELL=/bin/zsh PS1=zsh: PH_DIR=$D/home/.ph PH_SOCK=$SOCK PH_NOTIFY_DRY=$D/banners"
daemon= ghostty= saved=
clean() {
    trap - EXIT INT TERM HUP
    [ -n "$saved" ] && stty "$saved"
    [ -n "$ghostty" ] && kill "$ghostty" 2>/dev/null
    [ "$how" = tmux ] && env -u TMUX tmux -S "$HOME/.ph-logos2-tmux.sock" kill-server 2>/dev/null
    [ -n "$daemon" ] && kill "$daemon" 2>/dev/null && wait "$daemon" 2>/dev/null
    rm -f "$SOCK" "$SOCK.lock" "$HOME/.ph-logos2-tmux.sock"; echo "closed"
}
trap clean EXIT; trap 'exit 1' INT TERM HUP
cd "$D/home" || exit 1
$ours PH_DEFAULT_CMD="/bin/zsh -f" "$PH" daemon "$SOCK" "$D/home/.ph/layout.json" "$D/home/.ph/log.jsonl" 2>"$D/daemon.log" &
daemon=$!
n=0; until [ -S "$SOCK" ]; do sleep 0.1; n=$((n+1)); [ $n -lt 50 ] || { cat "$D/daemon.log"; exit 1; }; done

ask() { $ours "$PH" do "$SOCK" "$1" >/dev/null; }
open_() {   # open_ OP NAME PROGRAM FOLDER [PANE v|h]
    mkdir -p "$D/home/$4"
    if [ "$3" = zsh ]; then argv='"/bin/zsh","-f"'; else argv="\"$D/bin/$3\",\"agent\""; fi
    ask "{\"op\":\"$1\",\"name\":\"$2\",\"argv\":[$argv],\"cwd\":\"$D/home/$4\",\"pane\":\"$5\",\"data\":\"$(printf %s "$6" | base64)\"}"
}
say() { ask "{\"op\":\"send\",\"pane\":\"$1\",\"data\":\"$(printf '%s\r' "$2" | base64)\"}"; }
look() { $ours "$PH" look "$@" >/dev/null; }
# One tab with all three tools, each in another state, one with 8 agents, and the rest with one or two.
open_ newtab a claude api; open_ split b codex api a h; open_ split c copilot api b v; open_ split s zsh api a v
open_ newtab t2 codex docs; open_ split t2b claude docs t2 h
open_ newtab t3 copilot deploy
open_ newtab t4 zsh notes
open_ newtab m1 claude many; open_ split m2 codex many m1 h; open_ split m3 claude many m1 h; open_ split m4 copilot many m2 h
open_ split m5 codex many m1 v; open_ split m6 claude many m2 v; open_ split m7 copilot many m3 v; open_ split m8 claude many m4 v
ask '{"op":"focus","pane":"a"}'; look tools=on states=tint sidebar=on colours=always
say b work; say c ask; say t2 finish; say t2b work; say t3 fail; say m2 work; say m3 ask; say m5 finish; say m8 work

KEYS="
  in the window
    C-a v   how a logo says the state: tint, dot, glow (C-a V goes back)
    C-a w   the overview       C-a g   the sidebar       C-a 1 to 5   the tabs       C-a h j k l   the panes
    Cmd + and Cmd -            another font size: the pictures are sent again
    claude, codex, copilot     typed in a shell, start a fake one: work, ask, finish, fail, y are what it knows"
if [ "$how" = here ]; then
    printf '%s\n    C-a d   leave, and close it all\n\nEnter to start ' "$KEYS"; read -r _
    # The terminal's own name and size are what ph asks for, so only its variables for Ghostty stay out.
    $ours TERM="$TERM" "$PH" attach; exit 0
fi

shader=$W/shader/phactory.glsl; id=$(gzip -c "$shader" | tail -c 8 | head -c 4 | od -An -tx4 | tr -d ' ')
if [ "$how" = tmux ]; then
    printf 'exec env -u TMUX tmux -S "%s" -f /dev/null -u new-session "%s %s attach" \\; set status off \\; set -s escape-time 0 \\; set -as terminal-features ",*:RGB"\n' "$HOME/.ph-logos2-tmux.sock" "$ours" "$PH" >"$D/run.sh"
else echo "exec $ours PH_SHADER=$id TERM=\$TERM $PH attach" >"$D/run.sh"; fi
cfg=$D/ghostty.config
{
    if [ -n "$PLAY_BACK" ]; then printf 'font-family = "MesloLGS NF"\nfont-size = 13\nbackground = #000000\nforeground = #bbbbbb\n'   # for the captures: nothing of yours in them
    fi
    cat <<END
window-save-state = never
quit-after-last-window-closed = true
confirm-close-surface = false
auto-update = off
macos-titlebar-style = hidden
window-padding-x = 0
window-padding-y = 0
window-padding-balance = true
cursor-style-blink = false
shell-integration = none
window-width = ${PLAY_COLS:-140}
window-height = ${PLAY_ROWS:-36}
custom-shader-animation = true
custom-shader = $shader
command = direct:/bin/bash $D/run.sh
$PLAY_CONFIG
END
} >"$cfg"
[ "$how" = tmux ] && sed -i '' '/^custom-shader/d' "$cfg"
open ${PLAY_BACK:+-g} -n -a Ghostty "$D/room" --args --config-default-files=false "--config-file=$cfg"
n=0; until ghostty=$(pgrep -f "MacOS/ghostty.*$cfg" | head -1); [ -n "$ghostty" ]; do sleep 0.1; n=$((n+1)); [ $n -lt 100 ] || { echo "Ghostty did not start" >&2; exit 1; }; done

echo "$KEYS
  here, in this terminal
    a   tint: the logo in the colour of the state
    b   dot: its own colours, and a dot for the state
    c   glow: its own colours, and the light of the tab for the state
    o our own logos      f the official ones      n off: the small marks of today
    s   our shader on or off (off: the look in cells)
    p   a pop-up over the panes      q   close it all (closing the window does the same)
"
[ "$PLAY_BACK" = pipe ] || { saved=$(stty -g); stty -icanon -echo min 0 time 10; }
on=on
while kill -0 "$ghostty" 2>/dev/null; do
    if [ "$PLAY_BACK" = pipe ]; then read -r k || break; else k=$(dd bs=1 count=1 2>/dev/null); fi
    case $k in
        a) look states=tint; echo "tint";; b) look states=dot; echo "dot";; c) look states=glow; echo "glow";;
        o) look tools=own; echo "own";; f) look tools=on; echo "official";; n) look tools=off; echo "off";;
        s) [ $on = on ] && on=off || on=on; look shader=$on; echo "shader $on";;
        p) ask '{"op":"input","data":"AXc="}';;
        q) break;;
    esac
done
