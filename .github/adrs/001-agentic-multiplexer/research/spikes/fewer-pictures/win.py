#!/usr/bin/env python3
"""What each state costs in a real Ghostty: the GPU time and the CPU of one small window of ours, in the background.
  win.py SECONDS ROUNDS NAME=PH=SHADER.glsl[,SETTING=VALUE...] ...

Every NAME is a build of ph with the shader file that belongs to it, and settings for `ph look`. Each has a daemon and
panes of its own; the one window goes from one to the next (its config is read again with SIGUSR2, and the client in it
is started anew), ROUNDS times in turns, since a share of the GPU is no steady unit: compare rows of one run only. A row counts only if a part of our window could
be seen all the time (seen.swift): Ghostty draws nothing in one that is covered. It waits for that, at most 25 minutes in all.
States: rest, idle (the fake clock two minutes on), work (two agents), ask (the 6 s after a question), and idlework
(idle with those two at work and one blocked). Nothing is activated and no Apple event is sent. All is stopped by pid."""
import base64, fcntl, json, os, pathlib, pty, re, select, signal, statistics as st, subprocess, sys, termios, threading, time, tty, zlib
HERE = pathlib.Path(__file__).resolve()
ROOT = HERE.parents[6]; TMP = ROOT / "tmp/pf-win"; FAKE = ROOT / "target/tools/release/phfake"
ENV = {k: v for k, v in os.environ.items() if not k.startswith(("PH_", "TMUX"))}

def client():
    """In the window: run the client that `now.json` names, say that it has the focus, and count what ph writes."""
    fcntl_size = lambda fd: fcntl.ioctl(fd, termios.TIOCSWINSZ, fcntl.ioctl(0, termios.TIOCGWINSZ, bytes(8)))
    tty.setraw(0); end = time.time() + 1800; log = open(TMP / "sent.log", "a", buffering=1)
    while time.time() < end:
        want = (TMP / "now.json").read_text(); j = json.loads(want)
        if not j: return
        pid, fd = pty.fork()
        if pid == 0: os.execve(j["ph"], [j["ph"], "attach"], {**ENV, **j["env"], "TERM": "xterm-ghostty"})
        fcntl_size(fd); told = False; check = 0
        while time.time() < end:
            if time.time() > check:
                check = time.time() + 0.2
                if (TMP / "now.json").read_text() != want: break
            for f in select.select([0, fd], [], [], 0.2)[0]:
                try: b = os.read(f, 1 << 16)
                except OSError: b = b""
                if not b: break
                if f == 0: os.write(fd, b.replace(b"\x1b[I", b"").replace(b"\x1b[O", b""))
                else:
                    os.write(1, b); log.write(f"{time.time():.4f}\n")
                    if not told and b"\x1b[?1004h" in b: os.write(fd, b"\x1b[I"); told = True
        os.kill(pid, signal.SIGTERM); t = time.time()
        while time.time() < t + 2:                                     # what it says as it leaves belongs to the window too
            if not select.select([fd], [], [], 0.2)[0]: break
            try: os.write(1, os.read(fd, 1 << 16))
            except OSError: break
        os.waitpid(pid, 0); os.close(fd)

def gpu(pid):
    out = subprocess.run(["ioreg", "-r", "-d", "1", "-w", "0", "-c", "AGXDeviceUserClient"], capture_output=True, text=True, timeout=20).stdout
    return sum(int(n) for b in out.split("+-o ") if f'"pid {pid},' in b for n in re.findall(r'"accumulatedGPUTime"=(\d+)', b)) / 1e9
def cpu(pid):
    t = subprocess.run(["ps", "-p", str(pid), "-o", "cputime="], capture_output=True, text=True).stdout.strip().split(":")
    return sum(float(x) * 60 ** i for i, x in enumerate(reversed(t)))

