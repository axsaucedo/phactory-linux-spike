# sh hangup.sh: which headless Claude outlives the pane it was started from? No model is asked: each waits for input that never comes.
. ./tmp/q2/here.sh; D=$B/out/hang; rm -rf $D; mkdir -p $D; mkfifo $D/in1 $D/in2
sleep 45 > $D/in1 & H1=$!; sleep 45 > $D/in2 & H2=$!          # hold the inputs open, from outside of the pane
F="-p --input-format stream-json --output-format stream-json --verbose"
cat > $D/go.sh <<X
nohup sleep 60 > /dev/null 2>&1 & echo \$! > $D/sleep.pid
nohup $B/c $F < $D/in1 > $D/nohup.txt 2>&1 & echo \$! > $D/nohup.pid
python3 -c 'import os,sys; os.fork() and os._exit(0); os.setsid(); open("$D/own.pid","w").write(str(os.getpid())); os.execv(sys.argv[1], sys.argv[1:])' $B/c $F < $D/in2 > $D/own.txt 2>&1
X
P=$(ph new --no-focus -n "hang$RANDOM" -c $B/work/main-headless /bin/sh); ph send $P ". $D/go.sh" --enter; sleep 7
look() { for n in sleep nohup own; do printf '%s: ' $n; ps -o comm= -p $(cat $D/$n.pid) || echo gone; done; }
echo "before"; look; ph close $P; sleep 4; echo "4 s after the pane was closed"; look
kill $H1 $H2 $(cat $D/sleep.pid) $(cat $D/own.pid) 2>/dev/null   # all recorded when they were started
