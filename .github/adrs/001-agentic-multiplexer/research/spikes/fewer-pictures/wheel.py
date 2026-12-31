#!/usr/bin/env python3
"""The wheel through history and the echo of a key, several builds of ph in turns: usage wheel.py ROUNDS PH...
ms from the event to the first frame, at the size of `make bench` (the wheel into 200,000 lines, three rows a turn).
All daemons run at once and each round asks each once, in another order, so whatever else the machine does hits all alike."""
import os, pathlib, random, statistics as st, sys, time
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parents[5]; sys.path.insert(0, str(ROOT / "tools"))
import json, struct, socket, subprocess, base64, signal, select
ENV = {k: v for k, v in os.environ.items() if not k.startswith(("PH_", "TMUX"))}
class Ph:
    def __init__(self, bin):
        self.name = pathlib.Path(bin).name; self.sock = os.path.expanduser(f"~/.ph-pf-wh-{os.getpid()}-{self.name}.sock"); d = ROOT / "tmp/wheel-run" / self.name; d.mkdir(parents=True, exist_ok=True)
        (d / "layout.json").unlink(missing_ok=True)
        self.p = subprocess.Popen([bin, "daemon", self.sock, d / "layout.json"], env={**ENV, "PH_DEFAULT_CMD": "/bin/cat", "PH_POWER_FILE": str(d / "power")}, cwd=d, stderr=subprocess.DEVNULL)
        while not os.path.exists(self.sock): time.sleep(0.01)
        flood = "i=0; awk 'BEGIN{for(i=0;i<200000;i++) printf \"line %06d xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\\n\", i}'; echo flooded; exec cat"
        r = json.loads(subprocess.run([bin, "do", self.sock, json.dumps({"op": "newtab", "argv": ["/bin/sh", "-c", flood]})], capture_output=True, text=True).stdout); assert r["ok"], r
        self.s = socket.socket(socket.AF_UNIX); self.s.connect(self.sock)
        b = json.dumps({"op": "ui", "shader": False, "cols": 200, "rows": 50, "facts": {"fg": "bbbbbb", "bg": "000000", "cell_w": 16, "cell_h": 33}}).encode(); self.s.sendall(b"J" + struct.pack(">I", len(b)) + b)
        self.wheel, self.echo = [], []
    def drain(self, quiet=0.03):
        while select.select([self.s], [], [], quiet)[0]: self.s.recv(1 << 16)
    def time(self, b):
        self.drain(); t = time.perf_counter(); self.s.sendall(b"I" + struct.pack(">I", len(b)) + b); assert select.select([self.s], [], [], 2)[0], (self.name, b, len(self.wheel), len(self.echo)); dt = time.perf_counter() - t; self.drain(); return dt * 1000
    def close(self):
        self.p.send_signal(signal.SIGTERM); self.p.wait(10); [pathlib.Path(f).unlink(missing_ok=True) for f in (self.sock, self.sock + ".lock")]
phs = [Ph(os.path.abspath(b)) for b in sys.argv[2:]]
try:
    time.sleep(4)
    for i in range(int(sys.argv[1])):
        for p in random.sample(phs, len(phs)): p.wheel.append(p.time(b"\x1b[<64;20;20M"))
    for p in phs: p.time(b"q")                 # live again
    for i in range(int(sys.argv[1])):
        for p in random.sample(phs, len(phs)): p.echo.append(p.time(b"x"))
finally:
    for p in phs: p.close()
q = lambda v, f: sorted(v)[int(len(v) * f)]
for p in phs: print(f"{p.name:14} wheel: low {q(p.wheel, .1):.3f} median {st.median(p.wheel):.3f} p90 {q(p.wheel, .9):.3f} ms    echo: low {q(p.echo, .1):.3f} median {st.median(p.echo):.3f} ms")
