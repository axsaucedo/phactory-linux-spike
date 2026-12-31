# sh say.sh PANE COUNTNAME FILE: his words into a pane, and how the turn ends as ph tells it. Under the lock.
. ./tmp/q2/here.sh
take "$2" || exit 1
t=$(date +%s); ph send $1 "$(cat $3)"; sleep 0.5; ph send $1 --key Enter; sleep 1
ph wait $1 --state done,blocked,error,closed --timeout ${4:-100}; echo "wait ended with $? after $(($(date +%s)-t)) s"
free
ph ls --json | python3 -c "import json,sys; [print({k:p[k] for k in ('pane','state','kind','message','needs','children')}) for p in json.load(sys.stdin)]"
ph read $1 | grep -v '^$' | tail -${5:-25}
