#!/usr/bin/env python3
"""One Ghostty window of ours at a large size, behind the other windows, with play.py in it; and what it costs.
A watcher writes the name of the app in front to tmp/front.log every second for as long as the window is open."""
import json, os, pathlib, re, subprocess, sys, threading, time
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parents[5]; TMP = ROOT / "tmp"; PLAY = TMP / "play"
def front():
    a = subprocess.run("lsappinfo info $(lsappinfo front)", shell=True, capture_output=True, text=True, timeout=5).stdout
    return " ".join([m[1] for m in [re.match(r'"([^"]*)"', a)] if m] + re.findall(r"pid = (\d+)", a)[:1]) or "nothing"
def gpu(pids):
    out = subprocess.run(["ioreg", "-r", "-c", "AGXDeviceUserClient", "-l", "-w0"], capture_output=True, text=True, timeout=10).stdout
    return {p: sum(int(x) for b in out.split("+-o ")[1:] if f'"pid {p},' in b for x in re.findall(r'"accumulatedGPUTime"=(\d+)', b)) / 1e9 for p in pids}
def cpu(pid):
    p = subprocess.run(["ps", "-o", "cputime=", "-p", str(pid)], capture_output=True, text=True).stdout.strip().split(":")
    return sum(float(x) * 60 ** i for i, x in enumerate(reversed(p)))
class Window:
    def __init__(self, shaders=(), extra="", command=None):
        PLAY.mkdir(exist_ok=True); (TMP / "room").mkdir(exist_ok=True); self.ctl("still"); self.cfg = TMP / f"win-{os.getpid()}.conf"; self.extra = extra
        self.command = command or f"{sys.executable} -B {HERE / 'play.py'} {PLAY}"; self.write(shaders); self.on = True; self.log = open(TMP / "front.log", "a")
        self.before = front(); self.log.write(f"# window {time.strftime('%H:%M:%S')}, in front before: {self.before}\n"); self.watch = threading.Thread(target=self.watcher, daemon=True); self.watch.start()
        env = {k: v for k, v in os.environ.items() if not k.startswith(("PH_", "TMUX"))}
        subprocess.run(["open", "-g", "-n", "-a", "Ghostty", str(TMP / "room"), "--args", "--config-default-files=false", f"--config-file={self.cfg}"], check=True, env=env)
        for _ in range(100):
            p = subprocess.run(["pgrep", "-f", f"MacOS/ghostty.*{self.cfg}"], capture_output=True, text=True).stdout.split()
            if p: break
            time.sleep(0.1)
        self.pid = int(p[0]); self.log.write(f"# ours is pid {self.pid}\n"); time.sleep(3)
        self.wsrv = int(subprocess.run(["pgrep", "-x", "WindowServer"], capture_output=True, text=True).stdout.split()[0])
    def watcher(self):
        while self.on:
            try: self.log.write(time.strftime("%H:%M:%S ") + front() + "\n"); self.log.flush()
            except Exception as e: self.log.write(f"{e}\n")
            time.sleep(1)
    def write(self, shaders):
        self.cfg.write_text("\n".join(["font-family = MesloLGS NF", "font-feature = -dlig", "font-size = 13", "adjust-underline-position = 8", "macos-titlebar-style = hidden", "window-width = 169", "window-height = 52", 
            "window-padding-balance = true", "window-padding-color = extend", "window-padding-x = 0", "window-padding-y = 0", "window-theme = dark", "window-save-state = always", "shell-integration = none", "confirm-close-surface = false", "auto-update = off", "quit-after-last-window-closed = true",
            "custom-shader-animation = false"] + [f"custom-shader = {pathlib.Path(s).resolve()}" for s in shaders] + [self.extra, f"command = direct:{self.command}"]) + "\n")
    def shaders(self, s): self.write(s); os.kill(self.pid, 31); time.sleep(1.6)      # SIGUSR2: read the config again
    def ctl(self, s): (PLAY / "ctl").write_text(s)
    def cost(self, name, secs=4):
        time.sleep(0.6); P = [self.pid, self.wsrv]; w = subprocess.Popen([TMP / "power", str(secs)], stdout=subprocess.PIPE, text=True)
        a, c, t = gpu(P), cpu(self.pid), time.time(); time.sleep(secs); b, c2, t2 = gpu(P), cpu(self.pid), time.time(); s = t2 - t
        r = dict(name=name, cpu=round(100 * (c2 - c) / s, 1), gpu=round(100 * (b[P[0]] - a[P[0]]) / s, 2), wsrv=round(100 * (b[P[1]] - a[P[1]]) / s, 2), power=w.communicate(timeout=20)[0].strip())
        with open(HERE / "cost.jsonl", "a") as f: f.write(json.dumps({"at": time.strftime("%H:%M:%S"), **r}) + "\n")
        print(f"{name:44s} cpu {r['cpu']:5.1f}%  gpu {r['gpu']:6.2f}%  WindowServer {r['wsrv']:6.2f}%  {r['power']}", flush=True); return r
    def shot(self, path):
        w = [l.split() for l in subprocess.run([TMP / "winid", str(self.pid)], capture_output=True, text=True).stdout.splitlines()]
        if w: subprocess.run(["screencapture", "-x", "-o", "-l", w[0][0], str(path)], check=True, timeout=10)
        return w
    def close(self):
        self.ctl("quit"); time.sleep(1.5)
        try: os.kill(self.pid, 15)
        except ProcessLookupError: pass
        for _ in range(50):
            if subprocess.run(["kill", "-0", str(self.pid)], capture_output=True).returncode: break
            time.sleep(0.1)
        time.sleep(1.5); self.on = False; self.watch.join(5); self.log.write(f"# closed {time.strftime('%H:%M:%S')}\n"); self.log.close(); self.cfg.unlink(missing_ok=True)
