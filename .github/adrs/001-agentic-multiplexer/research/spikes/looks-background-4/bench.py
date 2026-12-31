"""Shared: a daemon of our own (the ph of patch.py) with agents that do nothing, a client without a window, and the shader
off screen on what that client was sent. No window is opened here."""
import os, pathlib, sys, time
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parents[5]; TMP = ROOT / "tmp/bg4"; PHSRC = TMP / "ph-src"
os.environ["PH_SHADER_SOCK"] = "~/.ph-bg4"
sys.path[:0] = [str(PHSRC / "tools")]
import shadercheck as sc, moderngl, numpy as np
from PIL import Image
sc.COLS, sc.ROWS = 169, 51
WALL = pathlib.Path(os.environ.get("WP_PICTURE", "wallpaper.png")).expanduser().resolve()   # a dark picture
IDEAS = "swell aurora strings tide contours dots rise".split()
sys.path.append(str(HERE.parent / "looks-wallpaper"))
def talk():
    text = (HERE.parent / "looks-wallpaper/stage.py").read_text().split('TALK = """')[1].split('"""')[0]
    return text.encode().decode("unicode_escape")
def agent(d, op, name, folder="api", lines=99, **k):
    (TMP / "talk.txt").write_text(talk().replace("\n", "\r\n")); f = d.dir / folder; f.mkdir(exist_ok=True)
    d.do(op, name=name, argv=["/bin/sh", "-c", f"head -n {lines} '{TMP / 'talk.txt'}'; exec '{sc.FAKE}' agent"], cwd=str(f), **k)
def scene(d):
    """4 tabs; the first has 3 panes: a in front, b and c beside it."""
    agent(d, "newtab", "a"); d.do("kill", pane="p1"); agent(d, "split", "b", pane="a", data="h", lines=14); agent(d, "split", "c", pane="b", data="v", lines=9)
    for n, f in (("t2", "docs"), ("t3", "deploy"), ("t4", "web")): agent(d, "newtab", n, f)
    d.do("focus", pane="a")
def busy(w=1920, h=1200):
    """A loud picture of our own: stripes, discs and specks in every colour."""
    y, x = np.mgrid[0:h, 0:w].astype("f4"); r = np.random.default_rng(4); im = np.zeros((h, w, 3), "f4")
    im += (0.5 + 0.5 * np.sin((x + 0.6 * y)[..., None] / np.array([31, 37, 43]) + np.array([0, 2, 4]))) * 0.45
    for _ in range(60):
        cx, cy, q, c = r.uniform(0, w), r.uniform(0, h), r.uniform(30, 190), r.uniform(0, 1, 3); m = (x - cx) ** 2 + (y - cy) ** 2 < q * q; im[m] = c * (0.6 + 0.4 * np.sin(np.hypot(x - cx, y - cy)[m] / 6))[:, None]
    return Image.fromarray((np.clip(im + r.normal(0, 0.05, (h, w, 1)), 0, 1) * 255).astype("uint8"))
def picture(ground): return None if ground == "plain" else busy() if ground == "busy" else Image.open(WALL).convert("RGB")
def cover(im, w, h):
    if im is None: return np.zeros((h, w, 3), "f4")
    s = max(w / im.width, h / im.height); x, y = (w - im.width * s) / 2, (h - im.height * s) / 2
    return np.asarray(im.transform((w, h), Image.AFFINE, (1 / s, 0, -x / s, 0, 1 / s, -y / s), Image.BILINEAR)).astype("f4") * 0.14
class Log(sc.Client):
    """Keeps what it is sent, and when, to be drawn afterwards."""
    def __init__(self, d): self.log = []; super().__init__(d)
    def feed(self, b): self.log.append((time.time(), b))
class Replay(sc.Client):
    def __init__(self, log):
        self.screen = sc.pyte.Screen(sc.COLS, sc.ROWS); self.stream = sc.pyte.ByteStream(self.screen); self.pal = [0] * 256; self.left = list(log)
    def to(self, t):
        while self.left and self.left[0][0] <= t: self.feed(self.left.pop(0)[1])
    def frame(self, back):
        """What Ghostty would hand to the shader, and how much of it is letters."""
        if self.screen.dirty or not hasattr(self, "text"): self.text = np.asarray(self.image()).astype("f4"); self.screen.dirty.clear()
        a = np.clip(self.text.max(axis=2, keepdims=True) / 187, 0, 1)
        return Image.fromarray(np.clip(self.text + back * (1 - a), 0, 255).round().astype("uint8")), a[..., 0]
class Shader(sc.Shader): pass
def bg(pal, which, level):    # by hand: the entry that says which idea and how strong
    p = list(pal); p[23] = p[23] & ~0xff | ((IDEAS.index(which) + 1) << 4 if which else 0) | level; return p
