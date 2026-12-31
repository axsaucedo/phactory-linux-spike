#!/usr/bin/env python3
"""The picture without a window: preview.py OUTDIR [knob=value...]   needs moderngl numpy pillow pyte (make shader-check puts them in tmp/venv)
Draws the frame Ghostty would hand to a shader (picture, cover, opacity, letters), runs ours and phactory's on it,
writes stills of every state, and prints the contrast of the letters without and with the light."""
import sys, pathlib
from stage import *
import moderngl, numpy as np
from PIL import Image
def cover(im, w, h):
    s = max(w / im.width, h / im.height); a, b = im.width * s, im.height * s; x, y = (w - a) / 2, (h - b) / 2
    return im.transform((w, h), Image.AFFINE, (1 / s, 0, -x / s, 0, 1 / s, -y / s), Image.BILINEAR)
def frame(c, pic, opacity):
    t = np.asarray(c.image()).astype(float); p = np.asarray(cover(pic, t.shape[1], t.shape[0])).astype(float) * opacity
    a = np.clip(t.max(axis=2, keepdims=True) / 187, 0, 1)
    return Image.fromarray(np.clip(t + p * (1 - a), 0, 255).round().astype("uint8")), a[..., 0]
class Shader(sc.Shader):
    def __init__(self, text, ctx=None):
        self.c = ctx or moderngl.create_standalone_context(require=410)
        head = ("#version 410 core\nuniform vec3 iResolution; uniform vec4 iCurrentCursor; uniform vec3 iBackgroundColor; uniform vec3 iPalette[256]; uniform sampler2D iChannel0; out vec4 o_;\n"
                "void mainImage(out vec4 c, in vec2 f);\nvoid main() { mainImage(o_, gl_FragCoord.xy); }\n")
        self.p = self.c.program(vertex_shader="#version 410 core\nin vec2 v; void main() { gl_Position = vec4(v, 0, 1); }", fragment_shader=head + text)
        self.v = self.c.vertex_array(self.p, self.c.buffer(np.array([-1, -1, 3, -1, -1, 3], "f4")), "v")
def lum(a):
    a = np.asarray(a).astype(float) / 255; a = np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4); return a @ [0.2126, 0.7152, 0.0722]
def contrast(im, a):
    """WCAG contrast of every cell with letters: its brightest letter pixels against the ground in and round it."""
    L = lum(im); out = []
    for y in range(3, sc.ROWS - 2):
        for x in range(2, sc.COLS - 2):
            box = np.s_[y * 33 - 4:y * 33 + 37, x * 16 - 4:x * 16 + 20]; cov = a[y * 33:y * 33 + 33, x * 16:x * 16 + 16]
            if cov.max() < 0.5: continue
            inner = L[y * 33:y * 33 + 33, x * 16:x * 16 + 16]; fg = inner[cov >= cov.max() * 0.95].mean(); ground = L[box][a[box] < 0.02]
            if ground.size: out.append((fg + 0.05) / (np.percentile(ground, 90) + 0.05))
    return np.array(out)
def main():
    out = pathlib.Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True); knobs = dict(a.split("=") for a in sys.argv[2:])
    sc.COLS, sc.ROWS = 189, 59; pic = Image.open(PICTURE).convert("RGB"); op = float(knobs.get("opacity", 0.14))
    d = daemon()
    try:
        c = sc.Client(d); c.run(0.4); scene(d); c.run(1.5)
        a = Shader(make.build(REGIONS, **knobs)); b = Shader(CHROME.read_text(), a.c); no = Shader(make.build(REGIONS, **{**knobs, "guard": 0}), a.c)
        def shot(name, wait=0.4):
            c.type(b"\x1b[I"); c.run(wait); f, cov = frame(c, pic, op); lit = a.run(f, c.pal); b.run(lit, c.pal).save(out / f"{name}.png")
            v = [contrast(i, cov) for i in (f, lit, no.run(f, c.pal))]
            print(f"{name:10s} contrast, worst 1% / median:  plain {np.percentile(v[0], 1):.2f} / {np.median(v[0]):.2f}   lit {np.percentile(v[1], 1):.2f} / {np.median(v[1]):.2f}   lit without room for letters {np.percentile(v[2], 1):.2f} / {np.median(v[2]):.2f}", flush=True)
        shot("quiet"); f, _ = frame(c, pic, op); b.run(f, c.pal).save(out / "before.png")
        for p in ("a", "b", "t2"): d.say(p, "work")
        shot("working", 1.0); d.say("c", "ask"); shot("blocked", 1.0); d.say("c", "y"); c.run(0.3); d.say("b", "finish"); shot("done", 0.6)
        d.look("glow=high"); d.say("a", "fail"); shot("high-error", 1.0)
        # The hard case: letters all over every lit part, 3 records turning, at the strongest glow and at his.
        wide = " ".join(w for w in TALK.split() if "\x1b" not in w)[:180].replace("'", ""); d.do("newtab", name="full", argv=["/bin/sh", "-c", f"for i in $(seq 58); do echo '{wide}'; done; exec cat"], cwd=str(d.dir)); d.say("a", "work"); c.run(0.5)
        shot("full-high", 1.0); d.look("glow=medium"); shot("full", 1.0)
    finally: d.close()
if __name__ == "__main__": main()
