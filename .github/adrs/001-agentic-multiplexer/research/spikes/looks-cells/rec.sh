#!/bin/sh
# Record one showpiece, our own window only (by window id), to media/<name>.mp4.
# Needs tmp/winid and tmp/wincap (built below).
# usage: rec.sh <scene> <px|cells> <seconds> [name]
here=$(cd "$(dirname "$0")" && pwd); root="$here/../../../../../.."; tmp="$root/tmp"
name=${4:-$2-$1}; dir="$tmp/rec-$name"; rm -rf "$dir"; mkdir -p "$here/media" "$tmp"
[ -x "$tmp/winid" ] || swiftc -O "$here/winid.swift" -o "$tmp/winid"
[ -x "$tmp/wincap" ] || swiftc -O "$here/../visual/wincap.swift" -o "$tmp/wincap"
pid=$("$here/open.sh" /usr/bin/env FX_HOLD=6 $FX_ENV "$here/fx/target/release/fx" "$2" "$1" "$tmp/runs.jsonl")
id=""; n=0; while [ -z "$id" ] && [ $n -lt 40 ]; do sleep 0.1; id=$("$tmp/winid" "$pid" | grep " 1 " | head -1 | cut -d' ' -f1); n=$((n+1)); done
[ -n "$id" ] || { echo "no window"; kill "$pid"; exit 1; }
"$tmp/wincap" "$id" "$3" "$dir"
kill "$pid" 2>/dev/null
# real capture times, so the clip plays at the speed it happened
awk 'NR>1{printf "file f%05d.jpg\nduration %.4f\n", NR-2, $1-p} {p=$1} END{printf "file f%05d.jpg\nduration 0.05\nfile f%05d.jpg\n", NR-1, NR-1}' "$dir/times.txt" > "$dir/list.txt"
ffmpeg -v error -y -f concat -i "$dir/list.txt" -vf "scale=1320:-2,fps=60" -c:v libx264 -crf 24 -preset slow -pix_fmt yuv420p "$here/media/$name.mp4" && ls -la "$here/media/$name.mp4"
