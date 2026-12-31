#!/usr/bin/env python3
"""Measurements: ./measure.py echo | pace | cost | bytes | slow
Prints one line per setup. `cost` opens our own windows; the others need none.
CPU is our Ghostty's cputime, GPU is our Ghostty's own GPU time (IORegistry AppUsage), both as a
share of one second, so other work on the machine does not count. The setups with other shaders take their files from SHADERS,
with : between them."""
import base64, json, os, pathlib, re, select, socket, statistics as st, struct, subprocess, sys, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent / "tools"))
from stage import HERE, Stage
OURS = str(HERE / "phactory.glsl"); OTHERS = [x for x in os.environ.get("SHADERS", "").split(":") if x]

def gpu(pid):
    out = subprocess.run(["ioreg", "-r", "-c", "AGXDeviceUserClient", "-l", "-w0"], capture_output=True, text=True).stdout
    t = 0
    for blk in out.split("+-o ")[1:]:
        if f'"pid {pid},' in blk: t += sum(int(x) for x in re.findall(r'"accumulatedGPUTime"=(\d+)', blk))
    return t / 1e9
def cpu(pid):
    p = subprocess.run(["ps", "-o", "cputime=", "-p", str(pid)], capture_output=True, text=True).stdout.strip().split(":")
    return sum(float(x) * 60 ** i for i, x in enumerate(reversed(p)))

def fill(s, n, first):
    lv = [first]; k = 0
    while len(lv) < n:
        b = lv.pop(0); k += 1; lv += [b, s.agent("split", ("builder", "shell")[k % 2], "api", pane=b, data="v" if k in (2, 3, 8, 9, 10, 11, 12, 13, 14, 15) else "h")]
    return lv

