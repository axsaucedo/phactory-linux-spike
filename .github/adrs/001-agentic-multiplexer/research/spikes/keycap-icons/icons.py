"""The icons as pixels, at the exact size they are shown. Every shape is a distance, as in shader/phactory.glsl
and src/marks.rs, and a pixel is the mean of 64 points in it. Nothing is drawn large and made smaller."""
import numpy as np

C1, C2, C3 = (np.array(c) / 255 for c in ((168, 112, 255), (0, 176, 255), (255, 94, 135)))    # look::THEMES[0], purple
CW, CH, SPAN = 16, 33, 56 * 16                                                                 # a cell in pixels
WHITE, BLACK = np.ones(3), np.zeros(3)

def cycle(k):
    """look::cycle, and `cycle` in the shader."""
    k = (np.asarray(k, float) % 1.0)[..., None] * 3
    u = k % 1; u = u * u * (3 - 2 * u)
    return np.where(k < 1, C1 + (C2 - C1) * u, np.where(k < 2, C2 + (C3 - C2) * u, C3 + (C1 - C3) * u))
def field(x, y, drift=0.0): return cycle(drift + (np.asarray(x) + np.asarray(y)) / SPAN)
def mix(a, b, u): return a + (b - a) * u

# ---- glyphs: lines in a box from -1 to 1 -----------------------------------------------------------------------
def arc(cx, cy, r, a, b, n=20, ry=None):
    """From angle a to b in degrees, 0 to the right, 90 down."""
    t = np.radians(np.linspace(a, b, n)); return [(cx + r * np.cos(v), cy + (ry or r) * np.sin(v)) for v in t]
def gear(teeth):
    out = [arc(0, 0, .58, 0, 360, 33)]
    return out + [[(.66 * np.cos(a), .66 * np.sin(a)), (np.cos(a), np.sin(a))] for a in np.arange(teeth) * 2 * np.pi / teeth + np.pi / teeth * (teeth % 4 == 2)]
SIX = [[(.34, -1), (-.10, -.62), (-.44, -.10), (-.55, .40)], arc(0, .43, .56, 0, 360, 33)]
GLYPHS = {
    'new': [[(-1, 0), (1, 0)], [(0, -1), (0, 1)]],
    'auto': [arc(0, 0, 1, 0, 360, 41), [(0, -.55), (0, .04), (.42, .30)]],
    'projects': [[(-1, .78), (-1, -.74), (-.28, -.74), (.04, -.40), (1, -.40), (1, .78), (-1, .78)]],
    'project': [[(-.36, -.64), (.36, -.64)], arc(.36, 0, .64, -90, 90), [(.36, .64), (-.36, .64)], arc(-.36, 0, .64, 90, 270)],
    'settings': gear(8),
    'keys': [arc(0, -.48, .52, 180, 385) + [(.12, .10), (0, .38)], [(0, .98), (0, 1)]],
    '1': [[(-.25, -.58), (.25, -1), (.25, 1)]],
    '2': [arc(0, -.46, .54, 190, 390) + [(-.57, 1), (.57, 1)]],
    '3': [arc(-.02, -.50, .50, 205, 450) , arc(-.02, .46, .54, 270, 515)],
    '4': [[(.28, 1), (.28, -1), (-.64, .42), (.64, .42)]],
    '5': [[(.49, -1), (-.45, -1), (-.53, -.10)] + arc(-.05, .42, .58, 228, 500)],
    '6': SIX, '7': [[(-.58, -1), (.58, -1), (-.18, 1)]],
    '8': [arc(0, -.52, .46, 0, 360, 29), arc(0, .45, .55, 0, 360, 33)],
    '9': [[(-x, -y) for x, y in l] for l in SIX],
}
GLYPHS['tab'] = GLYPHS['project']
KNOB = {'project': -.36, 'tab': .36}                                 # the full end of the switch
ENTRIES = ['new', 'auto', 'projects', 'project', 'tab', 'settings', 'keys']
DIGITS = list('123456789')
ALL = ENTRIES + DIGITS

