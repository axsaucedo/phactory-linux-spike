#!/usr/bin/env python3
"""Any picture to a shader that lights its bright parts: bright.py PICTURE out.glsl [knob=value...]    No hand work.
What it finds, from the picture alone:
  bright   brighter than what is round it, and bright and colourful enough: lines, lamps, rims. A flat bright area is not
  halo     the light those parts would throw round them, in their own colours, small and smooth (HALO points wide)
  path     for each bright part, how far along it a place is, so that light can run along a line and never across one
The shader works out `bright` itself at full sharpness from the frame, so only halo and path go into it, as numbers.
Knobs of the finding:  share=0.18    how much of the picture counts as bright. Fewer: only the strongest lines
                       detail=0.025  how far "round it" reaches, in widths of the picture
                       bloom=0.014   how far the halo reaches, in widths of the picture
Knobs of the light:    opacity=0.14 treat=3 lift=1 guard=1 eyes=0 path=192 (points of `path` across: more is finer, and slower to load)      treat (second iteration): 0 nothing 1 breath 2 embers 3 current 4 characters 5 dots
The third iteration:   lift, guard, breath=1, top=0.205 (the ceiling: nothing of the picture gets brighter than this, of 1),
                       marks=0 (1: the muzzle, eyes and records in regions-dj.txt, which belong to one picture only)"""
import heapq, pathlib, re, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
HERE = pathlib.Path(__file__).resolve().parent
KNOBS = dict(share=0.18, detail=0.025, bloom=0.014, opacity=0.14, treat=3, lift=1.0, guard=1, eyes=0, path=192, breath=1, marks=1, top=0.205)
PASSES = {4: "wallpaper-iter3.glsl", 1: "wallpaper-2.glsl", 2: "wallpaper-3.glsl", 3: "wallpaper.glsl"}   # what each round of this iteration looked like; the last is the one to use
HALO = 72                       # points across
WAVE = 0.55                     # one round of the light along a line, in widths of the picture
RAMP = " .:-~=+*xo%#@"          # by how much ink they have; then the four that follow an edge
EDGES = "-/|\\"

def blur(a, s):
    """A Gaussian of `s` pixels, edges repeated."""
    h, w = a.shape[:2]; n = int(3 * s) + 1; more = (1,) * (a.ndim - 2)
    b = np.pad(a, [(n, n), (n, n)] + [(0, 0)] * (a.ndim - 2), mode="edge")
    g = np.exp(-2 * (np.pi * s) ** 2 * (np.fft.rfftfreq(b.shape[1])[None] ** 2 + np.fft.fftfreq(b.shape[0])[:, None] ** 2))
    return np.fft.irfft2(np.fft.rfft2(b, axes=(0, 1)) * g.reshape(g.shape + more), s=b.shape[:2], axes=(0, 1))[n:n + h, n:n + w]
