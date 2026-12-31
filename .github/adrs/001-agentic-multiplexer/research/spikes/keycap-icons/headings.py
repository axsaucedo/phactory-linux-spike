"""The three forms of a tab's heading beside a project's folder, closed and open: large, at real size, and in the sidebar by tab.
  <the venv of make shader-check>/bin/python headings.py       writes built/tab-icons.png and built/tab-icons-sidebar.png
HEADING in shader/phactory.glsl says which one ph draws."""
import numpy as np
from PIL import Image, ImageDraw
import built as B, window as W
sc = W.sc; NAMES = {2: 'B  a corner (built)', 1: 'A  a narrow tab, no feet', 3: 'C  the number on a tile'}
IS = 'const int HEADING = 2;'
def form(k): return () if k == 2 else ((IS, IS.replace('2', str(k))),)

class Forms(sc.Shader):
    """Rows: at rest, in front, after C-a. Columns: a folder and the numbers 3, 8 and 12, each closed and open."""
    def __init__(self, k):
        t = (W.ROOT / 'shader/phactory.glsl').read_text(); keep = sc.ROOT; assert IS in t
        t = t.replace(*form(k)[0]) if form(k) else t
        t = t[:t.index('void mainImage')] + '''const int NS[4] = int[4](0, 3, 8, 12);
void mainImage(out vec4 o, in vec2 p) {
    CELL = vec2(16.0, 33.0); GLOW = 1.0; REACH = 1.0; LEVEL = 1.0; DRIFT = 0.0; SPAN = TURN * CELL.x; PAPER = vec3(0.0); ICONS = true;
    C1 = vec3(168., 112., 255.) / 255.; C2 = vec3(0., 176., 255.) / 255.; C3 = vec3(255., 94., 135.) / 255.;
    int i = int(p.x / 40.0), k = int(p.y / 40.0), n = NS[i / 2]; vec2 at = vec2(i * 40 + 8, k * 40 + 8); bool open = (i & 1) == 1; float lit = k == 0 ? 0.0 : 1.0; HOT = k == 2 && n > 0;
    o = vec4(n == 0 ? folder(vec3(0.0), p, at, open, lit) : tabIcon(vec3(0.0), p, at, open, n, lit), 1.0); }'''
        sc.ROOT = W.ROOT / 'tmp/keycaps/forms'; (sc.ROOT / 'shader').mkdir(parents=True, exist_ok=True); (sc.ROOT / 'shader/phactory.glsl').write_text(t)
        try: super().__init__()
        finally: sc.ROOT = keep
        self.parts = self.parts[:1]
    def draw(self): return self.run(Image.new('RGB', (320, 120)), [0] * 256)

def main():
    forms = {k: Forms(k).draw() for k in NAMES}; d = W.Daemon(); bars = {}
    try:
        c = B.scene(d); d.look('icons=on group=tabs'); c.run(.6); y = next(y for y in range(1, sc.ROWS) if 'docs' in W.text(c, y)[:34])
        c.type(b'\x1b[<0;10;%dM\x1b[<0;10;%dm' % (y + 1, y + 1)); c.run(1.2); shaders = {k: B.Other(*form(k)) for k in NAMES}
        for k, sh in shaders.items(): bars[k] = Image.fromarray(np.asarray(sh.run(c.image(), c.pal))[:31 * W.CH, :36 * W.CW])
        d.look('group=projects'); c.run(.6); by = Image.fromarray(np.asarray(shaders[2].run(c.image(), c.pal))[:31 * W.CH, :36 * W.CW])
    finally: d.close()
    big, gap = 4, 40; w = 320 * big + gap + 320; h = 120 * big + 60; o = Image.new('RGB', (w, h * 3), (40, 40, 40)); t = ImageDraw.Draw(o)
    for i, (k, name) in enumerate(NAMES.items()):
        y = i * h; t.text((12, y + 14), name + '; at rest, in front, after C-a; a folder, 3, 8, 12, each closed and open', font=sc.font_[False], fill='white')
        o.paste(forms[k].resize((320 * big, 120 * big), 0), (0, y + 60)); o.paste(forms[k], (320 * big + gap, y + 60))
    o.save(B.OUT / 'tab-icons.png')
    a = Image.new('RGB', (4 * (bars[2].width + 20), bars[2].height + 50), (40, 40, 40)); t = ImageDraw.Draw(a)
    for i, (im, name) in enumerate([(bars[k], NAMES[k]) for k in NAMES] + [(by, 'by project, as it was')]):
        a.paste(im, (i * (im.width + 20), 50)); t.text((i * (im.width + 20) + 8, 10), name, font=sc.font_[False], fill='white')
    a.save(B.OUT / 'tab-icons-sidebar.png')
if __name__ == '__main__': main()