def cost():
    setups = [("no shader, ph as today", dict(mode="off", shaders=[])), ("numbers sent, no shader", dict(mode="tick", shaders=[])),
              ("ours, loop off, daemon ticks 8 ms", dict(mode="tick")), ("ours, loop off, daemon ticks 16 ms", dict(mode="tick", tick=16)),
              ("ours, loop off, slow lights at 15 fps", dict(mode="tick", idle=15)), ("ours, loop off, slow lights at 30 fps", dict(mode="tick", idle=30)),
              ("ours, loop off, daemon pokes a cell 8 ms", dict(mode="poke")), ("ours, loop off, pokes, slow lights 15 fps", dict(mode="poke", idle=15)),
              ("ours, Ghostty's loop always on", dict(mode="stamp", loop="always")),
              ("the others, loop always on", dict(mode="off", shaders=OTHERS, loop="always")), ("ours + the others, loop always on", dict(mode="tick", shaders=[OURS] + OTHERS, loop="always")),
              ("ours + the others, loop on, stamped", dict(mode="stamp", shaders=[OURS] + OTHERS, loop="always"))]
    want = sys.argv[2:]
    for i, (name, kw) in enumerate(setups):
        if want and str(i) not in want: continue
        s = Stage("cost", **kw)
        try:
            p = s.agent(kind="builder"); s.do("kill", pane="p1"); s.agent(kind="shell"); s.do("tab", a=1); lv = [p]
            for n in (1, 22):
                if n > 1: lv = fill(s, n, p)
                s.do("input", data="\x1b[I")
                for q in lv[: max(1, n // 2)]: s.state(q, "working")
                time.sleep(3)
                pid = s.gh; dpid = s.daemon.pid
                def span(secs, f):
                    read = lambda: (cpu(pid), gpu(pid), cpu(dpid), int(s.do("fx-bytes")["text"]) / 1e5, time.time())
                    a = read(); f(secs); b = read(); return [100 * (b[j] - a[j]) / (b[4] - a[4]) for j in range(4)]
                rest = span(8, time.sleep)
                def busy(secs):      # something moves all the time
                    e = time.time() + secs; k = 0
                    while time.time() < e:
                        s.do("tab", a=1 + (k % 2)) if n == 1 else s.do("focus", pane=lv[(k * 5) % n]); k += 1; time.sleep(0.2)
                    s.do("tab", a=1)
                act = span(8, busy)
                f = lambda r: f"ghostty cpu {r[0]:4.1f}% gpu {r[1]:4.1f}%  daemon {r[2]:4.1f}%  numbers {r[3]:4.1f} kB/s"
                print(f"{name:42s} {n:2d} panes | rest: {f(rest)} | moving: {f(act)}", flush=True)
        finally: s.close()

class Client:
    """A whole-screen client without a terminal: what ph attach reads, timed."""
    def __init__(self, s, cols=120, rows=34, rcv=None):
        self.c = socket.socket(socket.AF_UNIX)
        if rcv: self.c.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, rcv)
        self.c.connect(s.sock); self.buf = b""; self.total = 0
        self.send(b"J", json.dumps({"op": "ui", "v": 2, "cols": cols, "rows": rows, "facts": {"fg": "bbbbbb", "bg": "000000", "cell_w": 16, "cell_h": 33}}).encode())
    def send(self, k, b): self.c.sendall(k + struct.pack(">I", len(b)) + b)
    def frame(self, timeout):
        while True:
            if len(self.buf) >= 5 and len(self.buf) >= 5 + (n := struct.unpack(">I", self.buf[1:5])[0]):
                f = self.buf[5:5 + n]; self.buf = self.buf[5 + n:]; self.total += n; return f
            if not select.select([self.c], [], [], timeout)[0]: return None
            b = self.c.recv(1 << 16)
            if not b: return None
            self.buf += b
    def drain(self, t):
        e = time.time() + t
        while time.time() < e: self.frame(max(0.001, e - time.time()))

def echo():
    for mode in ("off", "tick", "poke", "stamp"):
        for n in (1, 22):
            for moving in (False, True):
                if mode == "off" and moving: continue
                s = Stage("echo", mode=mode, window=False)
                try:
                    c = Client(s); c.drain(0.5)
                    p = s.do("newtab", argv=["/bin/cat"], cwd="/")["text"]
                    lv = fill(s, n, p) if n > 1 else [p]
                    s.do("focus", pane=p); c.drain(1.5); lat = []
                    for i in range(150):
                        if moving and i % 4 == 0: s.state(lv[-1], ("blocked", "working")[i // 4 % 2]) if n > 1 else s.do("popup"); 
                        if moving and n == 1 and i % 4 == 0: s.do("popup")
                        c.drain(0.023 + (i % 7) / 1000)
                        ch = bytes([97 + i % 26]); t = time.perf_counter(); c.send(b"I", ch)
                        while (f := c.frame(1)) is not None:
                            if b"\x1b[?25l" in f and ch in f: break
                        lat.append((time.perf_counter() - t) * 1000)
                    lat.sort()
                    print(f"echo  {mode:5s} {n:2d} panes {'while animating' if moving else 'at rest':16s} median {st.median(lat):.2f} ms  p95 {lat[int(len(lat) * .95)]:.2f} ms  worst {lat[-1]:.2f} ms", flush=True)
                finally: s.close()

def size():
    for mode in ("off", "tick", "poke", "stamp"):
        for n in (3, 22):
            s = Stage("bytes", mode=mode, window=False)
            try:
                c = Client(s); c.drain(0.5); a, b, *_ = s.scene()
                if n > 3: fill(s, 20, a); 
                c.drain(3); r = []
                for name, f in (("focus move", lambda: s.do("focus", pane=b)), ("split", lambda: s.agent("split", "shell", "api", pane=b)), ("blocked, 6 s of breathing", lambda: s.state(b, "blocked")), ("rest, 3 s", lambda: None)):
                    t0 = c.total; f(); c.drain(7 if "6 s" in name else 3 if "rest" in name else 1.5); r.append(f"{name} {(c.total - t0) / 1000:.1f} kB")
                print(f"bytes {mode:5s} {n:2d} panes  " + "  ".join(r), flush=True)
            finally: s.close()

def slow():
    """A client that reads 20 kB/s while things move, then catches up: how far behind does it get?"""
    s = Stage("slow", window=False)
    try:
        c = Client(s, rcv=8192); c.drain(0.5); a, b, cc, *_ = s.scene(); c.drain(1)
        fast = Client(s); fast.drain(0.5); t = time.time(); k = 0; got = 0
        while time.time() - t < 8:
            s.do("focus", pane=(a, b, cc)[k % 3]); k += 1
            for _ in range(5):
                if select.select([c.c], [], [], 0)[0]: got += len(c.c.recv(1000))
                fast.drain(0.05)
        t = time.time(); s.do("focus", pane=a); left = 0; c.c.settimeout(0.5)
        try:
            while True:
                b_ = c.c.recv(65536); left += len(b_)
        except TimeoutError: pass
        print(f"slow client: read {got / 1000:.0f} kB in 8 s, {left / 1000:.0f} kB were waiting when it caught up; the fast client got {fast.total / 1000:.0f} kB")
    finally: s.close()

def pace():
    """New pictures of our window on screen while the focus keeps moving, 120 a second at most."""
    for name, kw in (("daemon ticks 8 ms", dict(mode="tick")), ("daemon ticks 16 ms", dict(mode="tick", tick=16)), ("daemon pokes 8 ms", dict(mode="poke")), ("Ghostty's loop", dict(mode="stamp", loop="always"))):
        s = Stage("pace", **kw)
        try:
            a, b, c, *_ = s.scene(); time.sleep(1.5); s.do("input", data="\x1b[I")
            for n in (3, 22):
                if n > 3: fill(s, 20, c); time.sleep(1.5)
                r, d = s.record(6, "pace", "t"); time.sleep(1); t0 = time.time()
                while time.time() - t0 < 4: s.do("focus", pane=(a, b, c)[int(time.time() * 5) % 3]); time.sleep(0.2)
                r.wait(); ts = [float(x) for x in (d / "times.txt").read_text().split()]
                g = sorted((y - x) * 1000 for x, y in zip(ts, ts[1:]) if y - x < 0.15)
                print(f"pace {name:20s} {n:2d} panes  {len(g)} new pictures, median gap {st.median(g):.1f} ms, p95 {g[int(len(g) * .95)]:.1f} ms, worst {g[-1]:.1f} ms", flush=True)
        finally: s.close()

dict(pace=pace, echo=echo, cost=cost, bytes=size, slow=slow)[sys.argv[1]]()