def step(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def small(a, w, h): return np.stack([np.asarray(Image.fromarray(c.astype("f4")).resize((w, h), Image.BOX)) for c in np.moveaxis(np.atleast_3d(a), 2, 0)], 2)

def find(path, share, detail, bloom):
    im = np.asarray(Image.open(path).convert("RGB")).astype(float) / 255; h, w = im.shape[:2]
    top = im.max(2); v = 0.7 * top + 0.3 * im @ [0.2126, 0.7152, 0.0722]       # neon blue is dark by luminance and still a light
    near = blur(v, w * detail); score = (v - 0.85 * near) * (0.5 + 0.5 * top); cut = float(np.quantile(score, 1 - share))
    bright = step(cut - 0.03, cut + 0.07, score) * step(0.25, 0.5, top); lit = im * bright[..., None]
    halo = blur(lit, w * bloom) + 0.8 * blur(lit, w * bloom * 3.2)
    return im, bright, near, halo, cut

def along(bright, across, W=480):
    """0..255 along every bright part: from its end that is nearest to the middle of all the light, outward.
    Worked out finely, or lines that nearly touch become one; then `across` points of it are kept, each the brightest of its place."""
    H = round(W * bright.shape[0] / bright.shape[1]); m = small(bright, W, H)[..., 0]; on = m > 0.3
    ys, xs = np.mgrid[:H, :W]; mid = np.array([(m * ys).sum(), (m * xs).sum()]) / m.sum()
    dist = np.full((H, W), np.inf); part = np.zeros((H, W), int)
    def walk(starts, inside):
        d = {s: v for s, v in starts}; q = [(v, s) for s, v in starts]; heapq.heapify(q)
        while q:
            a, (y, x) = heapq.heappop(q)
            if a > d[y, x]: continue
            for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0), (1, 1), (1, -1), (-1, 1), (-1, -1)):
                n = (y + dy, x + dx)
                if 0 <= n[0] < H and 0 <= n[1] < W and inside[n] and a + (c := 1.414 if dx and dy else 1.0) < d.get(n, 1e9): d[n] = a + c; heapq.heappush(q, (a + c, n))
        return d
    parts = 0
    for y, x in zip(*np.nonzero(on)):
        if part[y, x]: continue
        a = walk([((y, x), 0.0)], on); parts += 1
        for p in a: part[p] = parts
        far = max(a, key=a.get); b = walk([(far, 0.0)], on); other = max(b, key=b.get)
        root = min((far, other), key=lambda p: np.hypot(*(np.array(p) - mid)))
        # It starts as far into the round as its start is from the middle: all parts together are one slow wave.
        for p, v in walk([(root, float(np.hypot(*(np.array(root) - mid))))], on).items(): dist[p] = v
    # Places just outside a part belong to the nearest one, so that its soft rim has a number too.
    for _ in range(5):
        for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
            s = np.roll(dist, (dy, dx), (0, 1)); dist = np.where(np.isinf(dist), s, dist)
    down = round(across * H / W); ey, ex = np.linspace(0, H, down + 1).astype(int), np.linspace(0, W, across + 1).astype(int); out = np.zeros((down, across)); m = np.where(np.isinf(dist), -1, m)
    for y in range(down):
        for x in range(across):
            b = m[ey[y]:ey[y + 1], ex[x]:ex[x + 1]]; j = np.unravel_index(b.argmax(), b.shape)
            if b[j] >= 0: out[y, x] = dist[ey[y] + j[0], ex[x] + j[1]]
    return (out / (W * WAVE) * 256).astype(int) % 256, parts

def glyphs():
    """The characters of the font, 8 by 11 points of 4 bits: half as wide as a cell of the text and a third as high."""
    f = pathlib.Path("~/Library/Fonts/MesloLGS NF Bold.ttf").expanduser(); f = str(f) if f.exists() else "/System/Library/Fonts/Menlo.ttc"; font = ImageFont.truetype(f, 12 * 4); out = []
    for c in RAMP + EDGES:
        g = Image.new("L", (32, 44)); ImageDraw.Draw(g).text((16, 39), c, font=font, fill=255, anchor="ms"); out.append(np.asarray(g.resize((8, 11), Image.BOX)))
    return np.stack(out)

def pack(v, bits):
    v = np.asarray(v).ravel().astype(np.uint64); n = 32 // bits; v = np.append(v, np.zeros(-len(v) % n, np.uint64)).reshape(-1, n)
    return (v << (np.arange(n, dtype=np.uint64) * np.uint64(bits))).sum(1)
def const(name, v): return f"#define {name}_(i) {name}[i]\nconst uint {name}[{len(v)}] = uint[{len(v)}]({','.join(f'{int(x)}u' for x in v)});"

FIELD = 80                      # points across, of the third iteration's one smooth field
def field(im, bright, halo, bloom):
    """Third iteration: for every place the glow of the lights round it, and where in the slow wave the lines round it are, as a
    direction (cos, sin). Smooth by itself: where lines at different places in the wave meet, the directions cancel out."""
    h, w = bright.shape; fh = round(FIELD * h / w); p, parts = along(bright, 480); ph = np.asarray(Image.fromarray(p.astype("f4")).resize((w, h), Image.NEAREST)) / 256 * 2 * np.pi
    m = blur(bright, w * 0.012) + 0.02; d = np.dstack([blur(bright * f(ph), w * 0.012) / m for f in (np.cos, np.sin)])
    glow = blur(im ** 2.2 * bright[..., None], w * bloom * 1.5) + 0.8 * blur(im ** 2.2 * bright[..., None], w * bloom * 4); glow = np.sqrt(np.clip(glow / np.quantile(glow.max(2), 0.998), 0, 1))
    return small(glow, FIELD, fh), small(d, FIELD, fh), parts
