#!/usr/bin/env python3
"""How many pictures a build of ph asks Ghostty for, and what it sends, in each kind of rest. A write is a picture, up to
the 120 a second of the display.   usage: count.py PH [rec-prefix]    with a prefix the recordings go to tmp/play for win.py"""
import base64, json, pathlib, sys, time
import scenes as s
from scenes import sc, ROOT
sc.PH = pathlib.Path(sys.argv[1]).resolve(); pre = sys.argv[2] if len(sys.argv) > 2 else None
def main():
    d = sc.Daemon(); log = []; allb = []; t0 = [time.time()]; feed = sc.Client.feed
    sc.Client.feed = lambda self, b: (allb.append(b), log.append([round((time.time() - t0[0]) * 1000, 1), base64.b64encode(b).decode()]), feed(self, b))[2]
    def cpu(): 
        import subprocess; p = subprocess.run(["ps", "-o", "cputime=", "-p", str(d.p.pid)], capture_output=True, text=True).stdout.strip().split(":"); return sum(float(x) * 60 ** i for i, x in enumerate(reversed(p)))
    def part(name, secs, act=None):
        if pre: (s.OUT.parent / "play" / f"{pre}{name.split(':')[0]}-from.json").write_text(json.dumps([[0, base64.b64encode(b"".join(allb)).decode()]]))
        log.clear(); t0[0] = time.time(); c0 = cpu()
        if act: act()
        c.run(max(0, t0[0] + secs - time.time())); n = len(log); b = sum(len(base64.b64decode(x)) for _, x in log)
        print(f"{name:34s} {n / secs:6.1f} pictures/s  {b / secs / 1000:7.2f} KB/s  daemon {100 * (cpu() - c0) / secs:4.1f}%", flush=True)
        if pre: (s.OUT.parent / "play" / f"{pre}{name.split(':')[0]}.json").write_text(json.dumps(log))
    try:
        d.look("sidebar=on"); c = sc.Client(d); s.panes(d); c.run(6)
        part("rest: nobody works", 4)
        for p in "ab": d.say(p, "work")
        c.run(1); part("work: two agents", 4)
        def tabs():
            for _ in range(4): d.do("focus", pane="t2"); c.run(0.5); d.do("focus", pane="a"); c.run(0.5)
        def panes():
            for _ in range(4): d.do("focus", pane="b"); c.run(0.5); d.do("focus", pane="a"); c.run(0.5)
        part("tabs: a switch every 0.5 s", 4, tabs); part("panes: a change every 0.5 s", 4, panes)
        part("asks: an agent stops and asks", 7, lambda: d.say("b", "ask"))
        def typing():
            for i in range(40): c.type(b"x"); c.run(0.1)
        part("typing: 10 keys a second", 4, typing)
    finally: d.close()
main()
