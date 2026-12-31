#!/usr/bin/env python3
"""The shader without a window: a headless client reads what ph sends, a small terminal draws the cells,
and the shader runs on them off screen (OpenGL).

  tools/shadercheck.py                 the checks: it compiles, and shows the plain picture whenever its
                                       numbers are missing or do not fit; exit 1 if not
  tools/shadercheck.py draw DIR [SETTINGS...]
                                       pictures of every form, or of one look ("glow=high pad=1")

Run it through `make shader-check`, which has the packages (moderngl numpy pillow pyte) in tmp/venv.
Why it is not a workflow: the runner cannot see pixels, and a shader that paints over a pane it was not
told of blacks out the owner's whole window, which has happened.
"""
import base64, json, os, pathlib, re, select, signal, socket, struct, subprocess, sys, time
import moderngl, numpy as np, pyte
from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
PH, FAKE = ROOT / "target/release/ph", ROOT / "target/tools/release/phfake"
CW, CH, COLS, ROWS = 16, 33, 120, 32
FONTS = [pathlib.Path(p).expanduser() for p in ("~/Library/Fonts/MesloLGS NF {}.ttf", "/System/Library/Fonts/Menlo.ttc")]
def font(bold):
    f = pathlib.Path(str(FONTS[0]).format("Bold" if bold else "Regular"))
    return ImageFont.truetype(str(f), 26) if f.exists() else ImageFont.truetype(str(FONTS[1]), 26, index=int(bold))

class Daemon:
    def __init__(self):
        self.sock = os.path.expanduser(f"{os.environ.get('PH_SHADER_SOCK', '~/.ph-shader-check')}-{os.getpid()}.sock")
        self.dir = ROOT / "tmp/shader-check"; self.dir.mkdir(parents=True, exist_ok=True); (self.dir / "now").unlink(missing_ok=True)
        for f in ("settings.json", "waiting.jsonl"): (self.dir / f).unlink(missing_ok=True)       # of a run that broke off: with its sidebar open nearly all failed
        env = {k: v for k, v in os.environ.items() if not k.startswith(("PH_", "TMUX"))}
        self.p = subprocess.Popen([PH, "daemon", self.sock, self.dir / "layout.json"], env={**env, "PH_NO_PHANTOM": "1", "PH_DEFAULT_CMD": f"{FAKE} sh", "PH_POWER_FILE": str(self.dir / "power"), "PH_NOW_FILE": str(self.dir / "now")}, cwd=self.dir, stderr=subprocess.DEVNULL)
        self.power("mains")
        while not os.path.exists(self.sock): time.sleep(0.01)
    def power(self, on): (self.dir / "power").write_text(on)
    def now(self, t): (self.dir / "now").write_text(t)
    def do(self, op, **k):
        if "data" in k: k["data"] = base64.b64encode(k["data"].encode()).decode()
        r = json.loads(subprocess.run([PH, "do", self.sock, json.dumps({"op": op, **k})], capture_output=True, text=True).stdout)
        if not r["ok"]: raise SystemExit(f"{op} {k}: {r['err']}")
        return r
    def look(self, s): self.do("set", argv=s.split())
    def agent(self, op, name, folder="api", **k):
        d = self.dir / folder; d.mkdir(exist_ok=True)
        self.do(op, name=name, argv=[str(FAKE), "agent"], cwd=str(d), **k)
    def say(self, pane, what): self.do("send", pane=pane, data=what + "\r")
    def close(self):
        self.p.send_signal(signal.SIGTERM); self.p.wait(10)
        for f in (self.sock, self.sock + ".lock"): pathlib.Path(f).unlink(missing_ok=True)

PLACE = "\U0010eeee"
class Client:
    """What `ph` in a Ghostty with the shader would read, and the screen and palette it leaves."""
    def __init__(self, d):
        self.s = socket.socket(socket.AF_UNIX); self.s.connect(d.sock); self.buf = b""
        self.screen = pyte.Screen(COLS, ROWS); self.stream = pyte.ByteStream(self.screen); self.pal = [0] * 256; self.logos = {}
        b = json.dumps({"op": "ui", "shader": True, "pictures": True, "kitty": True, "cols": COLS, "rows": ROWS, "facts": {"fg": "bbbbbb", "bg": "000000", "cell_w": CW, "cell_h": CH}}).encode()
        self.s.sendall(b"J" + struct.pack(">I", len(b)) + b)
    def type(self, b): self.s.sendall(b"I" + struct.pack(">I", len(b)) + b)
    def run(self, secs):
        end = time.time() + secs
        while (left := end - time.time()) > 0:
            if not select.select([self.s], [], [], left)[0]: return
            self.buf += self.s.recv(1 << 16)
            while len(self.buf) >= 5 and len(self.buf) >= 5 + (n := struct.unpack(">I", self.buf[1:5])[0]):
                kind, f, self.buf = self.buf[:1], self.buf[5:5 + n], self.buf[5 + n:]
                if kind == b"O": self.feed(f)
    def until(self, there, secs, most=10):
        """What a key brings, however late on a busy Mac: until `there` says that it is there, and `secs` more. If it never comes the check fails."""
        end = time.time() + most
        while not there() and time.time() < end: self.run(0.02)
        self.run(secs)
    def feed(self, b):
        for m in re.finditer(rb"\x1b\]4((?:;\d+;#[0-9a-f]{6})+)\x1b\\", b):
            for i, c in re.findall(rb";(\d+);#([0-9a-f]{6})", m[1]): self.pal[int(i)] = int(c, 16)
        for i, w, h, data in re.findall(rb"\x1b_Ga=t,i=(\d+),f=32,s=(\d+),v=(\d+),((?:.*?\x1b\\)+?)\x1b_Ga=p", b, flags=re.S):
            rgba = base64.b64decode(b"".join(re.findall(rb";([^\x1b]*)\x1b", data)))
            self.logos["%06x" % int(i)] = Image.frombytes("RGBA", (int(w), int(h)), rgba)
        b = re.sub(rb"\x1b_G.*?\x1b\\", b"", b, flags=re.S)
        self.stream.feed(re.sub(rb"\x1b\].*?(\x1b\\|\x07)|\x1b\[\d* q", b"", b, flags=re.S))
    def shot(self):
        """The screen and the palette as they are, in no time, for `image` and the shader later: a picture can take seconds on a busy Mac."""
        return [[self.screen.buffer[y][x] for x in range(COLS)] for y in range(ROWS)], list(self.pal)
    def image(self, cells=None):
        im = Image.new("RGB", (COLS * CW, ROWS * CH)); d = ImageDraw.Draw(im)
        col = lambda c, default: default if c == "default" else "#" + c if re.fullmatch("[0-9a-f]{6}", c) else c.replace("brown", "olive")
        for y in range(ROWS):
            for x in range(COLS):
                c = (cells or self.screen.buffer)[y][x]
                if c.bg != "default": d.rectangle((x * CW, y * CH, x * CW + CW - 1, y * CH + CH - 1), fill=col(c.bg, "#000000"))
                if c.data[:1] == PLACE:                                       # a part of a logo: its first cell, or the second
                    logo = self.logos[c.fg]; at = CW * (c.data[2:] == "\u030d"); part = logo.crop((at, 0, at + CW, CH)); im.paste(part, (x * CW, y * CH), part)
                elif c.data.strip(): d.text((x * CW, y * CH + 25), c.data, font=font_[bool(c.bold)], fill=col(c.fg, "#bbbbbb"), anchor="ls")
                if c.underscore: d.rectangle((x * CW, y * CH + 29, x * CW + CW - 1, y * CH + 30), fill=col(c.fg, "#bbbbbb"))
        return im
font_ = {b: font(b) for b in (False, True)}

