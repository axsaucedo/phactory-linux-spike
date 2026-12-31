#!/bin/sh
# CPU of our own Ghostty instance over a window, plus system GPU utilisation samples (no sudo).
# usage: measure.sh <config> <seconds> <command...>
here=$(cd "$(dirname "$0")" && pwd)
cfg=$1; secs=$2; shift 2
pid=$("$here/launch.sh" "$cfg" "$@")
sleep 3
cpu() { ps -o cputime= -p "$pid" | awk -F'[:.]' '{print ($1*60+$2)+("0."$3)}'; }
a=$(cpu); gpu=""
i=0; while [ $i -lt "$secs" ]; do
  g=$(ioreg -r -d 1 -w 0 -c IOAccelerator | grep -o '"Device Utilization %"=[0-9]*' | head -1 | cut -d= -f2)
  gpu="$gpu $g"; sleep 1; i=$((i+1)); done
b=$(cpu)
echo "$(basename "$cfg") cpu%=$(echo "($b-$a)*100/$secs" | bc -l | cut -c1-5) gpu%samples:$gpu"
kill "$pid" 2>/dev/null
sleep 1
