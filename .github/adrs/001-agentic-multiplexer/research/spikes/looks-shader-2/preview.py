#!/usr/bin/env python3
"""The shader without a window: a headless client reads what ph sends, a small terminal draws the cells
with the font, and the shader runs on them off screen. For working on it, and for checks.
Needs: pip install moderngl pillow numpy pyte. Look at tmp/preview-*.png; the clips are real Ghostty."""
import pathlib, re, sys, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent / "tools"))
import moderngl, numpy as np, pyte
from PIL import Image, ImageDraw, ImageFont
from stage import HERE, TMP, Client, Stage
CW, CH = 16, 33
FONT = {b: ImageFont.truetype(str(pathlib.Path(f"~/Library/Fonts/MesloLGS NF {b}.ttf").expanduser()), 26) for b in ("Regular", "Bold")}

class Screen:
    def __init__(self, cols=120, rows=32):
        self.cols, self.rows = cols, rows
        self.s = pyte.Screen(cols, rows); self.st = pyte.ByteStream(self.s); self.pal = [0] * 256
    def feed(self, b):
        if b"\x1b]104" in b: self.pal = [0] * 256
        for m in re.finditer(rb"\x1b\]4((?:;\d+;#[0-9a-f]{6})+)\x1b\\", b):
            for i, c in re.findall(rb";(\d+);#([0-9a-f]{6})", m[1]): self.pal[int(i)] = int(c, 16)
        self.st.feed(re.sub(rb"\x1b\].*?(\x1b\\|\x07)|\x1b\[\d* q", b"", b, flags=re.S))
    def image(self):
        im = Image.new("RGB", (self.cols * CW, self.rows * CH)); d = ImageDraw.Draw(im)
        for y in range(self.rows):
            for x in range(self.cols):
                c = self.s.buffer[y][x]; fg = "#bbbbbb" if c.fg == "default" else "#" + c.fg if len(c.fg) == 6 else c.fg
                if c.bg != "default": d.rectangle((x * CW, y * CH, x * CW + CW - 1, y * CH + CH - 1), fill="#" + c.bg)
                if c.data.strip(): d.text((x * CW, y * CH + 25), c.data, font=FONT["Bold" if c.bold else "Regular"], fill=fg, anchor="ls")
                if c.underscore: d.rectangle((x * CW, y * CH + 29, x * CW + CW - 1, y * CH + 30), fill=fg)
        return im

class Shader:
    ctx = None
    def __init__(self, path=HERE / "phactory.glsl"):
        Shader.ctx = Shader.ctx or moderngl.create_standalone_context(require=410); self.c = Shader.ctx
        src = pathlib.Path(path).read_text()
        head = """#version 410 core
uniform vec3 iResolution; uniform float iTime, iTimeCursorChange; uniform vec4 iCurrentCursor; uniform vec3 iBackgroundColor; uniform vec3 iPalette[256]; uniform sampler2D iChannel0; out vec4 o_;
void mainImage(out vec4 c, in vec2 f);
void main() { mainImage(o_, vec2(gl_FragCoord.x, gl_FragCoord.y)); }
"""
        self.p = self.c.program(vertex_shader="#version 410 core\nin vec2 v; void main() { gl_Position = vec4(v, 0, 1); }", fragment_shader=head + src)
        self.v = self.c.vertex_array(self.p, self.c.buffer(np.array([-1, -1, 3, -1, -1, 3], "f4")), "v")
    def run(self, im, pal, bg=(0, 0, 0)):
        t = self.c.texture(im.size, 3, im.tobytes(), alignment=1); t.use(0)
        f = self.c.simple_framebuffer(im.size, 3); f.use()
        put = lambda k, v: k in self.p and setattr(self.p[k], "value", v)
        put("iResolution", (*im.size, 1.0)); put("iCurrentCursor", (0, 0, 0, 0)); put("iBackgroundColor", bg)
        put("iPalette", [((v >> 16) / 255, (v >> 8 & 255) / 255, (v & 255) / 255) for v in pal])
        self.v.render(); out = Image.frombytes("RGB", im.size, f.read(alignment=1)); t.release(); f.release()
        return out

def settle(c, scr, t):
    e = time.time() + t
    while time.time() < e:
        f = c.frame(max(0.001, e - time.time()))
        if f: scr.feed(f)

def main():
    s = Stage("prev", window=False); sh = Shader(); scr = Screen()
    try:
        c = Client(s); settle(c, scr, 0.4); s.scene(); s.fx("turn=1"); s.states(); settle(c, scr, 1.0)
        def shot(name, knobs="", crop=None, wait=0.2):
            if knobs: s.fx(knobs)
            settle(c, scr, wait); im = sh.run(scr.image(), scr.pal); im = im.crop(crop) if crop else im; im.save(TMP / f"preview-{name}.png"); return im
        if len(sys.argv) > 1: shot("one", " ".join(sys.argv[1:])); return
        W_, H_ = scr.cols * CW, scr.rows * CH
        shot("all")
        def sheet(name, sets, crop):
            ims = [shot("x", k, crop) for k in sets]; h = sum(i.height + 10 for i in ims); o = Image.new("RGB", (ims[0].width, h), "#222"); y = 0
            for i in ims: o.paste(i, (0, y)); y += i.height + 10
            o.save(TMP / f"preview-{name}.png")
        sheet("tabs", [f"tabs={i} bar={2 if i == 11 else 1}" for i in range(1, 12)], (0, 0, W_, 90)); s.fx("tabs=1 bar=1")
        sheet("marks", [f"work={i}" for i in range(1, 6)], (0, 0, W_, 16 * CH)); s.fx("work=3")
        sheet("border", [f"border={i}" for i in range(1, 6)], (0, 0, W_, 18 * CH)); s.fx("border=1")
        sheet("status", [f"status={i}" for i in range(1, 4)], (0, H_ - 120, W_, H_)); s.fx("status=1")
        sheet("glow", [f"glow={i}" for i in range(4)], (0, 0, W_, 200)); s.fx("glow=2")
        s.do("popup"); settle(c, scr, 0.4); sheet("popup", [f"popup={i}" for i in range(1, 4)], (0, 0, W_, H_)); s.do("popup")
        shot("cells", "look=1 tabs=1"); shot("cells2", "look=1 tabs=7 status=2")
    finally: s.close()
if __name__ == "__main__": main()
