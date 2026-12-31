"""Double answers: a program in the pane sends terminal queries while a pass-through client is
attached. The daemon (libghostty-vt) answers, and so does the outer terminal (here tmux). Count
what the program receives, with and without the client's reply filter."""
from outer import *
Q = W + "/tmp/run/q.txt"
PROG = ("import os,sys,tty,time,select;tty.setraw(0);time.sleep(2);"
        "os.write(1,b'\\x1b[c\\x1b[>c\\x1b[6n\\x1b]11;?\\x1b\\\\\\x1b[?2004$p\\x1b]7501;?\\x1b\\\\');"
        "end=time.time()+2;buf=b''\n"
        "while time.time()<end:\n"
        " r,_,_=select.select([0],[],[],0.1)\n"
        " if r: buf+=os.read(0,4096)\n"
        f"open('{Q}','wb').write(buf)")
for flags in ([], ["--no-filter"]):
    p = core("new", "--cwd", W + "/tmp", "--", "python3", "-c", PROG)["pane"]
    outer_start([BIN, "attach", str(p), *flags]); time.sleep(5)
    print("filter" if not flags else "no filter", "->", open(Q, "rb").read())
    tmux("kill-session", "-t", "t", check=False); core("kill", p)