class Shader:
    def __init__(self):
        self.c = moderngl.create_standalone_context(require=410)
        head = """#version 410 core
uniform vec3 iResolution; uniform vec4 iCurrentCursor; uniform vec4 iPreviousCursor; uniform float iTime; uniform float iTimeCursorChange; uniform vec3 iBackgroundColor; uniform vec3 iPalette[256]; uniform sampler2D iChannel0; out vec4 o_;
void mainImage(out vec4 c, in vec2 f);
void main() { mainImage(o_, vec2(gl_FragCoord.x, gl_FragCoord.y)); }
"""
        text = (ROOT / "shader/phactory.glsl").read_text(); corners = self.c.buffer(np.array([-1, -1, 3, -1, -1, 3], "f4")); self.parts = []
        for t in (text, text.replace("#define PART 1", "#define PART 2", 1)):          # the two files that Ghostty runs, as fx::shaders
            p = self.c.program(vertex_shader="#version 410 core\nin vec2 v; void main() { gl_Position = vec4(v, 0, 1); }", fragment_shader=head + t); self.parts.append((p, self.c.vertex_array(p, corners, "v")))
    def run(self, im, pal, now=(0, 0, 0, 0), was=(0, 0, 0, 0), since=0.0):
        """now, was: the cursor, x and the y of its lower edge, width and height; since: seconds from when it moved."""
        out = im.tobytes()
        for p, v in self.parts: out = self.part(p, v, im.size, out, pal, now, was, since)
        return Image.frombytes("RGB", im.size, out)
    def part(self, p, v_, size, data, pal, now, was, since):
        t = self.c.texture(size, 3, data, alignment=1); t.use(0)
        f = self.c.simple_framebuffer(size, 3); f.use()
        for k, v in dict(iResolution=(*size, 1.0), iCurrentCursor=now, iPreviousCursor=was, iTime=10.0 + since, iTimeCursorChange=10.0, iBackgroundColor=(0, 0, 0), iPalette=[((v >> 16) / 255, (v >> 8 & 255) / 255, (v & 255) / 255) for v in pal]).items():
            if k in p: p[k].value = v
        v_.render(); out = f.read(alignment=1); t.release(); f.release()
        return out

def scene(d, c):
    """6 tabs; in the first 5 panes: idle in front, 2 working, 1 blocked, 1 done and not seen."""
    d.agent("newtab", "a"); d.do("kill", pane="p1")
    d.agent("split", "b", pane="a", data="h"); d.agent("split", "c", pane="b", data="h"); d.agent("split", "d", pane="a", data="v"); d.agent("split", "e", pane="c", data="v")
    d.do("resize-pane", pane="a", data="L", a=16)
    for n, f in (("t2", "docs"), ("t3", "deploy"), ("t4", "web"), ("t5", "infra")): d.agent("newtab", n, f)
    d.do("focus", pane="a")
    for p, s in (("b", "work"), ("e", "work"), ("c", "ask"), ("d", "finish"), ("t2", "finish"), ("t3", "ask"), ("t4", "work")): d.say(p, s)
    c.run(1.8)

