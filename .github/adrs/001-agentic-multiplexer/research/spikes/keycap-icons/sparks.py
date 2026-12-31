"""A press of an icon, frame by frame, with ph's own shader on what ph sends: into built/. Above as it is, below with
the icon also going down by 2 pixels for a moment, which is not built.
  <the venv of make shader-check>/bin/python sparks.py"""
import numpy as np
from PIL import Image
import window as W
from built import Other, scene, OUT
sc = W.sc; CW, CH = W.CW, W.CH
TIMES = (0, 40, 100, 180, 280, 400)
DOWN = '''float pressed(vec2 at) {
    int how = W(PICK + 3); vec2 c = ORG + vec2(hi12(W(PICK)), lo12(W(PICK))) * CELL; float t = age(how >> 8);
    return (how & 35) == 32 && abs(at.x - c.x) < CELL.x && at.y >= c.y && at.y < c.y + CELL.y ? (t < 110.0 ? 2.0 : t < 180.0 ? 1.0 : 0.0) : 0.0;
}
vec3 icon(vec3 col, vec2 p, vec2 at, int g, float lit) {
    at.y += pressed(at);'''
def frames(sh, im, pal, x0, y0, w, h):
    out = []
    for ms in TIMES:
        p = list(pal); p[17] = ((pal[251] >> 8) * 4 + ms) & 0xffffff
        a = np.asarray(sh.run(im, p))[y0:y0 + h, x0:x0 + w]; out.append(np.pad(np.kron(a, np.ones((2, 2, 1), 'uint8')), ((0, 8), (0, 8), (0, 0)), constant_values=60))
    return np.hstack(out)
def main():
    d = W.Daemon()
    try:
        c = scene(d); plain = Other(); down = Other(('vec3 icon(vec3 col, vec2 p, vec2 at, int g, float lit) {', DOWN), ('vec3 folder(vec3 col, vec2 p, vec2 at, bool open, int n, float lit) {\n', 'vec3 folder(vec3 col, vec2 p, vec2 at, bool open, int n, float lit) {\n    at.y += pressed(at);\n'))
        def press(x, y, then):
            c.type(b'\x1b[<0;%d;%dM\x1b[<0;%d;%dm' % (x + 1, y + 1, x + 1, y + 1)); c.run(.05); got = c.image(), list(c.pal); assert got[1][251] & 32, 'no sparks'
            c.run(.7); assert c.pal[248:252] == [0] * 4; c.type(then); c.run(.5); return got
        def strip(name, got, *at): Image.fromarray(np.vstack([frames(s, *got, *at) for s in (plain, down)])).save(OUT / name)
        strip('press-entry.png', press(8, 3, b'\x1b[27u'), 0, CH, 12 * CW, 5 * CH)
        strip('press-folder.png', press(3, 9 + 3, b''), 0, 9 * CH, 12 * CW, 5 * CH)
        t = (c.pal[40 + 4] >> 12); strip('press-tab.png', press(t + 4, 0, b'\x1b1'), (t - 5) * CW, 0, 14 * CW, 4 * CH)
    finally: d.close()
if __name__ == '__main__': main()
