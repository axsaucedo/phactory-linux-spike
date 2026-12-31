# sh bg.sh FOLDER COUNTNAME FILE [MORE]: a background session, started from a pane of ph.
. ./tmp/q2/here.sh
take "$2" || exit 1
P=$(ph new --no-focus -n "starter$RANDOM" -c $B/work/$1 /bin/sh); [ -n "$P" ] || { free; exit 1; }; echo $P > $B/starter
echo "$B/c --bg $4 \"\$(cat $PWD/$3)\" > $B/out/$2.txt 2>&1" > $B/out/$2.sh; ph send $P ". $B/out/$2.sh" --enter
for i in 1 2 3 4 5 6 7 8; do [ -s $B/out/$2.txt ] && break; sleep 1; done; cat $B/out/$2.txt