def glyph(name, x, y, cx, cy, box, w):
    """How far a point is outside of the glyph: box and w, the width of its line, in pixels."""
    lines, r = GLYPHS[name], (box - w) / 2
    if name == 'settings' and box < 9.5: lines = gear(6)
    if name.isdigit(): x = cx + (x - cx) / .86                       # a digit is narrower than it is high
    d = np.full(x.shape, 1e9)
    for l in lines:
        for (ax, ay), (bx, by) in zip(l, l[1:]):
            px, py, dx, dy = x - cx - ax * r, y - cy - ay * r, (bx - ax) * r, (by - ay) * r
            u = np.clip((px * dx + py * dy) / max(dx * dx + dy * dy, 1e-9), 0, 1)
            d = np.minimum(d, np.hypot(px - dx * u, py - dy * u) - w / 2)
    if name in KNOB: d = np.minimum(d, np.hypot(x - cx - KNOB[name] * r, y - cy) - .64 * r)
    return d

def rounded(x, y, l, t, r, b, rad):
    dx, dy = np.abs(x - (l + r) / 2) - (r - l) / 2 + rad, np.abs(y - (t + b) / 2) - (b - t) / 2 + rad
    return np.hypot(np.maximum(dx, 0), np.maximum(dy, 0)) + np.minimum(np.maximum(dx, dy), 0) - rad

# ---- a picture --------------------------------------------------------------------------------------------------
REST, PALE = .5, .3                          # DIMMED in the shader; and paler, or the theme's pink at half is the red of an error
class Art:
    """A cap of S pixels in the middle of a picture with M more round it. All colours are premultiplied."""
    SS = 8
    def __init__(self, S, M, at=(0, 0), drift=0.0, lit=True):
        self.S, self.M, n = S, M, S + 2 * M
        g = (np.arange(n * self.SS) + .5) / self.SS - M
        self.x, self.y = np.meshgrid(g, g)
        p = np.arange(n) + .5
        self.px, self.py = np.meshgrid(p - M, p - M)
        self.at, self.drift, self.lit = at, drift, lit
        self.c = self.turned(0)
        self.rgb, self.a = np.zeros((n, n, 3)), np.zeros((n, n))
    def turned(self, k):
        c = field(self.px + self.at[0], self.py + self.at[1], self.drift + k)
        return c if self.lit else mix(c, WHITE, PALE)
    def cov(self, d):
        """How much of each pixel is where d < 0."""
        n, s = self.S + 2 * self.M, self.SS
        return (d < 0).reshape(n, s, n, s).mean(axis=(1, 3))
    def mean(self, v):
        n, s = self.S + 2 * self.M, self.SS
        return v.reshape(n, s, n, s).mean(axis=(1, 3))
    def over(self, colour, a):
        a = np.clip(a, 0, 1); self.rgb = self.rgb * (1 - a[..., None]) + colour * a[..., None]; self.a = self.a * (1 - a) + a
    def light(self, colour, a):
        """Added, as `shine`: a glow has no body."""
        far = np.maximum(np.maximum(-self.px, self.px - self.S), np.maximum(-self.py, self.py - self.S))
        a = (np.clip(a, 0, 1) * np.clip((self.M - far) / 4, 0, 1))[..., None]; self.rgb = np.clip(self.rgb + colour * a * (1 - self.rgb * .6), 0, 1); self.a = np.maximum(self.a, a[..., 0])
    def cut(self, a): self.rgb = self.rgb * (1 - a[..., None]); self.a = self.a * (1 - a)
    def round(self, i, r, dy=0): return rounded(self.x, self.y, i, i, self.S - i, self.S - i + dy, r)
    def glyph(self, name, box, w, cx=None, cy=None): m = self.S / 2; return self.cov(glyph(name, self.x, self.y, m if cx is None else cx, m if cy is None else cy, box, w))

