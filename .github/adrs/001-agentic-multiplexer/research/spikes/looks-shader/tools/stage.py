"""Shared by run.py and measure.py: our own daemon, our own Ghostty window, and closing both."""
import base64, json, os, pathlib, signal, socket, struct, subprocess, sys, time
HERE = pathlib.Path(__file__).resolve().parent.parent
ROOT = pathlib.Path(subprocess.check_output(["git", "-C", str(HERE), "rev-parse", "--show-toplevel"], text=True).strip())
TMP = ROOT / "tmp"; TMP.mkdir(exist_ok=True)
PH = TMP / "ph/target/release/ph"
GHOSTTY = "/Applications/Ghostty.app/Contents/MacOS/ghostty"

class Stage:
    def __init__(self, name="show", mode="tick", loop="false", idle=0, tick=8, shaders=None, extra="", window=True, env=None):
        self.sock = os.path.expanduser(f"~/.ph-lk-shader-{name}.sock")
        self.dir = TMP / f"stage-{name}"; self.dir.mkdir(exist_ok=True)
        e = {k: v for k, v in os.environ.items() if k not in ("TMUX", "TMUX_PANE", "PH_FX")}
        e["GHOSTTY_LOG"] = "stderr"
        e.update(PH_SOCK=self.sock, PH_DIR=str(self.dir), PH_DEFAULT_CMD="/bin/sh", LANG="en_US.UTF-8", PH_FX_TICK=str(tick), PH_FX_IDLE=str(idle), **(env or {}))
        if mode != "off": e["PH_FX"] = mode
        self.env = e; self.gh = None; self.wid = None
        for f in ("layout.json", "log.jsonl"): (self.dir / f).unlink(missing_ok=True)
        if os.path.exists(self.sock): os.unlink(self.sock)
        self.daemon = subprocess.Popen([str(PH), "daemon", self.sock, str(self.dir / "layout.json"), str(self.dir / "log.jsonl")], env=e, stderr=open(self.dir / "daemon.err", "w"))
        for _ in range(200):
            if os.path.exists(self.sock): break
            time.sleep(0.01)
        self.cfg = self.dir / "ghostty.config"
        text = (HERE / "ghostty.config").read_text().replace("@HERE@", str(HERE))
        if shaders is not None:
            text = "\n".join(l for l in text.splitlines() if not l.startswith("custom-shader")) + "\n" + "".join(f"custom-shader = {s}\n" for s in shaders)
        self.cfg.write_text(text + f"custom-shader-animation = {loop}\n{extra}\n")
        if window: self.open_window()

    def open_window(self, cmd=None):
        # Stock Ghostty 1.4 brings itself to the front for every new window (TerminalController.newWindow
        # calls NSApp.activate), and started with `open -g` it makes no window at all. So a window here
        # always takes the focus, and only a person at a terminal may ask for one, never an agent.
        if not sys.stdin.isatty():
            self.close(); sys.exit("this opens a Ghostty window that takes the focus: run it yourself from a terminal")
        self.log = open(self.dir / "ghostty.log", "w")
        self.proc = subprocess.Popen([GHOSTTY, "--config-default-files=false", f"--config-file={self.cfg}", "-e", *(cmd or [str(PH), "attach"])], env=self.env, stdout=self.log, stderr=self.log, cwd=str(TMP))
        self.gh = self.proc.pid
        for _ in range(80):
            time.sleep(0.1)
            out = subprocess.run([str(tool("winid")), str(self.gh)], capture_output=True, text=True).stdout.split("\n")[0].split()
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

    def agent(self, op="newtab", kind="builder", folder="api", **k):
        d = self.dir / folder; d.mkdir(exist_ok=True); exe = TMP / "bin" / kind
        if not exe.exists():
            exe.parent.mkdir(exist_ok=True)
            subprocess.run(["cc", "-O1", "-w", str(HERE / "tools/agent.c"), "-o", str(exe)], check=True)
        return self.do(op, argv=[str(exe)], cwd=str(d), **k)["text"]

    def state(self, pane, st, msg=""):
        self.do("send", pane=pane, data=(st + (" " + base64.b64encode(msg.encode()).decode() if msg else "")) + "\n")

    def scene(self):
        """The screen every showpiece starts from: 4 tabs, 3 panes in the first."""
        a = self.agent(kind="builder", folder="api")
        for p in ("p1",): self.do("kill", pane=p) if a != p else None
        b = self.agent("split", "reviewer", "api", pane=a); c = self.agent("split", "shell", "api", pane=b, data="v")
        d = self.agent(kind="reviewer", folder="docs"); e = self.agent(kind="shell", folder="deploy"); f = self.agent(kind="builder", folder="notes")
        self.do("focus", pane=a)
        self.do("input", data="\x1b[I")      # our window is behind yours; draw it as if it had the focus
        return a, b, c, d, e, f

    def shot(self, out): subprocess.run(["screencapture", "-x", "-o", "-l", self.wid, str(out)], check=True)

    def record(self, secs, name, *times_only):
        d = self.dir / f"cap-{name}"; subprocess.run(["rm", "-rf", str(d)])
        return subprocess.Popen([str(tool("wincap")), self.wid, str(secs), str(d), *times_only], stdout=subprocess.DEVNULL), d

    def record_end(self, proc, d, out):
        """Stop a recording and make an mp4 with the real time between frames."""
        proc.send_signal(signal.SIGINT); proc.wait(20)
        ts = [float(x) for x in (d / "times.txt").read_text().split()]; fs = sorted(d.glob("*.jpg"))
        lst = d / "list.txt"
        lst.write_text("".join(f"file '{f}'\nduration {max(b - a, 0.001):.4f}\n" for f, a, b in zip(fs, ts, ts[1:] + [ts[-1] + 0.5])))
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", str(lst), "-vf", "fps=60,scale=1280:-2:flags=lanczos", "-c:v", "libx264", "-crf", "23", "-preset", "slow", "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(out)], check=True)
        return ts

    def close(self):
        if self.gh:
            self.proc.terminate()
            try: self.proc.wait(5)
            except subprocess.TimeoutExpired: self.proc.kill()
        self.daemon.send_signal(signal.SIGTERM)
        try: self.daemon.wait(5)
        except subprocess.TimeoutExpired: self.daemon.kill()
        if os.path.exists(self.sock): os.unlink(self.sock)

def tool(name):
    b = TMP / name
    if not b.exists(): subprocess.run(["swiftc", "-O", str(HERE / f"tools/{name}.swift"), "-o", str(b)], check=True)
    return b