def places(name): return [l.split()[1:] for l in (HERE / "regions-dj.txt").read_text().splitlines() if l.startswith(name + " ")]
def vec4s(name, rows): rows = rows + [[0] * 4] * (2 - len(rows)); n = len(rows); return f"const vec4 {name}[{n}] = vec4[{n}]({', '.join('vec4(' + ', '.join(f'{float(x):.1f}' for x in r[:4]) + ')' for r in rows)});"
def build3(picture, k):
    key = (str(picture), 3)
    if key not in _found:
        im, bright, near, halo, cut = find(picture, k["share"], k["detail"], k["bloom"]); h, w = bright.shape; g, d, parts = field(im, bright, halo, k["bloom"])
        _found[key] = parts, bright.mean(), "\n".join([f"const vec2 SIZE = vec2({w}.0, {h}.0); const ivec2 FN = ivec2({g.shape[1]}, {g.shape[0]});", const("GLOW", (np.round(g * 255).astype(int) @ [1, 256, 65536]).ravel()), const("ALONG", pack(np.round((d + 1) * 127.5).astype(int), 8))])
    eyes, discs, nose = (places(n) if k["marks"] else [] for n in ("eye", "disc", "nose")); b = lambda x: "true" if x else "false"
    return "\n".join([_found[key][2], f"const float OPACITY = {k['opacity']:.3f}, LIFT = {k['lift']:.2f}, TOP = {k['top']:.3f}, GUARD = {0.97 * k['guard']:.2f};", f"const bool EYES = {b(eyes and k['eyes'])}, BREATH = {b(nose and k['breath'])}; const int DISCS = {len(discs)};",
        vec4s("EYE", eyes), vec4s("DISC", discs), "const vec2 NOSE = vec2({}, {}); const float NOSTRIL = {};".format(*[f"{float(x):.1f}" for x in (nose or [[0, 0, 0]])[0]])])

_found, _glyph = {}, [""]
def build(picture, **knobs):
    knobs = dict(knobs); n = int(knobs.pop("round", 4)); shader = HERE / PASSES[n]
    k = {**KNOBS, "eyes": int(n == 4), **{a: float(b) for a, b in knobs.items()}}
    if n == 4: return shader.read_text().replace("@CONSTANTS@", build3(picture, k))
    key = (str(picture), k["share"], k["detail"], k["bloom"], int(k["path"]))
    if key not in _found:
        im, bright, near, halo, cut = find(picture, *key[1:4]); h, w = bright.shape; hh = round(HALO * h / w); peak = float(np.quantile(halo.max(2), 0.998))
        p, parts = along(bright, key[4]); f = np.dstack([np.clip(small(halo, HALO, hh) / peak, 0, 1), small(near, HALO, hh)]); g = glyphs(); ink = g[:len(RAMP)].mean((1, 2))
        _found[key] = parts, bright.mean(), "\n".join([f"const vec2 SIZE = vec2({w}.0, {h}.0); const float CUT = {cut:.4f};", f"const ivec2 HN = ivec2({HALO}, {hh}), PN = ivec2({p.shape[1]}, {p.shape[0]}); const int NRAMP = {len(RAMP)};",
            const("HALO", pack(f * 255 + 0.5, 8)), const("ALONG", pack(p, 8)), ])
        _glyph[0] = const("GLYPH", pack(g // 17, 4))
    const_ = _found[key][2] + "\n" + (_glyph[0] if int(k["treat"]) == 4 else const("GLYPH", [0])) + f"\nconst float OPACITY = {k['opacity']:.3f}, LIFT = {k['lift']:.2f};\nconst int TREAT = {int(k['treat'])}; const bool GUARD = {'true' if k['guard'] else 'false'};"
    eyes = [l.split()[1:5] for l in (HERE / "regions-dj.txt").read_text().splitlines() if l.startswith("eye ")]     # the one thing no script can find; off unless asked for
    const_ += f"\nconst bool EYES = {'true' if k['eyes'] else 'false'}; const vec4 EYE[2] = vec4[2]({', '.join('vec4(' + ', '.join(x + '.0' for x in e) + ')' for e in eyes)});"
    return re.sub(r"\bW\((23[678])\)", lambda m: f"W({int(m[1]) - 40})", shader.read_text()).replace("nPanes > 20", "nPanes > 18").replace("@CONSTANTS@", const_)     # the popup took the entries these were written for

if __name__ == "__main__":
    knobs = dict(a.split("=") for a in sys.argv[1:] if "=" in a); files = [a for a in sys.argv[1:] if "=" not in a]
    if len(files) != 2 or set(knobs) - set(KNOBS): sys.exit(__doc__)
    t = build(pathlib.Path(files[0]).expanduser(), **{"marks": 0, **knobs}); pathlib.Path(files[1]).write_text(t); parts, much, _ = next(iter(_found.values()))
    print(f"{parts} bright parts, {100 * much:.0f}% of the picture; {len(t) // 1024} kB")
