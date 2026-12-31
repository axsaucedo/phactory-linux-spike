"""A Ghostty of our own with a config of its own, on our daemon. It opens behind what he does
and takes no focus; front=True only when he starts it himself."""
import re, signal, subprocess, threading, zlib
from bench import *
YOURS = [pathlib.Path(f) for f in os.environ.get("SHADERS", "").split(":") if f]      # other shaders to run under ours
CHROME = PHSRC / "shader/phactory.glsl"; GROUNDS = ["wall", "plain", "busy"]
def tool(name):
    b = TMP / name
    if not b.exists(): subprocess.run(["swiftc", "-O", str(HERE.parent / f"looks-shader-2/tools/{name}.swift"), "-o", str(b)], check=True)
    return b
def front(): return " ".join(re.findall(r'^"[^"]*"|pid = \d+', subprocess.run("lsappinfo info $(lsappinfo front)", shell=True, capture_output=True, text=True).stdout, re.M)[:2])
class Watch:                                  # which app was in front, all along
    def __init__(self): self.seen = [front()]; self.on = True; self.t = threading.Thread(target=self.run, daemon=True); self.t.start()
    def run(self):
        while self.on:
            if (f := front()) != self.seen[-1]: self.seen.append(f)
            time.sleep(0.2)
    def end(self): self.on = False; self.t.join(); print("in front:", " -> ".join(self.seen), flush=True)
class Window:
    def __init__(self, d, ground="wall", yours=False, front=False, size=(169, 51)):
        self.dir = TMP / "window"; self.dir.mkdir(exist_ok=True); (TMP / "room").mkdir(exist_ok=True); self.cfg = self.dir / f"config-{os.getpid()}"; self.size, self.ground, self.yours = size, ground, yours
        env = {"PH_SOCK": d.sock, "PH_DIR": str(self.dir), "PH_SHADER": f"{zlib.crc32(CHROME.read_bytes()):08x}", "PH_DEFAULT_CMD": "/bin/sh", "LANG": "en_US.UTF-8", "HOME": os.environ["HOME"], "PATH": os.environ["PATH"]}
        (self.dir / "cmd.sh").write_text("".join(f"export {k}='{v}'\n" for k, v in env.items()) + f"exec '{sc.PH}' attach\n"); self.write()
        subprocess.run(["open", *([] if front else ["-g"]), "-n", "-a", "Ghostty", str(TMP / "room"), "--args", "--config-default-files=false", f"--config-file={self.cfg}"], check=True)
        self.pid = self.id = None
        for _ in range(100):
            time.sleep(0.1); pid = subprocess.run(["pgrep", "-f", f"MacOS/ghostty.*{self.cfg}"], capture_output=True, text=True).stdout.split()
            if not pid: continue
            self.pid = int(pid[0]); out = [l.split() for l in subprocess.run([tool("winid"), pid[0]], capture_output=True, text=True).stdout.splitlines()]
            if out: self.id = out[0][0]; break
        time.sleep(1.0)
    def write(self):
        if self.ground == "busy" and not (TMP / "busy.png").exists(): busy().save(TMP / "busy.png")
        back = {"wall": f"background-image = {WALL}\nbackground-image-opacity = 0.14", "busy": f"background-image = {TMP / 'busy.png'}\nbackground-image-opacity = 0.14", "plain": "background-image ="}[self.ground]
        self.cfg.write_text(f"""font-size = 13
background = #000000
foreground = #bbbbbb
{back}
window-save-state = never
quit-after-last-window-closed = true
confirm-close-surface = false
auto-update = off
macos-titlebar-style = hidden
window-padding-x = 0
window-padding-y = 0
window-padding-balance = true
cursor-style-blink = false
shell-integration = none
window-width = {self.size[0]}
window-height = {self.size[1]}
window-position-x = 0
window-position-y = 0
custom-shader-animation = {'always' if self.yours else 'false'}
command = direct:/bin/bash {self.dir}/cmd.sh
""" + "".join(f"custom-shader = {s}\n" for s in ([y for y in YOURS if y.exists()] if self.yours else []) + [CHROME]))
    def change(self, **k): self.__dict__.update(k); self.write(); os.kill(self.pid, signal.SIGUSR2)      # Ghostty reads its config again, on ours only
    def alive(self): return subprocess.run(["kill", "-0", str(self.pid)], capture_output=True).returncode == 0
    def shot(self, out): subprocess.run(["screencapture", "-x", "-o", "-l", self.id, str(out)], check=True, timeout=20)
    def close(self):
        if self.pid and self.alive(): os.kill(self.pid, signal.SIGTERM)
        self.cfg.unlink(missing_ok=True)
def awake(d): d.do("input", data="\x1b[I")    # our window is behind his: draw it as if it had the focus