def deep(a, name, lit):
    """The reference: rim, dark body, inner shadow, a tile behind, a light tile in front, a dark glyph."""
    S, u, r = a.S, a.S / 23, a.S * .27
    rim = 2 if S > 40 else 1.5 if S > 18 else 1
    sd, body = a.round(0, r), a.cov(a.round(0, r))
    a.over(mix(BLACK, a.c, .20), body)
    a.over(BLACK, body * a.mean(np.exp(-np.maximum(-sd - rim, 0) / (2.2 * u))) * .75)            # the shadow inside the rim
    down = np.clip(a.py / S, 0, 1)
    ring = a.cov(np.abs(sd + rim / 2) - rim / 2)
    a.over(mix(a.c, WHITE, (.55 * (1 - down) ** 1.5)[..., None]) * mix(1, .62, down)[..., None], ring)
    # The tile in front, and so its glyph, is in the middle, and the one behind looks out. Before, the middle was
    # that of both together, and every glyph was 1.5 pixels too far left and too low.
    t = round(12 * u); t += (S - t) % 2; o = max(round(2 * u), 1); l = top = (S - t) // 2
    a.over(mix(BLACK, a.c, .50), a.cov(rounded(a.x, a.y, l + o, top - o, l + o + t, top - o + t, 3 * u)))
    tile = a.cov(rounded(a.x, a.y, l, top, l + t, top + t, 3 * u))
    a.over(BLACK, a.cov(rounded(a.x, a.y, l - .6, top - .6, l + t + 1, top + t + 1, 3.4 * u)) * .45)
    a.over(mix(a.c, WHITE, mix(.72, .42, np.clip((a.py - top) / t, 0, 1))[..., None]), tile)
    a.over(mix(BLACK, a.c, .16), a.glyph(name, t - max(3.4 * u, 2), max(1.7 * u, 1.2), l + t / 2, top + t / 2))

def liquid(a, name, lit):
    """A drop: nothing in the middle, the colour bent at the edge, two lights on opposite corners."""
    S, u, r = a.S, a.S / 23, a.S * .38
    sd = a.round(0, r); body = a.cov(sd); deep_ = np.maximum(-a.mean(sd), 0)
    a.over(mix(BLACK, a.c, .30), body * .55)
    bend = np.exp(-deep_ / (2.6 * u))
    a.over(a.turned(.10), body * bend * .80)                                                      # what an edge of glass shows is from beside it
    n = np.hypot(a.px - S / 2, a.py - S / 2) + 1e-6
    way = ((a.px - S / 2) * -.62 + (a.py - S / 2) * -.78) / n
    rim = a.cov(np.abs(sd + .75 * u) - .75 * u)
    a.over(WHITE, rim * np.clip(way, 0, 1) ** 2.2 * .95)
    a.over(WHITE, rim * np.clip(-way, 0, 1) ** 4 * .70)
    a.over(WHITE, body * a.mean(np.exp(-((a.y - 4.2 * u) / (1.6 * u)) ** 2) * (np.abs(a.x - S / 2) < S * .24)) * .16)
    a.over(mix(a.c, WHITE, .88), a.glyph(name, 12.5 * u, max(2.1 * u, 1.5)))

def flat(a, name, lit):
    """A rim of one point, a breath of colour in it, the glyph."""
    S, u, r = a.S, a.S / 23, a.S * .26
    rim = 2 if S > 40 else 1.5 if S > 18 else 1
    sd = a.round(0, r); down = np.clip(a.py / S, 0, 1)
    a.over(a.c, a.cov(sd) * mix(.26, .10, down))
    a.over(mix(a.c, WHITE, (.35 * (1 - down) ** 3)[..., None]), a.cov(np.abs(sd + rim / 2) - rim / 2) * .85)
    a.over(mix(a.c, WHITE, .55), a.glyph(name, 13 * u, max(2 * u, 1.5)))

def frosted(a, name, lit):
    """A soft filled square. The glyph is a hole in it, so what is behind shows."""
    S, u = a.S, a.S / 23
    a.over(mix(a.c, WHITE, mix(.30, .0, np.clip(a.py / S, 0, 1))[..., None]) * .92, a.cov(a.round(0, S * .27)))
    a.cut(a.glyph(name, 14 * u, max(2.4 * u, 1.7)))

