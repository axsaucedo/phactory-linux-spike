#!/bin/sh
# Start a test daemon with a few invented panes, for the showpieces.
# usage: . ./demo.sh   then: up, d '<json>', type <pane> <text>, down
here=${here:-$(cd "$(dirname "$0")" && pwd)}
root=$(cd "$here/../../../../../.." && pwd)
tmp=$root/tmp/native; mkdir -p "$tmp"
SOCK=${SOCK:-$HOME/.ph-lk-native-1.sock}
PH=$root/target/release/ph
WIN=$here/phwin/target/release/phwin
d() { "$PH" do "$SOCK" "$1"; }
b64() { printf '%b' "$1" | base64 | tr -d '\n'; }
say() { d "{\"op\":\"send\",\"pane\":\"$1\",\"data\":\"$(b64 "$2")\"}" >/dev/null; }
keys() { d "{\"op\":\"input\",\"data\":\"$(b64 "$1")\"}" >/dev/null; }
new() { mkdir -p "$tmp/$1"; d "{\"op\":\"newtab\",\"name\":\"$1\",\"cwd\":\"$tmp/$1\",\"argv\":[\"/bin/sh\",\"$here/fake.sh\",\"$1\"]}" >/dev/null; }
split() { d "{\"op\":\"split\",\"pane\":\"$2\",\"data\":\"$(b64 "$3")\",\"name\":\"$1\",\"argv\":[\"/bin/sh\",\"$here/fake.sh\",\"$1\"]}" >/dev/null; }
focus() { d "{\"op\":\"focus\",\"pane\":\"$1\"}" >/dev/null; }
tab() { d "{\"op\":\"tab\",\"a\":$1}" >/dev/null; }
shut() { d "{\"op\":\"kill\",\"pane\":\"$1\"}" >/dev/null; }
up() {
  # A new split runs a bare shell: the rc of a full one can start other programs.
  export PH_DEFAULT_CMD="/bin/zsh -f"
  "$PH" daemon "$SOCK" "$tmp/layout-$$.json" >"$tmp/daemon.log" 2>&1 & DPID=$!
  i=0; while [ ! -S "$SOCK" ] && [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done
}
down() { d '{"op":"kill-server"}' >/dev/null 2>&1; wait "$DPID" 2>/dev/null; rm -f "$SOCK" "$tmp/layout-$$.json"; }
