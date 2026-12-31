# sh hand.sh COUNTNAME FILE WORKERFOLDER: his words to the main session; once the worker's suite runs, ph is stopped and started. The lock is held throughout.
. ./tmp/q2/here.sh
take "$1" || exit 1
ph send main "$(cat $2)"; sleep 0.5; ph send main --key Enter
for i in $(seq 120); do cat $(find $B/work/$3 -name .check.log) /dev/null 2>/dev/null | grep -q began && break; sleep 1; done
echo "$(now) the suite runs"; ph ls; ps -Ao pid,ppid,command | grep "[/]bin/claude\|[c]laude bg-spare" | grep "r3-q2\|setting-sources project" | cut -c1-150
kill -TERM $(cat $B/daemon.pid); sleep 3; echo "$(now) ph is stopped"
ps -Ao pid,ppid,command | grep "[/]bin/claude\|[c]laude bg-spare" | grep "r3-q2\|setting-sources project" | cut -c1-150; ps -Ao pid,ppid,command | grep "[c]heck.sh\|[t]ick.sh" | grep -v snapshot
bash tmp/q2/daemon.sh; sleep 2; ph ls; free
