#!/usr/bin/env python3
"""Measurements: ./measure.py echo | guard | window | resize
`echo` and `guard` need no window. `window` opens one of ours, behind what you do, and measures cost in
each colour mode, with working agents, and shows it with a second client of another size; `resize` drags
its size;
`window big` does the cost part in a window the size of the screen.
CPU is our Ghostty's cputime, GPU is our Ghostty's own GPU time (IORegistry AppUsage), both as a share of
one second, so other work on the machine does not count, though it changes the chip's speed."""
import os, pathlib, re, statistics as st, subprocess, sys, threading, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent / "tools"))
from stage import HERE, TMP, Client, Stage, tool

def gpu(pid):
    out = subprocess.run(["ioreg", "-r", "-c", "AGXDeviceUserClient", "-l", "-w0"], capture_output=True, text=True).stdout
    return sum(int(x) for b in out.split("+-o ")[1:] if f'"pid {pid},' in b for x in re.findall(r'"accumulatedGPUTime"=(\d+)', b)) / 1e9
def cpu(pid):
    p = subprocess.run(["ps", "-o", "cputime=", "-p", str(pid)], capture_output=True, text=True).stdout.strip().split(":")
    return sum(float(x) * 60 ** i for i, x in enumerate(reversed(p)))

def cost(s, name, secs=8, f=time.sleep):
    read = lambda: (cpu(s.gh), gpu(s.gh), cpu(s.daemon.pid), int(s.fx("")["text"]) / 1e5, time.time())
    a = read(); f(secs); b = read(); r = [100 * (b[j] - a[j]) / (b[4] - a[4]) for j in range(4)]
    print(f"{name:44s} ghostty cpu {r[0]:5.1f}%  gpu {r[1]:5.1f}%  daemon {r[2]:4.1f}%  numbers {r[3]:4.1f} kB/s", flush=True)

def typing(s):
    def f(secs):
        e = time.time() + secs
        while time.time() < e: s.do("input", data="x"); time.sleep(0.12)
    return f

def window(big):
    s = Stage("cost", look="0", extra="window-width = 205\nwindow-height = 56\nwindow-position-x = 0\nwindow-position-y = 30" if big else "")
    try:
        time.sleep(0.5); s.scene(); x = s.agent(kind="draft", folder="draft"); s.fx("tabs=7 status=2 border=1 work=3 glow=2")
        for p in s.p + s.t: s.state(p, "idle")
        for name, k in (("always", "turn=1"), ("active, 5 s", "turn=2 wait=5"), ("off", "turn=0")):
            s.fx(k); s.awake(); time.sleep(9)
            cost(s, f"{name}: hands off for 9 s"); cost(s, f"{name}: typing 8 keys a second", f=typing(s))
        s.fx("look=2"); time.sleep(1); cost(s, "today's ph: typing 8 keys a second", f=typing(s)); s.fx("look=0")
        s.do("tab", a=1)
        for p in s.p[1:4]: s.state(p, "working")
        for fps in (30, 15):
            s.fx(f"turn=2 wait=5 fps={fps}"); time.sleep(8); cost(s, f"active, hands off, 3 agents work, {fps} a second")
        s.fx("turn=0"); time.sleep(2); cost(s, "off, 3 agents work, 8 a second"); s.fx("fps=30 turn=1"); s.awake(); cost(s, "always, 3 agents work")
        if big: return
        s.shot(TMP / "before.png")
        # A second client half the size, then one that is larger: the daemon draws for whoever came last.
        for cols, rows in ((80, 24), (150, 44)):
            c = Client(s, cols, rows, cell=(9, 18)); c.drain(1.5); s.shot(TMP / f"two-{cols}.png"); c.c.close(); time.sleep(0.5)
    finally: s.close()

