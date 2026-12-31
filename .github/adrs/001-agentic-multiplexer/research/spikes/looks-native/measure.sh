#!/bin/sh
# What the native window costs. Other programs run on this machine, so
# each cost is the median of 8 back-to-back pairs of 3 s: thing off, thing on.
# usage: ./measure.sh
here=$(cd "$(dirname "$0")" && pwd); SOCK=$HOME/.ph-lk-native-m.sock; . "$here/demo.sh"
rm -f "$tmp/m"; uptime; up; new t1
win() { mkfifo "$tmp/m"; "$WIN" "$SOCK" --size 1300x800 --commands --float <"$tmp/m" >"$tmp/m.log" 2>&1 & W=$!; exec 9>"$tmp/m"; sleep 2.5; }
bye() { echo stats >&9; echo quit >&9; exec 9>&-; wait $W; rm -f "$tmp/m"; grep -E "echo|draws" "$tmp/m.log"; }
echo_() { focus "$1"; say "$1" 'cat\n'; sleep 0.5; echo "echo 200" >&9; sleep 9; grep echo "$tmp/m.log" | tail -1; }
pairs() { python3 - "$1" "$2" "$3" "$W" "$DPID" "$PH" "$SOCK" <<'P' 9>&9
import base64,json,os,re,statistics as st,subprocess as sp,sys,time
name,off,on,W,D,PH,SOCK=sys.argv[1:]
WS=sp.check_output(["pgrep","-x","WindowServer"],text=True).strip()
def cpu(p):
    m,s=sp.check_output(["ps","-o","cputime=","-p",p],text=True).strip().rsplit(":",1); h=0
    for x in m.split(":"): h=h*60+int(x)
    return h*60+float(s)
def gpu(): return int(re.search(r'"Device Utilization %"=(\d+)',sp.check_output(["ioreg","-r","-d","1","-w","0","-c","IOAccelerator"],text=True)).group(1))
def d(j): sp.run([PH,"do",SOCK,json.dumps(j)],stdout=sp.DEVNULL)
def do(c):
    if c.startswith(">"): os.write(9,(c[1:]+"\n").encode())
    elif c.startswith("say"):
        _,ps,t=c.split(" ",2)
        for p in ps.split(","): d({"op":"send","pane":p,"data":base64.b64encode((t+"\n").encode()).decode()})
def span(c):
    do(c); time.sleep(0.6); a=[cpu(p) for p in (W,D,WS)]; t=time.time(); g=[]; i=0
    while time.time()-t<3:
        if c.startswith("move"): d({"op":"focus","pane":c.split()[1+i%2]}); i+=1; time.sleep(0.25)
        else: time.sleep(0.25)
        g.append(gpu())
    dt=time.time()-t
    return [ (cpu(p)-x)/dt*100 for p,x in zip((W,D,WS),a)]+[st.mean(g)]
rs=[(span(off),span(on)) for _ in range(8)]
m=lambda i,k: st.median(r[k][i] for r in rs); df=lambda i: st.median(r[1][i]-r[0][i] for r in rs)
q=lambda i: sorted(r[1][i]-r[0][i] for r in rs)
print(f"{name:32} window {m(0,1):4.1f}%  daemon {m(1,1):4.1f}%  WindowServer {df(2):+5.1f} ({q(2)[1]:+.0f} to {q(2)[-2]:+.0f})  GPU {df(3):+5.1f} ({q(3)[1]:+.0f} to {q(3)[-2]:+.0f}) points")
P
}
win; pairs "1 pane: shown, at rest" ">window 0" ">window 1"; pairs "1 pane: colours always turning" ">drift 0" ">drift 1"; echo_ t1; bye
n=1; add() { split "x$n" "$1" "$2"; n=$((n+1)); }
add t1 h; add t1 h; add x1 h; for p in t1 x1 x2 x3; do add $p v; done; for p in t1 x1 x2 x3 x4 x5 x6 x7; do add $p v; done; for p in t1 x1 x2 x3 x4 x5; do add $p v; done
PH_SOCK=$SOCK "$PH" ls | head -1
win
pairs "22 panes: shown, at rest" ">window 0" ">window 1"
pairs "22 panes: focus moving 4/s" "" "move t1 x7"
pairs "22 panes: 6 agents working" "say t1,x1,x2,x3,x4,x5 idle" "say t1,x1,x2,x3,x4,x5 working"
do_idle() { for p in t1 x1 x2 x3 x4 x5; do say $p 'idle\n'; done; }; do_idle
pairs "22 panes: colours always turning" ">drift 0" ">drift 1"
echo ">drift 0" >&9; echo_ x7; ps -o rss= -p $W | awk '{print "window MB", $1/1024}'; bye; down; uptime
