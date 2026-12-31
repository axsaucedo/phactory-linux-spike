"""The icons as they are built into ph: its own daemon, its cells drawn as pixels, its shader run over them.
  <the venv of make shader-check>/bin/python built.py          pictures of one window, into built/
What was tried on the way and not chosen (frosted-colour, tab-heading, switch, narrow) was drawn by this file as it was in da4f661."""
import numpy as np
from PIL import Image
import window as W
sc = W.sc; CW, CH = W.CW, W.CH
OUT = W.HERE / 'built'; TURN = 0

def scene(d):
    """Twelve tabs, the first in front. By project: shop is pinned and open, infra pinned with nothing open, api open,
    web closed with one that waits, docs with one that failed."""
    sc.ROWS = 40; c = W.Client(d); c.run(.4)
    for f in ('shop', 'infra', 'api', 'web', 'docs'): (d.dir / f / '.git').mkdir(parents=True, exist_ok=True)
    d.agent('newtab', 'a', 'shop'); d.do('kill', pane='p1'); d.agent('split', 'b', pane='a', data='h')
    for n, f in (('t2', 'api'), ('t3', 'web'), ('t4', 'web'), ('t5', 'docs')): d.agent('newtab', n, f)
    d.do('newtab', name='u', argv=['/bin/sh'], cwd='/usr')
    d.do('focus', pane='a'); d.do('look', text='', argv=[f'pin={d.dir / f}' for f in ('shop', 'infra')])
    d.look('sidebar=on width=34 colours=always'); c.run(.5)
    for p, s in (('a', 'the cart loses its discount'), ('b', 'work'), ('t2', 'finish'), ('t3', 'ask'), ('t5', 'fail')): d.say(p, s)
    c.run(1); y = next(y for y in range(1, sc.ROWS) if W.text(c, y)[1:].lstrip(' \u25b8\u25be').startswith('web'))
    c.type(b'\x1b[<0;10;%dM\x1b[<0;10;%dm' % (y + 1, y + 1)); c.run(7)                       # past the breaths of the one that waits
    return c

class Other(sc.Shader):
    """ph's shader with something in it another way."""
    def __init__(self, *changes):
        t = (W.ROOT / 'shader/phactory.glsl').read_text(); keep = sc.ROOT
        for a, b in changes: assert t.count(a) == 1, a; t = t.replace(a, b)
        sc.ROOT = W.ROOT / 'tmp/keycaps/other'; (sc.ROOT / 'shader').mkdir(parents=True, exist_ok=True); (sc.ROOT / 'shader/phactory.glsl').write_text(t)
        try: super().__init__()
        finally: sc.ROOT = keep
    def run(self, *a, **k): self.c.__enter__(); return super().run(*a, **k)

DRAWN = ('    if (g == 20) return min(L(-1., .42', """    if (g == 31) return min(O(-.10, 0., .58), L(.50, -.62, .50, .62));
    if (g == 32) return min(A(0., -.50, .50, 225., 128.), A(0., .50, .50, 45., 128.));
    if (g == 33) return min(min(L(-.46, -1., -.46, 1.), A(.04, -.48, .52, 0., 90.)), min(L(-.46, -1., .04, -1.), L(-.46, .04, .04, .04)));
    if (g == 20) return min(L(-1., .42""")
DRAW = ('        if (g == 18 || g == 19) return tile(', '        if (g == 18 || g == 19) return icon(col, p, at, row == 4 ? 31 : row == 36 ? 32 : row == 5 ? 33 : 16, lit);\n        if (g == 18 || g == 19) return tile(')

def main():
    d = W.Daemon()
    try:
        c = scene(d); OUT.mkdir(exist_ok=True); sh = Other()
        def shot(sh, look=None, turn=0, cells=None):
            if look: d.look(look); c.run(.6)
            pal = list(c.pal); pal[34] = turn << 8 | 255; buf = c.screen.buffer; was = {y: dict(buf[y]) for y in range(sc.ROWS)}
            if cells: cells(buf)
            a = np.asarray(sh.run(c.image(), pal))
            for y, r in was.items(): buf[y].update(r)
            return a
        for g in ('projects', 'tabs'):
            for i, k in enumerate(('off', 'on')): Image.fromarray(shot(sh, f'icons={k} group={g}')).save(OUT / f'{i}-{k}-{g}.png')
        # At rest, after C-a with the letters of the terminal's font, and with letters drawn as the signs are.
        drawn = Other(DRAWN, DRAW); d.look('icons=on group=projects'); c.run(.4); rest = shot(sh); c.type(b'\x01'); c.run(.3); wait, own = shot(sh), shot(drawn)
        d.look('icons=off'); c.run(.3); off = shot(sh); c.type(b'\x1b[27u'); c.run(.3)
        rows = lambda a, w: np.vstack([a[:6 * CH, :w * CW], a[34 * CH:38 * CH, :w * CW]])
        gap = lambda a: np.pad(a, ((0, 0), (0, 8), (0, 0)), constant_values=60)
        Image.fromarray(np.hstack([gap(rows(a, w)) for a, w in ((rest, 60), (wait, 60), (own, 34), (off, 34))])).save(OUT / 'prefix.png')
        # The search, begun and with something typed; the narrow width; and the overview, which has the same rows.
        d.look('icons=on group=projects'); c.type(b'\x01m'); c.run(.4); c.type(b'/'); c.run(1); a = shot(sh); c.type(b'web'); c.run(.6); b = shot(sh)
        c.type(b'\x1b[27u'); c.run(.2); c.type(b'\x1b[27u'); c.run(.2); d.look('width=22'); c.run(.6); n = shot(sh); d.look('width=34'); c.run(.6)
        Image.fromarray(np.hstack([gap(x[:30 * CH, :w * CW]) for x, w in ((a, 35), (b, 35), (n, 23))])).save(OUT / 'search-and-narrow.png')
        c.type(b'\x01w'); c.run(1); Image.fromarray(shot(sh)).save(OUT / 'overview.png'); c.type(b'\x1b[27u'); c.run(.3)
    finally: d.close()
if __name__ == '__main__': main()
