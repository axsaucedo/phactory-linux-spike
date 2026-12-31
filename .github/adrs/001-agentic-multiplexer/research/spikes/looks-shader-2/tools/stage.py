"""Shared by run.py, preview.py and measure.py: our own daemon, our own Ghostty window, and closing both."""
import base64, json, os, pathlib, select, signal, socket, struct, subprocess, sys, time
HERE = pathlib.Path(__file__).resolve().parent.parent
ROOT = pathlib.Path(subprocess.check_output(["git", "-C", str(HERE), "rev-parse", "--show-toplevel"], text=True).strip())
TMP = ROOT / "tmp"; TMP.mkdir(exist_ok=True)
PH = TMP / "ph/target/release/ph"

class Stage:
    def __init__(self, name="show", look="0", shaders=None, extra="", window=True, loop=None):
        self.sock = os.path.expanduser(f"~/.ph-lk-shader2-{name}.sock")
        self.dir = TMP / f"stage-{name}"; self.dir.mkdir(exist_ok=True)
        e = {k: v for k, v in os.environ.items() if k not in ("TMUX", "TMUX_PANE") and not k.startswith("PH_")}
        e.update(PH_SOCK=self.sock, PH_DIR=str(self.dir), PH_DEFAULT_CMD="/bin/sh", LANG="en_US.UTF-8", PH_LOOK=look)
        self.env = e; self.gh = None; self.wid = None
        for f in ("layout.json", "log.jsonl"): (self.dir / f).unlink(missing_ok=True)
        if os.path.exists(self.sock): os.unlink(self.sock)
        self.daemon = subprocess.Popen([str(PH), "daemon", self.sock, str(self.dir / "layout.json"), str(self.dir / "log.jsonl")], env=e, stderr=open(self.dir / "daemon.err", "w"))
        for _ in range(2000):   # the machine may be busy
            if os.path.exists(self.sock): break
            time.sleep(0.01)
        self.cfg = self.dir / "ghostty.config"
        text = (HERE / "ghostty.config").read_text().replace("@HERE@", str(HERE))
        if shaders is not None:
            text = "\n".join(l for l in text.splitlines() if not l.startswith("custom-shader =")) + "\n" + "".join(f"custom-shader = {s}\n" for s in shaders)
        if loop: text += f"custom-shader-animation = {loop}\n"
        self.cfg.write_text(text + extra + "\n")
        if window: self.open_window()

    def open_window(self, cmd=None):
        # Asked in the background to open a folder, Ghostty makes a window at once and leaves the owner's
        # app in front (found by the looks-cells spike). Started on its binary it takes the focus.
        run = self.dir / "cmd.sh"; env = {k: self.env[k] for k in self.env if k.startswith("PH_") or k in ("LANG", "HOME", "PATH")}
        run.write_text("".join(f"export {k}={v!r}\n" for k, v in env.items()) + "exec " + " ".join(f"{a!r}" for a in (cmd or [str(PH), "attach"])) + "\n")
        cfg = self.dir / "window.config"; cfg.write_text(self.cfg.read_text() + f"command = direct:/bin/bash {run}\n")
        (TMP / "room").mkdir(exist_ok=True)
        subprocess.run(["open", "-g", "-n", "-a", "Ghostty", str(TMP / "room"), "--args", "--config-default-files=false", f"--config-file={cfg}"], check=True)
        for _ in range(100):
            time.sleep(0.1)
            pid = subprocess.run(["pgrep", "-f", f"MacOS/ghostty.*{cfg}"], capture_output=True, text=True).stdout.split()
            if not pid: continue
            self.gh = int(pid[0])
            out = subprocess.run([str(tool("winid")), pid[0]], capture_output=True, text=True).stdout.split("\n")[0].split()
            if out: self.wid = out[0]; self.bounds = out[1:5]; break
        time.sleep(1.0)

    def do(self, op, **k):
        s = socket.socket(socket.AF_UNIX); s.connect(self.sock)
        if "data" in k and isinstance(k["data"], str): k["data"] = base64.b64encode(k["data"].encode()).decode()
        b = json.dumps({"op": op, "v": 2, **k}).encode()
        s.sendall(b"J" + struct.pack(">I", len(b)) + b)
        out = b""
        while True:
            c = s.recv(65536)
            if not c: break
            out += c
        s.close()
        r = json.loads(out[5:] or b"{}")
        if not r.get("ok"): print("!!", op, k, r)
        return r

    def fx(self, knobs): return self.do("fx", data=knobs)

    def agent(self, op="newtab", kind="builder", folder="api", **k):
        d = self.dir / folder; d.mkdir(exist_ok=True); exe = TMP / "bin" / kind
        if not exe.exists():
            exe.parent.mkdir(exist_ok=True)
            subprocess.run(["cc", "-O1", "-w", str(HERE / "tools/agent.c"), "-o", str(exe)], check=True)
        return self.do(op, argv=[str(exe)], cwd=str(d), **k)["text"]

    def state(self, pane, st, msg=""):
        self.do("send", pane=pane, data=(st + (" " + base64.b64encode(msg.encode()).decode() if msg else "")) + "\n")

    def awake(self): self.do("input", data="\x1b[I")   # our window is behind yours; draw it as if it had the focus

    def scene(self):
        """The screen every clip starts from: 6 tabs; 6 panes in the first, where 3 work, 1 is blocked,
        1 is done and unseen, 1 is idle. Another tab is blocked, one is done, one works."""
        a = self.agent(kind="builder", folder="api")
        if a != "p1": self.do("kill", pane="p1")   # the shell a client's attach opened
        k = dict(folder="api")
        b = self.agent("split", "reviewer", pane=a, **k); c = self.agent("split", "tester", pane=b, **k)
        d = self.agent("split", "builder", pane=a, data="v", **k); e = self.agent("split", "shell", pane=b, data="v", **k); f = self.agent("split", "builder", pane=c, data="v", **k)
        self.do("resize-pane", pane=a, data="L", a=20)
        tabs = [self.agent(kind=x, folder=y) for x, y in (("reviewer", "docs"), ("builder", "deploy"), ("tester", "web"), ("builder", "infra"), ("shell", "notes"))]
        self.do("focus", pane=a); self.awake()
        self.p, self.t = [a, b, c, d, e, f], tabs
        return self

    def states(self):
        a, b, c, d, e, f = self.p; docs, deploy, web, infra, notes = self.t
        for p in (b, c, d, web): self.state(p, "working")
        self.state(a, "idle"); self.state(infra, "idle"); self.state(f, "working"); self.state(docs, "working"); self.state(notes, "idle"); time.sleep(0.3)
        self.state(d, "idle"); self.state(d, "working"); self.state(e, "blocked", "run make release?"); self.state(deploy, "blocked", "deploy to staging?"); self.state(f, "done"); self.state(docs, "done")

    def shot(self, out):
        for _ in range(4):      # screencapture hangs now and then when the machine is very busy
            try: return subprocess.run(["screencapture", "-x", "-o", "-l", self.wid, str(out)], check=True, timeout=15)
            except subprocess.TimeoutExpired: print("screencapture hung, again", flush=True)

    def record(self, secs, name, *times_only):
        d = self.dir / f"cap-{name}"; subprocess.run(["rm", "-rf", str(d)])
        return subprocess.Popen([str(tool("wincap")), self.wid, str(secs), str(d), *times_only], stdout=subprocess.DEVNULL), d

    def record_end(self, proc, d, out, crf=28, crop=""):
        """Stop a recording and make an mp4 with the real time between frames."""
        proc.send_signal(signal.SIGINT); proc.wait(20)
        ts = [float(x) for x in (d / "times.txt").read_text().split()]; fs = sorted(d.glob("*.jpg"))
        lst = d / "list.txt"
        lst.write_text("".join(f"file '{f}'\nduration {max(b - a, 0.001):.4f}\n" for f, a, b in zip(fs, ts, ts[1:] + [ts[-1] + 0.5])))
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", str(lst), "-vf", f"{crop}fps=60,scale='min(1440,iw)':-2:flags=lanczos", "-c:v", "libx264", "-crf", str(crf), "-preset", "slow", "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(out)], check=True)
        subprocess.run(["rm", "-rf", str(d)])
        return ts

    def close(self):
        if self.gh:
            try: os.kill(self.gh, signal.SIGTERM)
            except ProcessLookupError: pass
        self.daemon.send_signal(signal.SIGTERM)
        try: self.daemon.wait(5)
        except subprocess.TimeoutExpired: self.daemon.kill()
        if os.path.exists(self.sock): os.unlink(self.sock)

class Client:
    """A whole-screen client without a terminal: what ph attach reads, timed."""
    def __init__(self, s, cols=120, rows=32, rcv=None, cell=(16, 33)):
        self.c = socket.socket(socket.AF_UNIX)
        if rcv: self.c.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, rcv)
        self.c.connect(s.sock); self.buf = b""; self.total = 0
        self.send(b"J", json.dumps({"op": "ui", "v": 2, "cols": cols, "rows": rows, "facts": {"fg": "bbbbbb", "bg": "000000", "cell_w": cell[0], "cell_h": cell[1]}}).encode())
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

def tool(name):
    b = TMP / name
    if not b.exists(): subprocess.run(["swiftc", "-O", str(HERE / f"tools/{name}.swift"), "-o", str(b)], check=True)
    return b
