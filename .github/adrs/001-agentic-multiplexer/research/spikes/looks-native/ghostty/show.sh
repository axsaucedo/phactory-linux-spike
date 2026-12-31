#!/bin/sh
# Rung 1: each ph pane in a real Ghostty split, with one shader per split.
# Opens our own Ghostty process with our own config, plays, closes it. The
# splits are made with key presses posted to that one process id: scripting it
# through osascript reached the owner's Ghostty instead, even by process id.
# usage: ghostty/show.sh [record | hold | cost]     hold: stays open until Enter
g=$(cd "$(dirname "$0")" && pwd); here=$(dirname "$g"); SOCK=$HOME/.ph-lk-native-g$$.sock; . "$here/demo.sh"
run=$tmp/g$$; mkdir -p "$run"; KP=$root/tmp/kp
[ -x "$KP" ] || swiftc -O -o "$KP" "$here/../real-terminal/sw/kp.swift"
key() { "$KP" post $G "$1"; }
# To one split's own terminal: marker, focused, state, and a nudge of the
# cursor colour (Ghostty starts the shader's clock when it changes).
n=0; sig() { n=$(((n+1)%50)); printf '\033]4;248;#504801;249;#%02x%02x00\007\033]12;#bb%02xbb\007' $(($2*255)) "$3" $((160+n)) >"$(cat "$run/split$1/tty")"; }
trap '[ -n "$G" ] && kill $G 2>/dev/null; down; rm -rf "$run"' EXIT INT TERM
up; new api; new agent-1; new tests; new deploy; printf 'api\nagent-1\ntests\ndeploy\n' >"$run/panes"
{ sed "s|@HERE@|$g|" "$g/run.config"; echo "command = /bin/sh $g/pane.sh $PH $SOCK $run"
  printf 'keybind = f5=new_split:right\nkeybind = f6=new_split:down\nkeybind = f7=toggle_split_zoom\nkeybind = f8=close_surface\nkeybind = f9=goto_split:left\n'; } >"$run/config"
/Applications/Ghostty.app/Contents/MacOS/ghostty --config-default-files=false --config-file="$run/config" >"$tmp/ghostty.log" 2>&1 & G=$!
sleep 2.5; key f5; sleep 0.8; key f6; sleep 0.8; ls "$run"
[ -d "$run/split3" ] || { echo "the splits did not open"; exit 1; }
sig 1 1 0; sig 2 0 0; sig 3 0 0
if [ "$1" = cost ]; then python3 - $G <<P
import os,signal,re,subprocess as sp,statistics as st,sys,time
p=int(sys.argv[1])
g=lambda:int(re.search(r"\"Device Utilization %\"=(\\d+)",sp.check_output(["ioreg","-r","-d","1","-w","0","-c","IOAccelerator"],text=True)).group(1))
def c():
    m,s=sp.check_output(["ps","-o","cputime=","-p",str(p)],text=True).strip().rsplit(":",1);return int(m.split(":")[-1])*60+float(s)
def sp_(sig):
    os.kill(p,sig);time.sleep(.6);a=c();v=[]
    for _ in range(12): time.sleep(.25);v.append(g())
    return st.mean(v),(c()-a)/3.6*100
r=[(sp_(signal.SIGSTOP),sp_(signal.SIGCONT)) for _ in range(8)]
d=sorted(b[0]-a[0] for a,b in r)
print("3 splits, always animating: GPU +%.1f (%.0f to %.0f) points, cpu %.1f%%"%(st.median(d),d[1],d[-2],st.median(b[1] for a,b in r)))
P
exit; fi
if [ "$1" = record ]; then
  id=$(swift "$here/../visual/winid.swift" $G | head -1 | cut -d' ' -f1)
  "$root/tmp/rec" "$id" 13 "$tmp/ghostty.mp4" 60 & R=$!; sleep 1.2
fi
sig 1 0 0; sig 2 1 0; sleep 1; sig 2 0 0; sig 3 1 0; sleep 1; sig 3 0 0; sig 1 1 0; sleep 1
say agent-1 'working\n'; sig 2 0 1; sleep 1.6; say agent-1 'blocked\n'; sig 2 0 2; sleep 1.6; say agent-1 'done\n'; sig 2 0 3; sleep 1.4
key f7; sleep 0.9; key f7; sleep 0.6; key f6; sleep 0.9; key f8; sleep 0.6
[ -n "$R" ] && { wait $R; ffmpeg -v error -y -i "$tmp/ghostty.mp4" -vf "fps=60,scale=1100:-2" -c:v libx264 -crf 25 -pix_fmt yuv420p "$here/media/ghostty-splits.mp4"; }
[ "$1" = hold ] && { echo "Enter closes it"; read -r _; }
:
