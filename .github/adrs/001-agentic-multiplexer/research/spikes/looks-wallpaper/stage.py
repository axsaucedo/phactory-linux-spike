"""Shared by play.py, preview.py and measure.py: a daemon of our own with agents that do nothing, and what they say."""
import importlib.util, json, os, pathlib, subprocess, sys
HERE = pathlib.Path(__file__).resolve().parent
ROOT = pathlib.Path(subprocess.check_output(["git", "-C", str(HERE), "rev-parse", "--show-toplevel"], text=True).strip())
TMP = ROOT / "tmp/wallpaper"; TMP.mkdir(parents=True, exist_ok=True)
os.environ.setdefault("PH_SHADER_SOCK", "~/.ph-w3")
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(1, str(HERE))
import bright
import shadercheck as sc                      # its daemon, its headless client, its small terminal
_s = importlib.util.spec_from_file_location("make_shader", HERE / "make-shader.py"); make = importlib.util.module_from_spec(_s); _s.loader.exec_module(make)
if (eased := TMP / "ph-src/target/release/ph").exists(): sc.PH = eased      # ph with fx.patch (play.sh builds it): it eases the levels of the light
CHROME = eased.parents[2] / "shader/phactory.glsl" if eased.exists() else ROOT / "shader/phactory.glsl"      # the one that goes with that ph
PICTURE = pathlib.Path(os.environ.get("WP_PICTURE", "wallpaper.png")).expanduser().resolve()
REGIONS = pathlib.Path(os.environ.get("WP_REGIONS", HERE / "regions-dj.txt"))

def shader(knobs):
    """The shader for these knobs: iter=1 is the first iteration, round=1 to 3 the second, and without either the third."""
    k = dict(knobs); first = k.pop("iter", 2) == 1
    return make.build(REGIONS, **{a: b for a, b in k.items() if a in make.KNOBS}) if first else bright.build(PICTURE, **{"marks": int("WP_PICTURE" not in os.environ)}, **{a: b for a, b in k.items() if a in bright.KNOBS or a == "round"})

TALK = """\x1b[1m> move the retry logic out of the client\x1b[0m

\x1b[36m*\x1b[0m I'll look at how the client retries now, then move it.

\x1b[32m*\x1b[0m \x1b[1mRead\x1b[0m(src/client.rs)
  \x1b[90m| 214 lines\x1b[0m
\x1b[32m*\x1b[0m \x1b[1mUpdate\x1b[0m(src/retry.rs)
  \x1b[90m| 31 additions, 4 removals\x1b[0m
   \x1b[90m12\x1b[0m   pub fn next(&mut self) -> Option<Duration> {
   \x1b[90m13\x1b[0m \x1b[31m-     let d = self.base * 2u32.pow(self.n);\x1b[0m
   \x1b[90m13\x1b[0m \x1b[32m+     let d = (self.base * 2u32.pow(self.n)).min(self.cap);\x1b[0m
   \x1b[90m14\x1b[0m \x1b[32m+     self.n += 1;\x1b[0m
   \x1b[90m15\x1b[0m       (self.n <= self.most).then_some(d)
   \x1b[90m16\x1b[0m   }
\x1b[32m*\x1b[0m \x1b[1mBash\x1b[0m(cargo test retry)
  \x1b[90m| running 9 tests\x1b[0m
  \x1b[90m| test result: ok. 9 passed; 0 failed\x1b[0m

The wait between two tries now stops growing at 30 seconds, and the
client asks \x1b[34mretry.rs\x1b[0m for it. Nothing else calls the old function.

"""
def daemon():
    (TMP / "talk.txt").write_text(TALK.replace("\n", "\r\n")); d = sc.Daemon()
    if eased.exists(): d.look("wallpaper=medium")
    return d
def agent(d, op, name, folder="api", lines=99, **k):
    f = d.dir / folder; f.mkdir(exist_ok=True)
    d.do(op, name=name, argv=["/bin/sh", "-c", f"head -n {lines} '{TMP / 'talk.txt'}'; exec '{sc.FAKE}' agent"], cwd=str(f), **k)
