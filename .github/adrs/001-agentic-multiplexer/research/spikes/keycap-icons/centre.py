"""How far the middle of each glyph of icons.py is from the middle of its cap, in pixels, right and down: python centre.py [kind]"""
import sys
import numpy as np
import icons as I
def off(kind, name, S):
    """The part of each pixel that Art.glyph covers, as sheet.py measures the shader's."""
    got = []; real = I.Art.glyph
    I.Art.glyph = lambda self, *a, **k: got.append(real(self, *a, **k)) or got[-1]
    I.icon(kind, name, S); I.Art.glyph = real; a = got[-1] / got[-1].max(); out = []
    for v in (a.max(axis=0), a.max(axis=1)):
        i = np.nonzero(v > .08)[0]; out.append((i[0] + 1 - v[i[0]] + i[-1] + v[i[-1]]) / 2 - 9 - S / 2)
    return out
for kind in sys.argv[1:] or I.SETS:
    for S in (23, 15): print(f'{kind} {S}:', '  '.join('{} {:+.1f},{:+.1f}'.format(n, *(v + 0.0 for v in np.round(off(kind, n, S), 1))) for n in I.ALL))