def neon(a, name, lit):
    """ph's own line, bent into a square: two sharp pixels, the light of `halo`."""
    S, u = a.S, a.S / 23
    w = 2 if S > 18 else 1.5
    if S > 40: w = 4
    if S < 13: w = 1
    sd = a.round(0, S * .26); d = np.abs(sd + w / 2); g = a.glyph(name, 12 * u if S > 13 else 7, max(2 * u, 1.4))
    if lit: a.light(a.c, a.mean(np.exp(-d / 2.2) * .24 + np.exp(-d * d / 90) * .07) * 1.5)
    a.over(a.c, a.cov(d - w / 2))
    a.over(mix(a.c, WHITE, .30), g)

def key(a, name, lit):
    """A key of a real keyboard: a face, and the side of it that shows below."""
    S, u, r = a.S, a.S / 23, a.S * .22
    lip = max(round(4 * u), 2)
    a.over(a.c * .62, a.cov(a.round(0, r)))
    face = rounded(a.x, a.y, 0, 0, S, S - lip, r)
    a.over(mix(BLACK, a.c, mix(.36, .22, np.clip(a.py / S, 0, 1))[..., None]), a.cov(face))
    w = max(round(1 * u), 1)
    a.over(mix(a.c, WHITE, .35), a.cov(np.abs(face + w / 2) - w / 2) * np.clip(1.15 - a.py / S * 1.5, .22, 1))
    a.over(mix(a.c, WHITE, .75), a.glyph(name, 12 * u, max(2 * u, 1.5), None, (S - lip) / 2))

def rise(a, name, lit):
    """As ph's tabs: a line runs under each, and rises over the one in front."""
    S, u = a.S, a.S / 23
    w = 4 if S > 40 else 2 if S > 18 else 1.5 if S > 13 else 1
    g = a.glyph(name, 13 * u, max(2.1 * u, 1.5), None, S / 2)
    if lit:
        r = S * .30
        d = rounded(a.x, a.y, 1.5 * u, 0, S - 1.5 * u, S + 9 * u, r) + w / 2
        line = np.where(a.y < S - w, np.abs(d), 1e9)
        foot = np.maximum(np.abs(a.y - (S - w / 2)) , np.maximum(np.abs(a.x - S / 2) - S / 2, -(np.abs(a.x - S / 2) - S / 2 + 1.5 * u)))
        line = np.minimum(line, foot)
        up = np.clip(1 - a.py / S, 0, 1)
        a.over(a.c, a.cov(np.maximum(d, a.y - S)) * up * up * .30)
        a.light(a.c, a.mean(np.exp(-np.minimum(line, 99) / 2.2) * .24) * 1.4 * (a.py < S))
        a.over(a.c, a.cov(line - w / 2))
    else: a.over(a.c, a.cov(np.maximum(np.abs(a.y - (S - w / 2)) - w / 2, np.abs(a.x - S / 2) - S / 2)))
    a.over(mix(a.c, WHITE, .40), g)

def bare(a, name, lit):
    """The glyph and nothing else, as the logos of the tools are."""
    u = a.S / 23
    a.over(mix(a.c, WHITE, .15), a.glyph(name, 18 * u if name != 'keys' else 19 * u, max(2.6 * u, 1.7)))

SETS = {'deep': deep, 'liquid': liquid, 'flat': flat, 'frosted': frosted, 'neon': neon, 'key': key, 'rise': rise, 'bare': bare}
def icon(kind, name, S=23, lit=True, M=9, at=(0, 0), drift=0.0):
    """RGBA, premultiplied, 0 to 1, S + 2M pixels each way. at: where its corner is in the window."""
    a = Art(S, M, at, drift, lit); SETS[kind](a, name, lit)
    return np.dstack([a.rgb * (1 if lit else REST), a.a])
def onto(im, pic, x, y):
    """Laid over im (h, w, 3; 0 to 1) in place."""
    h, w = pic.shape[:2]; t, l = max(-y, 0), max(-x, 0); b, r = min(h, im.shape[0] - y), min(w, im.shape[1] - x)
    p = pic[t:b, l:r]; at = im[y + t:y + b, x + l:x + r]; at[:] = at * (1 - p[..., 3:]) + p[..., :3]
