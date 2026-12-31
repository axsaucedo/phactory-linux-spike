"""Two claims of the page, tried on ph's own shader: that it can draw the caps with no picture (liquid.glsl), and
that it gives a picture in the neon hue the colours of its place, as it does for a prompt."""
import time
import numpy as np
from PIL import Image
import icons as I, window as W
sc = W.sc
NUMBER = dict(new=10, auto=11, projects=12, project=13, tab=14, settings=15, keys=16, **{str(i): i for i in range(1, 10)})
MID = 17                                         # MARKY in the shader: where marks and logos have their middle

class Shader(sc.Shader):
    """ph's, with `more` before mainImage and `call` as the last thing its second part does."""
    def __init__(self, more, call):
        real = W.ROOT / 'shader/phactory.glsl'; t = real.read_text(); keep = sc.ROOT
        i = t.index('void mainImage'); j = t.rindex('    fragColor = vec4(col, rawA.a);')
        sc.ROOT = W.ROOT / 'tmp/keycaps'; (sc.ROOT / 'shader').mkdir(parents=True, exist_ok=True)
        (sc.ROOT / 'shader/phactory.glsl').write_text(t[:i] + more + t[i:j] + '#if PART == 2\n' + call + '#endif\n' + t[j:])
        super().__init__(); sc.ROOT = keep

def drawn(shot):
    im, side, tabs, turn, raw, pal = shot
    call = ''.join(f'    if (abs(p.x - {x*16+(4 if y else 1)+11.5}) < 13.0 && abs(p.y - {y*33+MID}.5) < 13.0) col = cap(col, p - vec2({x*16+(4 if y else 1)+11.5}, {y*33+MID}.5), 23.0, p, {NUMBER[k]}, {str(lit).lower()});\n' for k, x, y, lit in side + tabs)
    a, b = sc.Shader(), Shader((W.HERE / 'liquid.glsl').read_text(), call)
    def ms(s):
        out = []
        for _ in range(60): t = time.perf_counter(); s.run(raw, pal); out.append(time.perf_counter() - t)
        return float(np.median(out) * 1000)
    return np.asarray(b.run(raw, pal)).astype(float) / 255, ms(a), ms(b)

def hued(shot, kind, turn=None, lit=True):
    """The sidebar's icons sent as pictures in the neon hue, brightness for brightness, and coloured by `neon()`."""
    im, side, tabs, _, raw, pal = shot
    pal = list(pal); a = np.asarray(raw).astype(float) / 255; hue = np.array([184, 44, 255]) / 255
    if turn is not None: pal[34] = turn << 8 | 255
    real = I.field; I.field = lambda x, y, d=0.0: np.ones(np.shape(np.asarray(x) + np.asarray(y)) + (3,)) * hue
    for k, x, y, _ in side:
        p = I.icon(kind, k, 23, True, 9); I.onto(a, p, x * 16 + 4 - 9, y * 33 + MID - 11 - 9)
    I.field = real
    pal[105] |= 4                                # the first pane, the sidebar, has neon in it
    for _, _, y, _ in side: pal[16 + 202 + y // 24] |= 1 << y % 24
    return np.asarray(sc.Shader().run(Image.fromarray((a * 255).round().astype('uint8')), pal)).astype(float) / 255