def scene(d, panes=3):
    """4 tabs; the first has `panes` panes: a in front, b and c beside it."""
    agent(d, "newtab", "a"); d.do("kill", pane="p1")
    if panes > 1: agent(d, "split", "b", pane="a", data="h")
    if panes > 2: agent(d, "split", "c", pane="b", data="v", lines=9)
    for n, f in (("t2", "docs"), ("t3", "deploy"), ("t4", "web")): agent(d, "newtab", n, f)
    d.do("focus", pane="a")

import signal, time, zlib
YOURS = [pathlib.Path(f) for f in os.environ.get("SHADERS", "").split(":") if f]      # other shaders to run before ours
def tool(name):
    b = TMP / name
    if not b.exists(): subprocess.run(["swiftc", "-O", str(HERE.parent / f"looks-shader-2/tools/{name}.swift"), "-o", str(b)], check=True)
    return b
class Window:
    """A Ghostty of our own with a config of its own and the picture, on our daemon.
    It opens behind what he does and takes no focus (looks-cells/open.sh); front=True when he starts it himself."""
    def __init__(self, d, knobs=None, yours=True, loop="true", front=False, size=(169, 51), at=(0, 0), light=True, chrome=True, command=None):
        self.d, self.dir, self.yours, self.light, self.chrome = d, TMP / "window", yours, light, chrome; self.dir.mkdir(exist_ok=True)
        self.cfg = self.dir / f"config-{os.getpid()}"; self.loop, self.size, self.at = loop, size, at
        env = {"PH_SOCK": d.sock, "PH_DIR": str(self.dir), "PH_SHADER": f"{zlib.crc32(CHROME.read_bytes()):08x}", "PH_DEFAULT_CMD": "/bin/sh", "LANG": "en_US.UTF-8", "HOME": os.environ["HOME"], "PATH": os.environ["PATH"]}
        run = self.dir / "cmd.sh"; run.write_text("".join(f"export {k}='{v}'\n" for k, v in env.items()) + (command or f"exec '{sc.PH}' attach") + "\n")
        self.write(knobs or {}); (TMP / "room").mkdir(exist_ok=True)
        subprocess.run(["open", *([] if front else ["-g"]), "-n", "-a", "Ghostty", str(TMP / "room"), "--args", "--config-default-files=false", f"--config-file={self.cfg}"], check=True)
        self.pid = self.id = None
        for _ in range(100):
            time.sleep(0.1)
            pid = subprocess.run(["pgrep", "-f", f"MacOS/ghostty.*{self.cfg}"], capture_output=True, text=True).stdout.split()
            if not pid: continue
            self.pid = int(pid[0]); out = [l.split() for l in subprocess.run([tool("winid"), pid[0]], capture_output=True, text=True).stdout.splitlines()]
            if out: self.id, self.bounds = out[0][0], out[0][2:]; break
        time.sleep(1.0)
    def write(self, knobs):
        ours = self.dir / f"wallpaper-{os.getpid()}.glsl"; ours.write_text(shader(knobs))
        shaders = (YOURS if self.yours else []) + ([ours] if self.light else []) + ([CHROME] if self.chrome else [])
        op = f"background-image-opacity = {getattr(self, 'opacity', None) or 0.14}\n"
        self.cfg.write_text(op + f"""font-size = 13
background = #000000
foreground = #bbbbbb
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
window-position-x = {self.at[0]}
window-position-y = {self.at[1]}
custom-shader-animation = {self.loop}
command = direct:/bin/bash {self.dir}/cmd.sh
""" + f"background-image = {PICTURE}\nbackground-image-fit = cover\n" + "".join(f"custom-shader = {s}\n" for s in shaders))
    def change(self, **knobs): self.write(knobs); os.kill(self.pid, signal.SIGUSR2)   # Ghostty reads its config again, on ours only
    def alive(self): return subprocess.run(["kill", "-0", str(self.pid)], capture_output=True).returncode == 0
    def shot(self, out): subprocess.run(["screencapture", "-x", "-o", "-l", self.id, str(out)], check=True, timeout=20)
    def close(self):
        if self.pid and self.alive(): os.kill(self.pid, signal.SIGTERM)
        self.cfg.unlink(missing_ok=True); (self.dir / f"wallpaper-{os.getpid()}.glsl").unlink(missing_ok=True)
def awake(d): d.do("input", data="\x1b[I")      # our window is behind his: draw it as if it had the focus
