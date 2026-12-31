#!/bin/sh
# Run a command and log one line to attempts.tsv. Usage:
#   log/rec.sh KIND FEATURE "note" command args...
# Output of the command goes to ../../../../../../../../tmp/last-<kind>.txt and the tail is printed.
HERE=$(cd "$(dirname "$0")" && pwd)
kind=$1 feat=$2 note=$3; shift 3
T=$(date -u +%Y-%m-%dT%H:%M:%SZ)
OUT=$HERE/../../../../../../../../../tmp/last-$kind.txt
mkdir -p "$(dirname "$OUT")"
"$@" > "$OUT" 2>&1; rc=$?
[ $rc -eq 0 ] && res=pass || res=fail
printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$T" "$kind" "$*" "$res" "$feat" "$note" >> "$HERE/attempts.tsv"
if grep -qE "^(PASS|FAIL) " "$OUT"; then grep -E "^(FAIL|PASS)" "$OUT" | grep -v "^PASS" | cut -c1-400; echo "passed: $(grep -c ^PASS "$OUT") failed: $(grep -c ^FAIL "$OUT")"; else tail -n ${TAILN:-40} "$OUT"; fi
echo "== $res (rc=$rc)"
exit $rc
