# sh answer.sh PANE COUNTNAME FILE: an answer in his words to an open question with choices, by its last choice, "Type something else".
. ./tmp/q2/here.sh
ph tell $1 "$(cat $3)"; echo "ph tell ended with $?"
take "$2" || exit 1
n=$(ph read $1 | sed -n 's/^[^0-9]*\([0-9]\)\. Type something.*/\1/p'); i=1; while [ $i -lt $n ]; do ph send $1 --key Down; sleep 0.2; i=$((i+1)); done
ph send $1 "$(cat $3)"; sleep 0.5; ph send $1 --key Enter; sleep 2; ph read $1 | grep -v '^$' | tail -14
