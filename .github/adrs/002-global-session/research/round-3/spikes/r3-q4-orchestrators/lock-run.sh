#!/bin/sh
# Runs one real-model command under the lock that all workers of round 3 share, and counts it.
# lock-run.sh NAME COMMAND...   (COUNT is the file that counts, 20 at most)
L=tmp/r3/model.lock
name=$1; shift
n=$(wc -l < "$COUNT" 2>/dev/null || echo 0)
[ "$n" -lt 20 ] || { echo "refused: 20 runs used"; exit 3; }
i=0; until mkdir "$L" 2>/dev/null; do i=$((i+1)); [ $i -lt 30 ] || { echo "lock busy for 15 minutes"; exit 4; }; sleep 30; done
trap 'rmdir "$L"' EXIT; trap 'exit 1' INT TERM
echo "$(date -u +%H:%M:%S) $name" >> "$COUNT"
"$@"