XTERM = [0] * 16 + [(lambda v: v[0] << 16 | v[1] << 8 | v[2])([0 if x == 0 else 55 + 40 * x for x in ((i - 16) // 36, (i - 16) // 6 % 6, (i - 16) % 6)]) for i in range(16, 232)] + [(8 + 10 * i) * 0x10101 for i in range(24)]

def drifts(c, sh, pal):
    """What waits for the owner is never one still colour: how far the tab, the pane line and the word of a
    blocked agent go over a turn of the colours, of 255, in one cell where each is brightest."""
    def at(turn, x0, y0, x1, y1):
        p = list(pal); p[34] = turn << 8 | p[34] & 255; o = np.asarray(sh.run(c.image(), p)).astype(int)[y0:y1, x0:x1].reshape(-1, 3)
        return o[o.max(axis=1) > 200]
    tab = next(i for i in range(16) if (pal[40 + i * 4 + 2] >> 4 & 15) == 3 and i != pal[26] & 255); tx, tw = pal[40 + tab * 4] >> 12, pal[40 + tab * 4] & 0xfff
    pane = next(o for o in range(104, 224, 6) if (pal[o + 4] >> 4 & 15) == 3); (x, y), (w, h) = (pal[pane] >> 12, pal[pane] & 0xfff), (pal[pane + 1] >> 14, pal[pane + 1] >> 4 & 0x3ff)
    places = {"the line of its tab": ((tx + 3) * CW, CH - 4, (tx + 4) * CW, CH), "the name of its tab": ((tx + 3) * CW, 10, (tx + 4) * CW, 27), "its pane's line": ((x + 5) * CW, (y + h - 1) * CH, (x + 6) * CW, (y + h) * CH), "the word in its title": ((x + 12) * CW, y * CH, (x + 13) * CW, (y + 1) * CH)}
    return {k: float(np.ptp([np.median(at(t, *v), axis=0) for t in range(0, 32768, 4096)], axis=0).max()) for k, v in places.items()}

def works(d, c, sh):
    """How much of a pane's line and of a tab's mark changes when its agent starts to work: pixels, in a pane
    in front, one behind it, and their tab in front and not. The light goes round, so this looks for a turn of it."""
    d.agent("newtab", "f", "front"); d.agent("split", "g", pane="f", data="h"); d.agent("newtab", "h", "back"); d.look("colours=off")
    def look(front):
        d.do("focus", pane=front); c.run(0.7); im, shots = c.image(), []
        for t in range(0, 15600, 1950):          # three times as long, since that light goes a third as fast
            p = list(c.pal); p[17] = p[17] + t & 0xffffff; shots.append(np.asarray(sh.run(im, p)).astype(int))
        return shots
    def changed(a, b, x0, y0, x1, y1): return max(int((np.abs(j - i)[y0:y1, x0:x1].max(axis=2) > 60).sum()) for i, j in zip(a, b))
    def tab(n): p = c.pal[40 + n * 4]; return ((p >> 12) + (p & 0xfff) - 4) * CW, 0, ((p >> 12) + (p & 0xfff)) * CW, CH
    half, low = COLS // 2 * CW, (ROWS - 3) * CH
    idle = [look("f"), look("h")]; d.say("f", "work"); d.say("g", "work"); d.say("h", "work"); c.run(0.5); busy = [look("f"), look("h")]
    # by where they are: the lower part of the panes, clear of the words in their titles
    n = {"the line of the pane in front": changed(idle[0], busy[0], 0, 4 * CH, half, low), "the line of one behind it": changed(idle[0], busy[0], half, 4 * CH, half * 2, low),
         "the tab in front": changed(idle[0], busy[0], *tab(5)), "a tab that is not": changed(idle[1], busy[1], *tab(5))}
    for p in "fgh": d.do("kill", pane=p)
    d.do("focus", pane="a"); c.run(0.5)
    return n

def logos(d, c, sh):
    """The logos of the agents' tools are pictures: the shader leaves each pixel as it is, on tabs and in titles, but
    for the light over a working one. How far, of 255, at the median of the pixels that a logo covers."""
    d.look("colours=off"); c.run(0.6); im = c.image(); raw = np.asarray(im).astype(int); out = []
    for t in range(0, 1500, 250):
        p = list(c.pal); p[17] = p[17] + t & 0xffffff; out.append(np.asarray(sh.run(im, p)).astype(int))
    n = {"still": [], "working": []}
    for y in range(ROWS):
        for x in range(COLS):
            q = c.screen.buffer[y][x]
            if q.data != PLACE + "\u0305\u0305": continue
            at = np.s_[y * CH:(y + 1) * CH, x * CW:(x + 2) * CW]; ink = raw[at].max(axis=2) > 80
            far = max(float(np.median(np.abs(o[at] - raw[at]).max(axis=2)[ink])) for o in out)
            n["working" if int(q.fg, 16) >> 2 & 7 == 3 else "still"].append(far)
    d.look("colours=always"); c.run(0.3)
    return {f"logos: those of {len(n['still'])} agents that do not work stay as they are ({max(n['still']):.0f})": len(n["still"]) > 5 and max(n["still"]) < 12,
            f"logos: a light runs over those of {len(n['working'])} that work ({min(n['working']):.0f})": len(n["working"]) > 3 and min(n["working"]) > 25}

def marks(d, c, sh):
    """How many pixels of the mark at the right end of the status line tell mains power, battery and the colours
    at rest from each other."""
    def draw(mains, level): p = list(c.pal); p[244] = p[244] & ~255 | mains; p[34] = p[34] & ~255 | level; return np.asarray(sh.run(c.image(), p)).astype(int)[-CH:, -3 * CW:]
    a, b, r = draw(255, 255), draw(0, 255), draw(0, 0)
    return {what: int((np.abs(x - y).max(axis=2) > 40).sum()) for what, x, y in (("it is there", a, a * 0), ("mains is not battery", a, b), ("awake is not at rest", b, r))}

def flows(d, c, sh):
    """What moves at the right of the tab bar: it is there and moves, keeps off the last tab, leaves the rows under
    the bar alone, and is gone where the tabs leave it no room. The name's ground keeps to the name's cells."""
    im, pal, out = c.image(), list(c.pal), {}
    n = pal[20] >> 8 & 255; last = (pal[40 + (n - 1) * 4] >> 12) + (pal[40 + (n - 1) * 4] & 0xfff)
    def draw(p, **k):
        p = list(p)
        for i, v in k.items(): p[int(i[1:])] = v
        p[255] = p[16] ^ p[18] ^ p[19] ^ p[20] ^ p[31] ^ p[38]; return np.asarray(sh.run(im, p)).astype(int)
    def far(a, b): return np.abs(a - b).max(axis=2)
    # Without it there is only the line under the tabs, as with a last tab that leaves no room.
    end = pal[40 + (n - 1) * 4]; tight = list(pal); tight[40 + (n - 1) * 4] = end & ~0xfff | COLS - (end >> 12) - 6
    a, b, none = draw(pal, _37=5000), draw(pal, _37=5250), draw(tight, _37=5000); d_ = far(a, none)
    out["the strings: they are there"] = (d_[:CH, (last + 14) * CW:] > 40).sum() > 1500; out["the strings: they move"] = (far(a, b)[:CH] > 40).sum() > 400
    out["the strings: they keep off the tabs and the panes"] = far(a, b)[:CH, :(last + 1) * CW].max() == 0 and d_[:CH, :(end >> 12) * CW].max() == 0 and d_[CH + 2:].max() == 0
    out["the strings: without room they are gone"] = far(none, draw(tight, _37=5250)).max() == 0
    off = pal[31] | 256; out["the strings: switched off they are gone"] = far(none, draw(pal, _31=off))[:, (last + 14) * CW:].max() == 0 and far(draw(pal, _31=off, _37=5000), draw(pal, _31=off, _37=5250)).max() == 0
    d_ = far(draw(pal), draw(pal, _32=pal[32] & ~127))                    # the same with no cells for the name
    out["the name: it keeps to its cells"] = (d_[:CH, :8 * CW] > 40).sum() > 300 and d_[:, 10 * CW:].max() == 0 and d_[CH + 2:].max() == 0
    return out

def cursors(d, c, sh):
    """The light of the cursor: only while the daemon says so and only as long as it lasts, near where the cursor went,
    and no letter it passes over loses its shape or its brightness."""
    im, out = c.image(), {}; raw = np.asarray(im).astype(int); cell = lambda x, y: (x * CW, (y + 1) * CH, CW, CH)
    def draw(bits, since, was=(30, 4), now=(3, 2)):
        p = list(c.pal); p[18] = p[18] & ~48 | bits << 4; p[35] = now[0] << 12 | now[1]
        p[255] = p[16] ^ p[18] ^ p[19] ^ p[20] ^ p[31] ^ p[38]; return np.asarray(sh.run(im, p, cell(*now), cell(*was), since)).astype(int)
    none = draw(0, 0.05); letters = raw[2 * CH:5 * CH, CW:35 * CW].max(axis=2) > 180
    for bits, name in (1, "sparks"), (2, "smear"), (3, "both"):
        a = np.abs(draw(bits, 0.05) - none).max(axis=2); over = a[2 * CH:5 * CH, CW:35 * CW]
        out[f"the cursor, {name}: it is there"] = (a > 40).sum() > 300; out[f"the cursor, {name}: letters stay as they are"] = letters.sum() > 100 and over[letters].max() <= 12
        out[f"the cursor, {name}: nothing far from it"] = a[8 * CH:].max() == 0 and a[:, 36 * CW:].max() == 0
        out[f"the cursor, {name}: nothing once it is over"] = np.abs(draw(bits, 0.46) - none).max() == 0
    return out

def p3(a):
    a = a / 255; lin = np.where(a > 0.04045, ((a + 0.055) / 1.055) ** 2.4, a / 12.92) @ np.array([[.8225, .1774, 0], [.0332, .9669, 0], [.0171, .0724, .9108]]).T
    return (np.where(lin > 0.0031308, 1.055 * np.clip(lin, 0, 1) ** (1 / 2.4) - 0.055, lin * 12.92) * 255).round().astype("uint8")

def neon(d, c, sh):
    """Text in the neon colour, in a pane in front and one behind it: recoloured, turning and with a light in
    front, dimmer and still behind, also when Ghostty hands over the picture in Display P3; a purple beside it,
    and all else, as it was."""
    lines = "clear; printf '\\033[38;2;184;44;255mHHHHHHHHHHHHHHHHHHHH\\033[0m\\n\\n\\n\\033[38;2;180;45;250mHHHHHHHHHH\\033[38;2;147;51;234mHHHHHHHHHH\\033[0m\\n'; sleep 1000"
    d.do("newtab", name="f", argv=["/bin/sh", "-c", lines]); d.do("split", name="g", pane="f", data="h", argv=["/bin/sh", "-c", lines])
    d.do("focus", pane="f"); d.look("colours=always"); c.run(1.2); im, pal = c.image(), list(c.pal); raw = np.asarray(im).astype(int)
    def draw(im, turn): p = list(pal); p[34] = turn << 8 | 255; return np.asarray(sh.run(im, p)).astype(int)
    out = {}
    for space, src in (("", im), (" in P3", Image.fromarray(p3(raw)))):
        base = np.asarray(src).astype(int); a, b = draw(src, 0), draw(src, 20000); half = COLS // 2 * CW
        full = raw.max(axis=2) > 250
        def far(x, y, x0, row, only=full): m = only[row * CH:(row + 1) * CH, x0 + CW:x0 + 21 * CW]; return float(np.abs(x - y)[row * CH:(row + 1) * CH, x0 + CW:x0 + 21 * CW].max(axis=2)[m].mean())
        dark = raw.max(axis=2) < 3
        out[f"neon{space} is recoloured in front"] = far(a, base, 0, 2) > 40; out[f"neon{space} turns in front"] = far(a, b, 0, 2) > 40
        out[f"neon{space} has a light in front"] = far(a, base, 0, 2, dark) > 8; out[f"neon{space} has none behind"] = far(a, base, half, 2, dark) < 1
        out[f"neon{space} is still behind"] = far(a, b, half, 2) == 0; out[f"neon{space} is dimmer behind"] = a[2 * CH:3 * CH, half + CW:half + 21 * CW].max() < 160
        out[f"other purples{space} are as they were"] = float(np.abs(a - base)[4 * CH:7 * CH, CW:half - CW].max()) <= 1
    for p in "fg": d.do("kill", pane=p)
    d.do("focus", pane="a"); c.run(0.4)
    return out

def contrast(ink, ground):
    """The contrast of two colours as the WCAG has it: 1 for none, 21 for white on black; 7 is its best mark for text."""
    def light(v): v = np.asarray(v) / 255; return float(np.where(v > 0.03928, ((v + 0.055) / 1.055) ** 2.4, v / 12.92) @ (0.2126, 0.7152, 0.0722)) + 0.05
    a, b = sorted((light(ink), light(ground))); return b / a

def picks(d, c, sh):
    """What is selected has one look: ph's own, and what a program paints on ph's colour for it (rgb 50,34,77: Claude Code
    does), also in a row with neon, over a picture, as Display P3, and in a picture of the program's at any pixel. It turns
    with the colours of its place, can be read all the way round, and is never the colour of a state."""
    deep, on, sel = "\\033[48;2;55;13;77m", "\\033[38;2;184;44;255m", "\\033[48;2;50;34;77m"
    words = "HWHW Hill lake, HWHW"
    lines = f"clear; printf '\\n\\n\\n  {deep}{on} main \\033[0m      {sel}\\033[38;2;95;224;160m{words}\\033[0m\\n\\n\\n\\n              {words}\\n'; sleep 1000"
    d.do("newtab", name="f", argv=["/bin/sh", "-c", lines]); d.do("split", name="g", pane="f", data="h", argv=["/bin/sh", "-c", lines])
    d.look("colours=off"); d.do("focus", pane="f"); c.run(1.2); raw = np.asarray(c.image()).astype(int); pal = list(c.pal); out, half = {}, COLS // 2 * CW
    row, own = [y for y in range(ROWS) if words in "".join(c.screen.buffer[y][x].data[:1] for x in range(COLS))]
    left = "".join(c.screen.buffer[row][x].data[:1] for x in range(COLS)).index(words); wide = len(words)
    def draw(im, pal, turn=0, ms=0): p = list(pal); p[34] = turn << 8 | 255; p[17] = p[17] + ms & 0xffffff; return np.asarray(sh.run(Image.fromarray(im.astype("uint8")), p)).astype(int)
    at = lambda x0, n=0: np.s_[row * CH - n:(row + 1) * CH + n, x0 + left * CW - n:x0 + (left + wide) * CW + n]
    ink = raw[at(0)].min(axis=2) > 250; ground = (raw[at(0)] == (50, 34, 77)).all(axis=2); inner = np.zeros(ground.shape, bool); inner[5:-5, 5:-5] = True
    a = draw(raw, pal); got = tuple(int(v) for v in a[row * CH + 4, (left + 4) * CW + 8]); far = max(abs(x - y) for x, y in zip(got, (54, 37, 67)))
    out[f"a selection: the exact colour of its ground at one place {got}"] = far <= 2
    # Once round the colours: how well the least readable place reads, and how near its line comes to the colours of the states.
    least, near = 99.0, 999.0
    for turn in range(0, 65536, 4096):
        for x0, in_front in ((0, True), (half, False)):
            o = draw(raw, pal, turn)[at(x0)]
            for k in range(0, wide * CW, CW * 2):
                s = np.s_[:, k:k + CW * 2]
                if ink[s].sum() > 8: least = min(least, contrast(np.median(o[s][ink[s]], axis=0), np.median(o[s][(ground & inner)[s]], axis=0)))
            line = o[1, 8:-8]; line = line / line.max(axis=1, keepdims=True)                   # its hue, as bright as it can be
            for state in ((255, 112, 10), (255, 219, 71), (10, 204, 107), (107, 255, 158), (255, 41, 71), (255, 107, 107)): near = min(near, float(np.abs(line * 255 - np.array(state) / max(state) * 255).sum(axis=1).min()))
    out[f"a selection: its letters can be read all round the colours, in front and behind (contrast {least:.1f})"] = least > 7
    out[f"a selection: its line is no state's colour, all round ({near:.0f} of 765 from the nearest)"] = near > 40
    b = draw(raw, pal, 20000); turned = np.abs(a - b).max(axis=2)[at(0)][ground].mean(); out[f"a selection turns with the colours ({turned:.0f})"] = turned > 15
    out["a selection stands still by itself"] = np.abs(a - draw(raw, pal, 0, 700)).max(axis=2)[at(0, 6)].max() == 0
    lamp = [np.median(a[at(x0)][1, 8:-8].max(axis=1)) for x0 in (0, half)]; out[f"a selection behind has a dimmer line ({lamp[1]:.0f} for {lamp[0]:.0f})"] = lamp[0] > 200 and lamp[1] < 160
    off = np.abs(a - draw(raw, [*pal[:39], pal[39] & ~8, *pal[40:]])).max(axis=2); off[at(0, 7)] = off[at(half, 7)] = 0; out["a selection: nothing changes but it and 7 pixels round it"] = off[:, :].max() == 0
    # In every form that a picture comes in, the same.
    filled = np.zeros(raw.shape[:2], bool)
    for y in range(ROWS):
        for x in range(COLS): filled[y * CH:(y + 1) * CH, x * CW:(x + 1) * CW] = c.screen.buffer[y][x].bg != "default"
    wall = np.full(raw.shape, 30.0); wall[:, :, 1] -= np.arange(raw.shape[1]) % 64 // 8 * 3
    for space, conv in (("", lambda a: a.astype("uint8")), (" in P3", p3)):
        for what, im in (("", raw), (" over a picture", np.where(filled[..., None], raw, np.maximum(raw, wall)))):
            off = np.abs(draw(conv(im), pal) - a)[at(0)].max(axis=2); worst = float(np.percentile(off[4:-4, 4:-4], 99.5)); out[f"a program's selection{space}{what}: the same ({worst:.0f})"] = worst <= 12
    # In a picture that the program drew the band is at any pixel, 46 high, with letters of any size.
    im = raw.copy(); im[row * CH - 40:(row + 1) * CH + 40, CW * 2:CW * 40] = (11, 9, 18); big = np.asarray(c.image().crop((left * CW, row * CH, (left + 10) * CW, (row + 1) * CH)).resize((250, 52))).astype(int)
    y, x = row * CH - 9, CW * 9 + 5; im[y:y + 52, x:x + 250] = np.maximum(big, (50, 34, 77)); o = draw(im, [*pal[:218], *[0xffffff] * 6, *pal[224:]])
    left_over = int(((np.abs(o - (50, 34, 77)).max(axis=2) < 3)[y:y + 52, x:x + 250]).sum()); out[f"a selection in a program's picture: all of its ground is found ({left_over} pixels are not)"] = left_over < 30
    out["a selection in a program's picture: a line round it, and nothing far from it"] = np.median(o[y + 1, x + 8:x + 240].max(axis=1)) > 200 and np.median(o[y + 8:y + 40, x + 1].max(axis=1)) > 200 and (o[y - 7:y - 6, x:x + 250] == (11, 9, 18)).all()
    # A page of md-editor, as it hands it out: a large title in a gradient, selected, with its cursor on the G, and a line of text.
    page = np.asarray(Image.open(ROOT / "tools/selected-title.png").convert("RGB")).astype(int)[:, :880]; im = raw.copy(); y, x = CH * 3, CW * 3; im[y - 20:y + page.shape[0] + 20, x - 20:x + page.shape[1] + 20] = (11, 9, 18)
    spot = np.s_[y:y + page.shape[0], x:x + page.shape[1]]; im[spot] = page; seen = [*pal[:218], *[0xffffff] * 6, *pal[224:]]
    pink = (page == (255, 94, 135)).all(axis=2); block = pink.copy(); block[:, 170:] = False; well = page.max(axis=2) > 185; full = np.logical_and.reduce([np.roll(well, (i, j), (0, 1)) for i in (-1, 0, 1) for j in (-1, 0, 1)]) & ~block & (abs(np.arange(page.shape[1]) - 500) < 340) & (np.arange(page.shape[0])[:, None] < 128)
    for space, conv in (("", lambda a: a.astype("uint8")), (" in P3", p3)):
        o = draw(conv(im), seen)[spot]; stays = np.abs(o - conv(im)[spot].astype(int)).max(axis=2)[block]
        out[f"the cursor on a selected title and line{space} stays as the page drew it ({int((stays > 3).sum())} pixels of {block.sum()} do not)"] = (stays > 3).sum() == 0
        spots = int((o[full].min(axis=1) < 190).sum()); out[f"a selected title in a gradient{space} is white all through, with no specks ({spots} pixels of {full.sum()} are not)"] = spots == 0
    side = o[24:36, 156:164].max(); out[f"the line round a selected title does not go down beside its cursor ({side})"] = side < 200
    # A title of two rows, where the cursor on the W is not as high as the selection: its corners were taken for letters (28 December 2026).
    page = np.asarray(Image.open(ROOT / "tools/selected-title-2.png").convert("RGB")).astype(int)[:, :880]; im = raw.copy(); im[y - 20:y + page.shape[0] + 20, x - 20:x + page.shape[1] + 20] = (11, 9, 18)
    spot = np.s_[y:y + page.shape[0], x:x + page.shape[1]]; im[spot] = page; block = (page == (255, 94, 135)).all(axis=2); block[139:] = False; block[:, 174:] = False
    for space, conv in (("", lambda a: a.astype("uint8")), (" in P3", p3)):
        stays = np.abs(draw(conv(im), seen)[spot] - conv(im)[spot].astype(int)).max(axis=2)[block]
        out[f"the cursor on a selected title of two rows{space} stays as the page drew it ({int((stays > 3).sum())} pixels of {block.sum()} do not)"] = (stays > 3).sum() == 0
    # ph's own over the same words: moved up to that row in the numbers, it is the same picture.
    c.type(b"\x1b[<0;%d;%dM\x1b[<32;%d;%dM" % (left + 1, own + 1, left + wide, own + 1)); c.run(0.6); mine = np.asarray(c.image()).astype(int); p = list(c.pal); o = draw(mine, p)
    up = (own - row) * CH; mine[row * CH:(row + 1) * CH, left * CW:(left + wide) * CW] = mine[own * CH:(own + 1) * CH, left * CW:(left + wide) * CW]; p[248], p[249] = p[248] - (own - row), p[249] - (own - row); p[39] &= ~8
    off = np.abs(draw(mine, p) - a)[at(0)].max(axis=2); worst, few = float(np.percentile(off, 95)), int((off > 30).sum()); out[f"ph's own selection and a program's look the same ({worst:.0f}, and {few} pixels of {off.size} by more than 30)"] = (pal[16 + 235] & 3) == 0 and (c.pal[16 + 235] & 3) == 1 and worst <= 24 and few < off.size / 100
    c.type(b"\x1b[<0;%d;%dm" % (left + wide, own + 1)); c.run(0.6)
    for p in "fg": d.do("kill", pane=p)
    d.look("colours=always"); d.do("focus", pane="a"); c.run(0.4)
    return out

def rests(d, c, sh):
    """A prompt's segments over a picture behind the text, as with a wallpaper: the pane that was in front
    and the one that is now, at rest and on the way between. No pixel in a segment or round it looks darker than the
    picture there, a segment goes evenly from one state to the other, and light that another shader put round the
    letters before ours leaves no patch on the ground."""
    deep, on = "\\033[48;2;55;13;77m", "\\033[38;2;184;44;255m"
    lines = f"clear; printf '\\n\\n\\n  {deep}{on} main \\033[38;2;74;163;255m 6.5s \\033[0m\\n\\n\\n  \\033[48;2;184;44;255m      \\033[0m\\n'; sleep 1000"
    d.do("newtab", name="f", argv=["/bin/sh", "-c", lines]); d.do("split", name="g", pane="f", data="h", argv=["/bin/sh", "-c", lines])
    d.look("colours=always"); d.do("focus", pane="f"); c.run(1); d.do("focus", pane="g"); c.run(0.05); ring = list(c.pal[21:23]); c.run(1.2)
    raw, half = np.asarray(c.image()).astype(int), COLS // 2 * CW
    ground, block = (raw == (55, 13, 77)).all(axis=2), (raw == (184, 44, 255)).all(axis=2); filled = np.zeros(ground.shape, bool)
    for y in range(ROWS):
        for x in range(COLS): filled[y * CH:(y + 1) * CH, x * CW:(x + 1) * CW] = c.screen.buffer[y][x].bg != "default"
    dark = np.array([0.30, 0.59, 0.11]); wall = np.full(raw.shape, 36.0); wall[:, :, 1] -= np.arange(wall.shape[1]) // CW % 4 * 3   # a pale one is the hardest
    def blur(a, n=8): return sum(np.roll(a, (y, x), (0, 1)) for y in range(-n, n + 1, 4) for x in range(-n, n + 1, 4)) / (n // 2 + 1) ** 2
    base = np.where(filled[..., None], raw, np.maximum(raw, wall)); lit = np.minimum(base + np.where(base.max(axis=2, keepdims=True) < 90, blur(np.where(ground[..., None] | (raw.max(axis=2, keepdims=True) < 90), 0, raw)) * (0.25, 0.10, 0.45), 0), 255)   # little green, as such a light has
    def draw(im, ms):
        p = list(c.pal); p[34] = 255
        if ms: p[21:24] = ring + [((p[17] - ms) // 4 & 0xffff) << 8]
        return np.asarray(sh.run(Image.fromarray(im.astype("uint8")), p)).astype(int)
    row = slice(int(np.argmax(filled[:, :half].any(axis=1))) - CH // 2, int(np.argmax(filled[:, :half].any(axis=1))) + CH * 5)
    seg = {"the pane left": np.s_[row, CW:CW * 18], "the one in front": np.s_[row, half + CW:half + CW * 18]}
    out, at = {}, {}
    for ms in (8, 24, 60, 120, 0):
        a, b = draw(base, ms), draw(lit, ms)
        for name, s in seg.items():
            when = f"{name}, " + (f"{ms} ms after" if ms else "at rest")
            g = ground[s]; at[name, ms] = float((a[s] @ dark)[block[s]].mean())
            low = float(((wall[s] - a[s]) @ dark).max()); out[f"neon, {when}: nothing darker than the picture"] = (low < 5, low)
            patch = float(np.abs(a[s] - b[s])[g].max()); out[f"neon, {when}: no patch where another shader's light is"] = (patch < 12, patch)
    for name in seg:
        v = [at[name, ms] for ms in (8, 24, 60, 120, 0)]; steps = np.diff(v) * (1 if name == "the one in front" else -1)
        out[f"neon, {name}: it goes evenly from one to the other"] = (steps.min() > -0.5 and abs(v[-1] - v[0]) > 40, [round(x, 1) for x in v])
    for p in "fg": d.do("kill", pane=p)
    d.do("focus", pane="a"); c.run(0.4)
    return out

def still(d, c, over=False):
    """For two pictures that are to be equal. The age of a question in the sidebar goes from grey to amber in its first hour, a
    step of 1 in 255 every few seconds, and says another minute after each, and ph makes the list anew at C-a: on a busy Mac the
    second picture came a step later. So all that waits is over an hour old, once that is `over` too, and no minute ends in the next 20 s."""
    old = time.time() - max(i["waiting_since"] for i in json.loads(d.do("state")["text"])["waiting"]); left = 60 - old % 60
    if not over: d.do("advance", a=int((max(60, old // 60 + 1) * 60 - old + 5) * 1000))
    elif left < 20: c.run(left + 5)
    c.type(b"\x1b[I"); c.run(3)        # his window has the focus: the lights had begun to rest, as when he has done nothing for a minute. That takes 1.5 s

def icons(d, c, sh):
    """The icons of the sidebar and of the tabs: every one is there, at rest and lit, in the
    theme's colour of its place; nothing else in the window is different; they stand still with motion=off; and none
    shows through a popup."""
    out = {}
    # The colours of two of them, from 0 to 255: of New, at rest, and of the number of the tab in front, in purple
    # and the colours at the start of their turn. The third was the open folder of a project. Since 26 December 2026 the sidebar
    # lists what waits, and no row of ph's has the shader's folder or the corner of a tab any more. In their place is what
    # stands there now: a heading, which is cells, and of which the shader has to leave every pixel as it is. Since 27 December
    # 2026 there is one, NEEDS YOU, and no groups. The owner that day, of a second one: "later sounds uselss tho. no? Either
    # it needs me or i've dismissed it."
    exact = (80, 97, 128), (154, 209, 255)
    d.look("sidebar=on width=34 group=projects colours=off motion=off pad=0"); d.do("focus", pane="a"); c.run(1); im = c.image()
    def draw(icons=1, turn=0, ms=0, pal=None):
        p = list(pal or c.pal); p[34] = turn << 8 | 255; p[17] = p[17] + ms & 0xffffff
        p[31] = p[31] & ~(1 << 9) | icons << 9
        p[255] = p[16] ^ p[18] ^ p[19] ^ p[20] ^ p[31] ^ p[38]; return np.asarray(sh.run(im, p)).astype(int)
    none, a = draw(0), draw(); off = np.abs(a - none).max(axis=2); left = np.ones(off.shape, bool); least = 1e9; n = 0
    def at(x, y):                                         # an icon has its cell and the next one, and a little light round it
        nonlocal least, n
        s = np.s_[y * CH:(y + 1) * CH, x * CW - 6:(x + 2) * CW + 6]; least = min(least, int((off[s] > 25).sum())); left[s] = False; n += 1
    for i in range(min(c.pal[20] >> 8 & 255, 9)): at((c.pal[40 + i * 4] >> 12) + 1, 0)
    for y in range(ROWS):
        w = c.pal[16 + 154 + y // 2] >> 12 * (y % 2) & 0xfff
        if w: at(2, y)
    out[f"icons: all {n} are there ({least} pixels at least)"] = n == 5 + 6 and least > 20           # the tabs, and search, New, Automations, Projects, Settings and Keys. History, until 27 December 2026
    out[f"icons: all else is as without ({off[left].max()})"] = off[left].max() == 0
    out["icons: with motion=off they stand still"] = np.abs(a - draw(ms=700)).max() == 0
    out["icons: they turn with the colours"] = np.abs(a - draw(turn=20000)).max(axis=2)[CH:, :5 * CW].max() > 20
    tab = (c.pal[40] >> 12) + 1; got = (tuple(a[3 * CH + 10, 2 * CW + 7]), tuple(a[17, tab * CW + 5])); far = max(abs(int(x) - y) for g, w in zip(got, exact) for x, y in zip(g, w))
    out["icons: the exact colours" + ("" if far <= 2 else f" {[tuple(map(int, g)) for g in got]}")] = far <= 2
    text = ["".join(c.screen.buffer[y][x].data[:1] for x in range(34)) for y in range(ROWS)]; raw = np.asarray(im).astype(int)
    heads = [y for y, t in enumerate(text) if "NEEDS YOU" in t]
    moved = max((int(np.abs(a - raw)[y * CH:(y + 1) * CH, CW:20 * CW].max()) for y in heads), default=-1)
    ink = min((int((raw[y * CH:(y + 1) * CH, CW:20 * CW].max(axis=2) > 80).sum()) for y in heads), default=0)
    out[f"the heading of what waits stays exactly as its cells ({len(heads)} found, {moved}, {ink} pixels at least)"] = len(heads) == 1 and moved == 0 and ink > 100
    # After C-a the signs with such a key are that key, at once and in their own tiles, they and the numbers of the tabs
    # shine; nothing else is touched, and after Escape all is as it was. There was a line round the window too, until the
    # owner, 2026-12-25: "i dont want it to also light all the borders of the window. that's too distracting".
    still(d, c); rest, pal = c.shot()
    c.type(b"\x01"); c.until(lambda: c.pal[18] & 4, 0.3); keys, lit = c.shot()
    c.type(b"\x1b[27u"); c.until(lambda: not c.pal[18] & 4, 0.3); after, over = c.shot()
    im = c.image(rest); a = draw(pal=pal); im = c.image(after); back = draw(pal=over); im = c.image(keys); wait = draw(pal=lit); lit[18] &= ~4; dark = draw(pal=lit); changed = np.abs(dark - a).max(axis=2)[CH:-CH] > 25
    cells = {(y, x) for y, x in zip(*(np.argwhere(changed).T // np.array([[CH], [CW]])))}; rows = {y + 1 for y, x in cells if x in (2, 3)}
    # The row that counts the sessions has no icon. Its key stands in words, which shine too.
    words = {(y, x) for y, t in enumerate(text) if "C-a w" in t for x in range(t.index("C-a w"), t.index("C-a w") + 5)}
    far = int(np.abs(back - a)[CH:-CH].max())
    out[f"after C-a {len(rows)} of the icons are keys, and nothing else moves but the words of one key" + (f" ({far})" if far else "")] = len(rows) == 6 and len(words) == 5 and all(x in (2, 3) or (y + 1, x) in words for y, x in cells) and np.abs(back - a)[CH:-CH].max() == 0
    glow = np.abs(wait - dark).max(axis=2); inner = glow.copy(); inner[:CH] = 0
    for y in rows: inner[y * CH:(y + 1) * CH, CW:5 * CW] = 0
    out[f"after C-a all but the icons stays as it is, to the edge of the window ({inner.max()})"] = inner.max() == 0
    lamp = min(int(np.median(wait[14:18, ((c.pal[40 + i * 4] >> 12) + 1) * CW + 4].max(axis=1))) for i in range(5)); shine = min(int(glow[y * CH + 16, 4 * CW + 2]) for y in rows)
    out[f"after C-a every tab's number is bright ({lamp}), and light is round the keys ({shine})"] = lamp > 200 and shine > 25     # the line round the window had put 20 more on the numbers
    got = tuple(int(v) for v in wait[2 * CH + 10, 2 * CW + 7]); far = max(abs(x - y) for x, y in zip(got, (195, 204, 255)))
    out["after C-a: the exact colour" + ("" if far <= 2 else f" {got}")] = far <= 2
    d.look("motion=on"); c.type(b"\x01w"); c.run(0.6); im = c.image(); (x, y), (w, h) = (c.pal[252] >> 12, c.pal[252] & 0xfff), (c.pal[253] >> 14, c.pal[253] >> 4 & 0x3ff)
    far = np.abs(draw() - draw(0)).max(axis=2); inside = far[y * CH + CH // 2:(y + h) * CH - CH // 2, x * CW + CW // 2:(x + w) * CW - CW // 2]
    out[f"icons: none shows through a popup ({inside.max()}, {far.max()})"] = inside.max() == 0 and far.max() > 20
    c.type(b"\x1b[27u"); d.look("sidebar=off colours=always"); c.run(0.6)
    return out

def presses(d, c, sh):
    """The sparks from an icon he has pressed, from the tab in front, where the press changes nothing else, and from
    Settings in the sidebar, which opens them, and Escape twice leads out: they move, die down, keep near the icon, and leave
    the window as it was. It was the switch at the foot of the sidebar, pressed twice, until that went."""
    out = {}; d.look("sidebar=on width=34 group=projects colours=off pad=0"); d.do("focus", pane="a"); c.run(1)
    def frame(shot): p = list(shot[1]); p[17], p[34], p[37] = 5000, 255, 0; return np.asarray(sh.run(c.image(shot[0]), p)).astype(int)
    tab, foot = (c.pal[40] >> 12) + 1, next(y for y in range(ROWS) if "Settings" in "".join(c.screen.buffer[y][x].data[:1] for x in range(34)))
    for what, x, y in (("a tab", tab, 0), ("Settings", 2, foot)):
        still(d, c, over=True); before = c.shot(); was = before[1][248:252]
        c.type(b"\x1b[<0;%d;%dM\x1b[<0;%d;%dm" % (x + 2, y + 1, x + 2, y + 1)); c.until(lambda: any(c.pal[248:252]), 0.06); cells, pal = c.shot(); n = pal[248:252]
        for _ in range(0 if what == "a tab" else 2): c.type(b"\x1b[27u"); c.run(0.4)       # out of the settings, and out of the sidebar
        c.until(lambda: not any(c.pal[248:252]), 0.8); after = c.shot(); im = c.image(cells)
        def at(ms, on=True):
            p = list(pal); p[34] = 255; p[17] = (n[3] >> 8) * 4 + ms & 0xffffff
            if not on: p[248:252] = [0] * 4
            return np.asarray(sh.run(im, p)).astype(int)
        far = {ms: np.abs(at(ms) - at(ms, False)).max(axis=2) for ms in (0, 100, 250, 440, 456)}; lit = {ms: int((a > 8).sum()) for ms, a in far.items()}
        out[f"a press of {what}: sent as its cell and a time"] = was == [0] * 4 and n[0] == x << 12 | y and n[1:3] == [0, 0] and n[3] & 255 == 32
        out[f"a press of {what}: the sparks die down {list(lit.values())}"] = lit[0] > 1000 and lit[100] > lit[250] > lit[440] and far[456].max() == 0
        out[f"a press of {what}: they move"] = (np.abs(at(100) - at(250)).max(axis=2) > 60).sum() > 40
        cx, cy = x * CW + CW, y * CH + CH // 2; near = np.zeros(far[0].shape, bool); near[max(cy - 3 * CH - 4, 0):cy + 3 * CH + 4, max(cx - 3 * CH - 4, 0):cx + 3 * CH + 4] = True
        out[f"a press of {what}: nothing further off changes"] = max(a[~near].max() for a in far.values()) == 0
        # The lit row has come back from Settings, and its place is worked out from where it was: 1 of 255.
        far = int(np.abs(frame(after) - frame(before)).max()); out[f"a press of {what}: after it all is as before" + ("" if far < 2 else f" ({far})")] = after[1][248:252] == [0] * 4 and far <= (what != "a tab")
    d.look("sidebar=off colours=always"); c.run(0.6)
    return out

def check(d, c, sh):
    """All of it, at every padding."""
    bad = []
    d.look("colours=always"); c.run(7)                     # past the breaths of a blocked one
    for what, far in drifts(c, sh, c.pal).items():
        print(("ok    " if far > 80 else "FAIL  ") + f"blocked: {what} drifts ({far:.0f})")
        if far <= 80: bad.append(what)
    busy = works(d, c, sh)
    d.look("colours=always"); c.run(1)
    for what, ok in logos(d, c, sh).items():
        print(("ok    " if ok else "FAIL  ") + what)
        if not ok: bad.append(what)
    for what, n in busy.items():
        least = 60 if "tab" in what else 2000
        print(("ok    " if n > least else "FAIL  ") + f"an agent works: {what} shows it ({n} pixels)")
        if n <= least: bad.append(what)
    for what, ok in neon(d, c, sh).items():
        print(("ok    " if ok else "FAIL  ") + what)
        if not ok: bad.append(what)
    for what, ok in picks(d, c, sh).items():
        print(("ok    " if ok else "FAIL  ") + what)
        if not ok: bad.append(what)
    for what, (ok, got) in rests(d, c, sh).items():
        print(("ok    " if ok else "FAIL  ") + what + ("" if ok else f": {got}"))
        if not ok: bad.append(what)
    for what, n in marks(d, c, sh).items():
        print(("ok    " if n > 40 else "FAIL  ") + f"the mark of the power: {what} ({n} pixels)")
        if n <= 40: bad.append(what)
    for what, ok in flows(d, c, sh).items():
        print(("ok    " if ok else "FAIL  ") + what)
        if not ok: bad.append(what)
    for what, ok in cursors(d, c, sh).items():
        print(("ok    " if ok else "FAIL  ") + what)
        if not ok: bad.append(what)
    for what, ok in (icons(d, c, sh) | presses(d, c, sh)).items():
        print(("ok    " if ok else "FAIL  ") + what)
        if not ok: bad.append(what)
    d.look("colours=active")
    for look in ("pad=0", "pad=1", "pad=2"):
        d.look(look); c.run(0.5); print(look)
        bad += check_one(c, sh)
    print("a popup"); d.look("pad=0")
    return bad + check_popup(d, c, sh)

def popup(d, c):
    d.do("popup", argv=[str(FAKE), "sh"], title="a question", size="60x60"); c.run(0.2)
    c.type(b"echo what is in the popup\r"); c.run(0.5)

def at_age(pal, ms, open=True):
    """The numbers as they are `ms` after the popup opened or closed."""
    p = list(pal); p[254] = ((pal[17] - ms) // 4 & 0xffff) << 8 | (128 if open else 0) | pal[254] & 127
    return p

def check_popup(d, c, sh):
    """What is in the popup stays as it is, what is under it can still be made out, and numbers that do not fit
    hide neither."""
    bad = []
    popup(d, c); im, pal = c.image(), c.pal; raw = np.asarray(im).astype(int)
    (x, y), (w, h) = (pal[252] >> 12, pal[252] & 0xfff), (pal[253] >> 14, pal[253] >> 4 & 0x3ff)
    def changed(p, x0, y0, x1, y1): return int((np.abs(np.asarray(sh.run(im, p)).astype(int) - raw).max(axis=2) > 40)[y0 * CH:y1 * CH, x0 * CW:x1 * CW].sum())
    def expect(what, ok, got):
        print(("ok    " if ok else "FAIL  ") + what + ("" if ok else f": {got}"))
        if not ok: bad.append(what)
    inside = lambda p: changed(p, x + 1, y + 1, x + w - 1, y + h - 1)
    expect("the inside of the popup stays as it is", w > 0 and inside(pal) == 0, f"{inside(pal)} pixels")
    under = np.asarray(sh.run(im, pal)).astype(int)[2 * CH:3 * CH, CW:20 * CW].max(); was = raw[2 * CH:3 * CH, CW:20 * CW].max()
    expect("what is under it is dimmer and still there", 0.15 * was < under < 0.75 * was, f"{under} of {was}")
    for what, box in (("a popup past the window", (300 << 12 | 5, 50 << 14 | 20 << 4)), ("one over the tab bar", (3 << 12, 50 << 14 | 20 << 4)), ("one with no size", (3 << 12 | 3, 0))):
        p = list(pal); p[252], p[253] = box
        none = list(pal); none[252:255] = [0, 0, 0]
        lost = int((np.abs(np.asarray(sh.run(im, p)).astype(int) - np.asarray(sh.run(im, none)).astype(int)).max(axis=2) > 1).sum())
        expect(f"{what}: it is not drawn", lost == 0, f"{lost} pixels")
    c.type(b"\x1b[27u"); c.run(0.6)
    expect("closed, nothing is left of it", c.pal[252:255] == [0, 0, 0], c.pal[252:255])
    return bad

def check_one(c, sh):
    bad = []
    im, pal = c.image(), c.pal
    raw = np.asarray(im).astype(int)
    def differs(p): return int((np.abs(np.asarray(sh.run(im, p)).astype(int) - raw).max(axis=2) > 1).sum())
    def expect(what, ok, got):
        print(("ok    " if ok else "FAIL  ") + what + ("" if ok else f": {got}"))
        if not ok: bad.append(what)
    expect("with the numbers it draws", differs(pal) > 20000, differs(pal))
    def covered(p):
        """Pixels inside the panes, 5 cells from every line, that are not what the pane shows."""
        out, n = np.abs(np.asarray(sh.run(im, p)).astype(int) - raw).max(axis=2) > 40, 0
        for o in range(16 + 88, 16 + 88 + 6 * (pal[20] >> 16), 6):
            (x, y), (w, h) = (pal[o] >> 12, pal[o] & 0xfff), (pal[o + 1] >> 14, pal[o + 1] >> 4 & 0x3ff)
            n += int(out[(y + 3) * CH:(y + h - 3) * CH, (x + 5) * CW:(x + w - 5) * CW].sum())
        return n
    expect("the inside of every pane stays as it is", covered(pal) == 0, f"{covered(pal)} pixels")
    def lit(p):
        """Pixels where a pane has text (its box less border and padding, as layout::inner) that are not as they were."""
        out, n, pad = np.abs(np.asarray(sh.run(im, p)).astype(int) - raw).max(axis=2) > 1, 0, p[31] >> 4 & 15
        for o in range(16 + 88, 16 + 88 + 6 * (p[20] >> 16), 6):
            (x, y), (w, h) = (p[o] >> 12, p[o] & 0xfff), (p[o + 1] >> 14, p[o + 1] >> 4 & 0x3ff)
            side, top, low = 1 + (pad > 0 and w >= 20), 1 + (pad > 0 and h >= 8), 1 + (pad > 1 and h >= 8)
            n += int(out[(y + top) * CH:(y + h - low) * CH, (x + side) * CW:(x + w - side) * CW].sum())
        return n
    expect("no light falls on the text of a pane", lit(pal) == 0, f"{lit(pal)} pixels")
    ink = raw[:CH].max(axis=2); words = [m.span() for m in re.finditer(r"\d \w+", "".join(c.screen.buffer[0][x].data[:1] for x in range(COLS)))]
    def names(p):
        """The least that the letters of a tab's name stand out from what is behind them, of 255."""
        o = np.asarray(sh.run(im, p)).astype(int)[:CH].max(axis=2)
        return min(o[:, a * CW:b * CW][(k := ink[:, a * CW:b * CW]) > 0.9 * k.max()].mean() - o[:, a * CW:b * CW][k < 8].mean() for a, b in words)
    expect("the bar is drawn", len(words) == 5 and (np.abs(np.asarray(sh.run(im, pal)).astype(int)[:CH] - raw[:CH]).max(axis=2) > 8).sum() > 500, words)
    expect("the names of the tabs can be read", names(pal) > 60, names(pal))
    for what, i, v in (("no boxes of tabs", range(40, 104), 0), ("wrong boxes of tabs", range(40, 104), 0xffffff), ("wrong tab in front", (24, 25), 0xffffff), ("a tab in front that is not there", (26,), 99)):
        p = list(pal)
        for j in i: p[j] = v
        p[255] = p[16] ^ p[18] ^ p[19] ^ p[20] ^ p[31] ^ p[38]
        expect(f"{what}: the names can be read", names(p) > 60, names(p))
    plain = {"no numbers": XTERM, "all black": [0] * 256, "another version": pal[:16] + [pal[16] + 1] + pal[17:]}
    for i, n in enumerate(("first", "second", "third")):
        a = 16 + i * 100; b = min(a + 100, 256); plain[f"the {n} part of them lost"] = pal[:a] + XTERM[a:b] + pal[b:]
        only = XTERM[:a] + pal[a:b] + XTERM[b:]; plain[f"only the {n} part of them here"] = only
    for what, i, v in (("a cell of another size", 18, 40 << 16 | 70 << 8 | 2), ("a window of another size", 38, 60 << 12 | 20), ("no panes", 20, 0), ("90 panes", 20, 90 << 16 | 5 << 8)):
        p = list(pal); p[i] = v; plain[what] = p
        p = list(p); p[255] = p[16] ^ p[18] ^ p[19] ^ p[20] ^ p[31] ^ p[38]; plain[what + ", sealed"] = p
    for what, p in plain.items():
        if what == "the second part of them lost":   # only boxes of panes: the rest is right, so the rest is drawn
            expect(f"{what}: no pane is covered", covered(p) == 0, f"{covered(p)} pixels")
        else: expect(f"{what}: the plain picture", differs(p) == 0, f"{differs(p)} pixels differ")
    # The panes lost while they move, which is when a place without a pane is painted over.
    p = list(pal); p[18] |= 8; p[16 + 88:16 + 208] = [0] * 120; p[255] = p[16] ^ p[18] ^ p[19] ^ p[20] ^ p[31] ^ p[38]
    expect("no boxes while something moves: no pane is covered", covered(p) == 0, f"{covered(p)} pixels")
    return bad

def main():
    d = Daemon()
    try:
        c = Client(d); c.run(0.4); scene(d, c); sh = Shader()
        if sys.argv[1:2] != ["draw"]: sys.exit(1 if check(d, c, sh) else 0)
        out = pathlib.Path(sys.argv[2]); out.mkdir(parents=True, exist_ok=True)
        def shot(name, look, crop=None, wait=0.35):
            d.look(look); c.run(wait); im = sh.run(c.image(), c.pal); im = im.crop(crop) if crop else im; im.save(out / f"{name}.png"); return im
        if len(sys.argv) > 3: shot("look", " ".join(sys.argv[3:])); return
        full = (0, 0, COLS * CW, ROWS * CH)
        def sheet(name, key, choices, crop, back):
            ims = [shot(f"{name}-{k}", f"{key}={k}", crop) for k in choices]; h = ims[0].height + 12
            o = Image.new("RGB", (ims[0].width, h * len(ims)), "#333333")
            for i, im in enumerate(ims): o.paste(im, (0, i * h))
            o.save(out / f"all-{name}.png"); d.look(f"{key}={back}")
        shot("default", "glow=medium")
        for t in ("the split keeps its size now", "make test: 96 passed"): d.say("a", t)
        c.run(0.3)
        c.type(b"\x1b[<0;3;4M\x1b[<32;22;6M"); c.run(0.4); sh.run(c.image(), c.pal).crop((0, 0, 960, 330)).save(out / "selecting.png")
        c.type(b"\x1b[<0;22;6m"); c.run(0.09); sh.run(c.image(), c.pal).crop((0, 0, 960, 330)).save(out / "copied.png"); c.run(0.4)
        sheet("pad", "pad", "0 1 2".split(), (0, 0, full[2], 20 * CH), "0")
        # The mark of the power, eight times as large: on mains, on its way, on battery, and that at rest.
        d.look("colours=always"); c.run(0.6); ims = []
        for mains, level in ((255, 255), (128, 255), (0, 255), (0, 120), (0, 0)):
            p = list(c.pal); p[244] = p[244] & ~255 | mains; p[34] = p[34] & ~255 | level
            ims.append(sh.run(c.image(), p).crop((full[2] - 18 * CW, full[3] - CH, *full[2:])).resize((18 * CW * 4, CH * 4), Image.NEAREST))
        o = Image.new("RGB", (ims[0].width, sum(i.height + 12 for i in ims)), "#333333")
        for i, im in enumerate(ims): o.paste(im, (0, i * (im.height + 12)))
        o.save(out / "all-power.png"); d.look("colours=auto")
        sheet("glow", "glow", "off low medium high".split(), (0, 0, full[2], 8 * CH), "medium")
        # The popup, open, on its way in, and closing.
        popup(d, c); ims = [sh.run(c.image(), at_age(c.pal, ms)) for ms in (20, 60, 100, 1000)]
        ims[-1].save(out / "popup.png"); box = c.pal[252:255]; c.type(b"\x1b[27u"); c.run(0.4)
        p = list(c.pal); p[252:255] = box; ims += [sh.run(c.image(), at_age(p, ms, False)) for ms in (20, 80)]
        o = Image.new("RGB", (full[2] * 2 + 12, (full[3] + 12) * 3), "#333333")
        for i, im in enumerate(ims): o.paste(im, (i % 2 * (full[2] + 12), i // 2 * (full[3] + 12)))
        o.resize((o.width // 2, o.height // 2)).save(out / "all-popup.png")
        # Blocked, done and error side by side, at three moments of their turn.
        d.do("focus", pane="d")
        for p, s in (("b", "fail"), ("a", "finish"), ("c", "ask")): d.say(p, s)
        c.run(7); ims = []
        for i in range(3): c.type(b"\x1b[I"); c.run(1.5); ims.append(sh.run(c.image(), c.pal).crop((0, 0, full[2], 9 * CH)))
        o = Image.new("RGB", (ims[0].width, sum(i.height + 12 for i in ims)), "#333333")
        for i, im in enumerate(ims): o.paste(im, (0, i * (im.height + 12)))
        o.save(out / "states.png")
    finally: d.close()
if __name__ == "__main__": main()
