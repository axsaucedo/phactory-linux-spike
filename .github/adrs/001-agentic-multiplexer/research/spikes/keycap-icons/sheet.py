"""Every icon of ph's own shader on a blank ground, and how far each is from the middle of where it stands.
  <the venv of make shader-check>/bin/python sheet.py          writes built/sheet.png and built/centring.md"""
import numpy as np
from PIL import Image
import window as W
sc = W.sc
ICONS = [*'123456789', 'new', 'automations', 'projects', 'by project', 'by tab', 'settings', 'keys', 'search', 'pin']
NUMBERS = [0, *range(1, 10), 10, 12]                                 # on a tab, closed and then open; 0 is a folder
CELLS = {23: (16, 33), 15: (11, 22)}
PITCH = lambda S: CELLS[S][0] * 2 + 6

class Sheet(sc.Shader):
    """The icons beside each other. glyph: with what is on a tile, and the numbers on the tabs."""
    def __init__(self, S, lit, glyph):
        w, h = CELLS[S]; keep = sc.ROOT; t = (W.ROOT / 'shader/phactory.glsl').read_text(); n = len(ICONS); k = len(NUMBERS)
        t = t[:t.index('void mainImage')] + f'''const int NUMBERS[{k}] = int[{k}]({', '.join(map(str, NUMBERS))});
void mainImage(out vec4 o, in vec2 p) {{
    CELL = vec2({w}.0, {h}.0); GLOW = 1.0; REACH = 1.0; LEVEL = 1.0; DRIFT = 0.0; SPAN = TURN * CELL.x; PAPER = vec3(0.0); ICONS = true;
    C1 = vec3(168., 112., 255.) / 255.; C2 = vec3(0., 176., 255.) / 255.; C3 = vec3(255., 94., 135.) / 255.;
    int i = int(p.x / {PITCH(S)}.0); vec2 at = vec2(float(i) * {PITCH(S)}.0 + 6.0, 6.0);
    o = vec4(i < {n} ? icon(vec3(0.0), p, at, i + 1, {lit}.0) : NUMBERS[(i - {n}) % {k}] > 0 ? tabIcon(vec3(0.0), p, at, i >= {n + k}, {'NUMBERS[(i - %d) %% %d]' % (n, k) if glyph else '100'}, {lit}.0) : folder(vec3(0.0), p, at, i >= {n + k}, {lit}.0), 1.0); }}'''
        if not glyph:
            a = 'on = ia(sdIcon(g, v / r, r) * r - w * 0.5, 0.0);'; assert a in t; t = t.replace(a, 'on = 0.0;')
        sc.ROOT = W.ROOT / 'tmp/keycaps/sheet'; (sc.ROOT / 'shader').mkdir(parents=True, exist_ok=True); (sc.ROOT / 'shader/phactory.glsl').write_text(t)
        try: super().__init__()
        finally: sc.ROOT = keep
        self.parts = self.parts[:1]
def draw(S, lit, glyph=True):
    return np.asarray(Sheet(S, lit, glyph).run(Image.new('RGB', (PITCH(S) * (len(ICONS) + 2 * len(NUMBERS)) + 6, S + 12)), [0] * 256)).astype(float)
def middle(a):
    """Of what is covered, right and down: a row half covered moves its edge by half a pixel."""
    out = []; a = a / max(a.max(), 1)
    for v in (a.max(axis=0), a.max(axis=1)):
        i = np.nonzero(v > .08)[0]; out.append((i[0] + 1 - v[i[0]] + i[-1] + v[i[-1]]) / 2)
    return np.array(out)
def off(S):
    a, b, out = draw(S, 1), draw(S, 1, False), {}; n, k, u = len(ICONS), len(NUMBERS), S / 23
    for i in range(n + 2 * k):
        cut = np.s_[6:6 + S, i * PITCH(S) + 6:i * PITCH(S) + 6 + S]; d = np.abs(a[cut] - b[cut]).max(axis=2)
        if i < n: out[ICONS[i]] = middle(d) - S / 2; continue
        what, m = ('closed', 'open')[(i - n) // k], NUMBERS[(i - n) % k]
        if m == 0: out[f'folder, {what}'] = middle((a[cut].max(axis=2) > 60) * 1.0) - S / 2
        else: out[f'{m} in the corner, {what}'] = middle(d) - np.array((10.0, 13.2)) * u
    return out
if __name__ == '__main__':
    OUT = W.HERE / 'built'; OUT.mkdir(exist_ok=True); rows = [draw(S, lit) for S in (23, 15) for lit in (1, 0)]
    wide = max(r.shape[1] for r in rows); im = Image.fromarray(np.vstack([np.pad(r, ((0, 0), (0, wide - r.shape[1]), (0, 0))) for r in rows]).astype('uint8'))
    im.resize((im.width * 2, im.height * 2), 0).save(OUT / 'sheet.png')
    all_ = [off(S) for S in (23, 15)]
    md = ['How far the middle of each is from where it should be, in pixels, right and down, as the shader draws it (`sheet.py`): a sign from the middle of its tile, a folder from the middle of its 2 cells, and a number from the middle of the room in its corner. What covers part of a pixel counts as that part.', '', '| | ' + 'at 23 | at 15 |', '|---|---|---|']
    for n in all_[0]: md.append(f'| {n} | ' + ' | '.join('{:+.1f}, {:+.1f}'.format(*(np.round(o[n], 1) + 0.0)) for o in all_) + ' |')
    for S, i in ((23, 0), (15, 1)): worst = max((float(abs(v)), n) for o in all_[i:i + 1] for n in o for v in o[n]); md += ['', f'The furthest at {S}: {worst[0]:.2f} pixels ({worst[1]}).']
    (OUT / 'centring.md').write_text('\n'.join(md) + '\n'); print('\n'.join(md))
