#!/usr/bin/env python3
"""Send terminal queries one at a time and log every reply byte, with timing.

Usage: qprobe.py <out.json> [hold-seconds]
Runs in raw mode on its own tty. For each query it writes the bytes, then reads
for 0.4 s and records what came back. Holds the screen for hold-seconds at the end
so a screenshot can be taken, then exits.
"""
import json, os, select, sys, termios, time, tty

ST = "\x1b\\"
Q = [
    ("DA1", "\x1b[c"), ("DA2", "\x1b[>c"), ("DA3", "\x1b[=c"),
    ("DSR5", "\x1b[5n"), ("CPR", "\x1b[6n"), ("DECXCPR", "\x1b[?6n"),
    ("XTVERSION", "\x1b[>q"), ("DECRQM-2026", "\x1b[?2026$p"), ("DECRQM-2004", "\x1b[?2004$p"),
    ("KITTY-KB?", "\x1b[?u"), ("OSC10-fg", "\x1b]10;?" + ST), ("OSC11-bg", "\x1b]11;?" + ST),
    ("OSC12-cursor", "\x1b]12;?" + ST), ("OSC4-1", "\x1b]4;1;?" + ST),
    ("WIN-PX 14t", "\x1b[14t"), ("CELL-PX 16t", "\x1b[16t"), ("WIN-CH 18t", "\x1b[18t"),
    ("XTGETTCAP-TN", "\x1bP+q544e" + ST), ("DECRQSS-SGR", "\x1bP$qm" + ST),
    ("KITTY-GFX?", "\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA" + ST),
    ("OSC7501?", "\x1b]7501;?\x07"),
    ("ITERM-CELLSIZE", "\x1b]1337;ReportCellSize" + ST),
]
out = sys.argv[1]
hold = float(sys.argv[2]) if len(sys.argv) > 2 else 0
fd = 0
saved = termios.tcgetattr(fd)
tty.setraw(fd)
res = {"env": {k: os.environ.get(k) for k in ("TERM", "TERM_PROGRAM", "AMUX_PANE")}, "q": []}
def drain(t):
    got, end = b"", time.time() + t
    while True:
        r, _, _ = select.select([fd], [], [], max(0, end - time.time()))
        if not r:
            return got
        got += os.read(fd, 4096)
drain(0.3)
for name, q in Q:
    t0 = time.time()
    os.write(1, q.encode())
    got = drain(0.4)
    res["q"].append({"name": name, "query": q.encode().hex(), "reply": got.decode("latin1")})
os.write(1, b"\x1b[2J\x1b[H")
for r in res["q"]:
    os.write(1, ("%-15s %s\r\n" % (r["name"], repr(r["reply"])[:70])).encode())
termios.tcsetattr(fd, termios.TCSADRAIN, saved)
json.dump(res, open(out, "w"), indent=1)
time.sleep(hold)