class Build:
    def __init__(self, arg):
        self.name, rest = arg.split("=", 1); self.ph, rest = rest.split("=", 1); glsl, *look = rest.split(",")
        self.ph = os.path.abspath(self.ph); self.dir = TMP / self.name; self.dir.mkdir(parents=True, exist_ok=True); self.minute = 0
        for f in self.dir.iterdir(): f.is_file() and f.unlink()
        self.sock = os.path.expanduser(f"~/.ph-pf-win-{os.getpid()}-{self.name}.sock")
        text = pathlib.Path(glsl).read_bytes(); self.id = "%08x" % zlib.crc32(text)
        (self.dir / "a.glsl").write_bytes(text); (self.dir / "b.glsl").write_bytes(text.replace(b"#define PART 1", b"#define PART 2", 1))
        (self.dir / "power").write_text("mains"); self.later()
        self.p = subprocess.Popen([self.ph, "daemon", self.sock, self.dir / "layout.json"], env={**ENV, "PH_DEFAULT_CMD": f"{FAKE} sh", "PH_POWER_FILE": str(self.dir / "power"), "PH_NOW_FILE": str(self.dir / "now"), "PH_NOTIFY_DRY": str(self.dir / "banners"), "PH_AWAKE_DRY": str(self.dir / "awake")}, cwd=self.dir, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        end = time.time() + 10
        while not os.path.exists(self.sock) and time.time() < end: time.sleep(0.02)
        self.agent("newtab", "a")
        for n, of, how in (("b", "a", "h"), ("c", "b", "h"), ("d", "a", "v"), ("e", "b", "v"), ("f", "c", "v")): self.agent("split", n, pane=of, data=how)
        for n in ("t2", "t3"): self.agent("newtab", n)
        self.do("focus", pane="a"); self.do("look", text=" ".join(["sidebar=on", *look]))
        for p in "abcdef":
            for t in ("cargo build --release", "make test: 184 passed, 0 failed", "git status"): self.say(p, t)
    def later(self): self.minute += 2; (self.dir / "now").write_text(f"2026-12-26 {9 + self.minute // 60:02}:{self.minute % 60:02}")
    def do(self, op, **k):
        if "data" in k: k["data"] = base64.b64encode(k["data"].encode()).decode()
        r = json.loads(subprocess.run([self.ph, "do", self.sock, json.dumps({"op": op, **k})], capture_output=True, text=True, env=ENV, timeout=10).stdout)
        if not r["ok"]: raise SystemExit(f"{self.name} {op} {k}: {r['err']}")
    def agent(self, op, name, **k): self.do(op, name=name, argv=[str(FAKE), "agent"], cwd=str(self.dir), **k)
    def say(self, pane, what): self.do("send", pane=pane, data=what + "\r")
    def act(self): self.do("focus", pane="d"); self.do("focus", pane="a")       # a moved focus is an act of his
    def show(self, pid):
        lines = ["window-save-state = always", "quit-after-last-window-closed = true", "confirm-close-surface = false", "auto-update = off", "font-size = 13", "macos-titlebar-style = hidden", "window-width = 110", "window-height = 34",
                 "window-position-x = 40", "window-position-y = 500", "cursor-style-blink = false", "custom-shader-animation = false", f"command = direct:{sys.executable} -B {HERE} client", f"custom-shader = {self.dir / 'a.glsl'}", f"custom-shader = {self.dir / 'b.glsl'}"]
        (TMP / "ghostty.cfg").write_text("\n".join(lines) + "\n")
        (TMP / "now.json").write_text(json.dumps({"ph": self.ph, "env": {"PH_SOCK": self.sock, "PH_DIR": str(self.dir), "PH_SHADER": self.id}}))
        if pid: os.kill(pid, signal.SIGUSR2)
    def close(self):
        self.p.send_signal(signal.SIGTERM)
        try: self.p.wait(10)
        except subprocess.TimeoutExpired: self.p.kill()
        for f in (self.sock, self.sock + ".lock"): pathlib.Path(f).unlink(missing_ok=True)

def main():
    secs, rounds = float(sys.argv[1]), int(sys.argv[2]); TMP.mkdir(parents=True, exist_ok=True); (TMP / "sent.log").write_text("")
    builds, pid, rows, done = [], None, {}, threading.Event()
    try:
        for a in sys.argv[3:]: b = Build.__new__(Build); builds.append(b); b.__init__(a)      # one that fails half way is stopped too
        builds[0].show(None); (TMP / "room").mkdir(exist_ok=True)
        cfg = TMP / "ghostty.cfg"
        subprocess.run(["open", "-g", "-n", "-a", "Ghostty", str(TMP / "room"), "--args", "--config-default-files=false", f"--config-file={cfg}"], env=ENV, timeout=20)
        end = time.time() + 15
        while time.time() < end and not pid:
            out = subprocess.run(["pgrep", "-f", f"MacOS/ghostty.*{cfg}"], capture_output=True, text=True).stdout.split(); pid = int(out[0]) if out else None; time.sleep(0.2)
        if not pid: raise SystemExit("no window")
        print("ghostty pid", pid, flush=True); front = [0, 0]
        def watch():                                                   # only whether our window is in front, never which app is
            while not done.is_set():
                out = subprocess.run("lsappinfo info -only pid $(lsappinfo front)", shell=True, capture_output=True, text=True).stdout
                front[0] += 1; front[1] += re.search(r"\b%d\b" % pid, out) is not None; done.wait(1)
        threading.Thread(target=watch, daemon=True).start(); time.sleep(4)
        seen = lambda: int(subprocess.run([ROOT / "tmp/seen", str(pid)], capture_output=True, text=True).stdout or 0)
        until, skipped, waited = time.time() + 1500, [], 0
        def measure(b, state, secs):
            t0, g0, c0, least = time.time(), gpu(pid), cpu(pid), 100
            while (left := t0 + secs - time.time()) > 0: least = min(least, seen()); time.sleep(min(0.4, left))
            t1, g1, c1 = time.time(), gpu(pid), cpu(pid)
            n = sum(t0 <= float(l) < t1 for l in (TMP / "sent.log").read_text().split())
            if least == 0: skipped.append(state); return
            rows.setdefault((state, b.name), []).append((n / (t1 - t0), (g1 - g0) / (t1 - t0) * 100, (c1 - c0) / (t1 - t0) * 100))
        for r in range(rounds):
            for b in builds if r % 2 == 0 else builds[::-1]:
                t = time.time()
                while not seen() and time.time() < until: time.sleep(2)
                waited += time.time() - t
                if time.time() > until: break
                b.show(pid); time.sleep(3.5); b.act(); time.sleep(1); measure(b, "rest", secs)
                b.later(); time.sleep(2.5); measure(b, "idle", secs)
                b.act(); b.say("b", "work"); b.say("e", "work"); time.sleep(1); measure(b, "work", secs)
                b.say("b", "finish"); b.say("e", "finish"); time.sleep(2); b.act(); b.say("c", "ask"); measure(b, "ask", 6)
                b.say("b", "work"); b.say("e", "work"); time.sleep(1); b.later(); time.sleep(2.5); measure(b, "idlework", secs)
                for p in "bce": b.say(p, "y" if p == "c" else "finish")
                time.sleep(0.5); b.say("c", "finish"); time.sleep(0.5)
        print(f"{'state':10}{'build':12}{'pictures/s':>11}{'GPU %':>8}{'ms each':>9}{'Ghostty CPU %':>15}   GPU % of each round")
        for (state, name), v in sorted(rows.items(), key=lambda x: ["rest", "idle", "work", "ask", "idlework"].index(x[0][0])):
            n, g, c = (st.mean(x[i] for x in v) for i in range(3)); print(f"{state:10}{name:12}{n:11.1f}{g:8.2f}{(g * 10 / n if n > 1 else float('nan')):9.2f}{c:15.1f}   {' '.join(f'{x[1]:.1f}' for x in v)}")
        print(f"waited {waited:.0f} s to be seen; {len(skipped)} rows left out because it was covered"); done.set(); print(f"our window was in front in {front[1]} of {front[0]} samples, one a second")
    finally:
        (TMP / "now.json").write_text("null"); time.sleep(0.5)
        if pid:
            try: os.kill(pid, signal.SIGTERM)
            except ProcessLookupError: pass
        for b in builds: b.close()
        print("stopped: ghostty", pid, "daemons", [b.p.pid for b in builds])
if __name__ == "__main__": client() if sys.argv[1:] == ["client"] else main()