def resize():
    """Resize the window like a hand would, 40 small steps, with the shader and with today's ph, and take
    pictures on the way and after."""
    s = Stage("resize", look="0", extra="window-position-x = 60\nwindow-position-y = 60")   # a covered window does not draw: grow first, so some of it shows
    try:
        time.sleep(0.5); s.scene(); s.states(); s.fx("tabs=7 status=2 turn=1")
        for name, k in (("today", "look=2"), ("turning", "look=0 turn=1 work=3")):
            s.fx(k); time.sleep(1)
            for way in ("out", "in"):
                r = subprocess.Popen([str(tool("resize")), str(s.gh), way], stdout=subprocess.PIPE, text=True); time.sleep(0.6)
                s.shot(TMP / f"resize-{name}-{way}-during.png"); r.communicate()
                for t in (0.3, 2): time.sleep(t); s.shot(TMP / f"resize-{name}-{way}-{t}.png")
    finally: s.close()

def echo():
    for name, look, k in (("today", "2", ""), ("off", "0", "turn=0"), ("active", "0", "turn=2 wait=5"), ("always", "0", "turn=1")):
        for n in (1, 22):
            s = Stage("echo", look=look, window=False)
            try:
                c = Client(s); c.drain(0.5); p = s.do("newtab", argv=["/bin/cat"], cwd="/")["text"]; lv = [p]; i = 0
                while len(lv) < n:
                    b = lv.pop(0); i += 1; lv += [b, s.agent("split", ("builder", "shell")[i % 2], pane=b, data="v" if i in (2, 3, 8, 9, 10, 11, 12, 13, 14, 15) else "h")]
                s.fx(k); s.do("focus", pane=p); c.drain(1.5); lat = []
                for i in range(200):
                    c.drain(0.023 + (i % 7) / 1000); ch = bytes([97 + i % 26]); t = time.perf_counter(); c.send(b"I", ch)
                    while (f := c.frame(1)) is not None:
                        if b"\x1b[?25l" in f and ch in f.split(b"\x1b[?25l")[1]: break
                    lat.append((time.perf_counter() - t) * 1000)
                lat.sort(); print(f"echo {name:7s} {n:2d} panes  median {st.median(lat):.2f} ms  p95 {lat[189]:.2f} ms  worst {lat[-1]:.2f} ms", flush=True)
            finally: s.close()

def guard():
    """What the shader shows when some of the numbers are missing or wrong: round 1's against ours."""
    import numpy as np
    from preview import Screen, Shader, settle
    lit = lambda im: (np.asarray(im)[66:-66].max(axis=2) > 60).mean() * 100
    s = Stage("guard", window=False)
    try:
        c = Client(s); scr = Screen(); settle(c, scr, 0.5); s.scene(); settle(c, scr, 1.5); im = scr.image()
        old = Shader(HERE.parent / "looks-shader/phactory.glsl"); new = Shader()
        print(f"cells alone: {lit(im):.1f}% of the middle is lit")
        for name, sh, magic, first, cells in (("round 1", old, 0x504802, 60, 16 + 2), ("round 2", new, 0x504803, 88, 18)):
            p = list(scr.pal); p[16] = magic
            if first == 60: p[16 + 4] = 1 << 16; p[16 + 60] = 1; p[16 + 61] = 120 << 12 | 30; p[16 + 62:] = [0] * 178   # round 1's layout, one pane
            sh.run(im, p).save(TMP / f"guard-{first}.png"); print(f"{name}: all numbers right {lit(sh.run(im, p)):.1f}%")
            a = list(p); a[16 + first:] = [0] * (240 - first)
            b = list(p); w = b[cells]; b[cells] = 8 << 16 | 16 << 8 | w & 255
            print(f"{name}: the panes' numbers never arrived {lit(sh.run(im, a)):.1f}%, the cell size is half of what it is {lit(sh.run(im, b)):.1f}%")
    finally: s.close()

if __name__ == "__main__":
    if sys.argv[1] == "window": window("big" in sys.argv)
    else: dict(echo=echo, guard=guard, resize=resize)[sys.argv[1]]()
