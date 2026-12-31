# sh headless.sh FOLDER COUNTNAME FILE [SESSION]: one headless turn, started from a pane of ph as a session there would, with nohup.
. ./tmp/q2/here.sh
take "$2" || exit 1
P=$(ph new --no-focus -n "starter$RANDOM" -c $B/work/$1 /bin/sh); [ -n "$P" ] || { free; exit 1; }; echo $P > $B/starter
cat > $B/out/$2.sh <<X
nohup $B/c -p "\$(cat $PWD/$3)" ${4:+--resume $4} --output-format json > $B/out/$2.json 2> $B/out/$2.err & echo \$! > $B/out/$2.pid
X
ph send $P ". $B/out/$2.sh" --enter; sleep 2; cat $B/out/$2.pid
( while kill -0 $(cat $B/out/$2.pid) 2>/dev/null; do sleep 1; done; free; now > $B/out/$2.ended ) > /dev/null 2>&1 &
