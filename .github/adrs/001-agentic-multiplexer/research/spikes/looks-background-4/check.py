#!/usr/bin/env python3
"""check.py tone [IDEA...]    how bright and how contrasty the light is, over a dark picture, the loud picture and the plain ground
check.py text                 letters against what is behind them
check.py steps [IDEA...]      the most any spot changes in 33 ms in the story
check.py gpu                  GPU time of one picture. All off screen, from tmp/bg4/story.log (film.py log)."""
from film import *
def blur(a, s):                    # on an eighth of the size, which is enough for a spot of 1.5 cells
    r = int(s * 3 / 8); k = np.exp(-0.5 * (np.arange(-r, r + 1) * 8 / s) ** 2); k /= k.sum(); h, w = a.shape[0] // 8 * 8, a.shape[1] // 8 * 8
    a = a[:h, :w].reshape(h // 8, 8, w // 8, 8).mean((1, 3))
    for ax in (0, 1): a = np.apply_along_axis(np.convolve, ax, a, k, "same")
    return a
LIN = np.array([a / 12.92 if a <= 0.04045 else ((a + 0.055) / 1.055) ** 2.4 for a in np.arange(256) / 255], "f4")
def lum(a): a = LIN[np.asarray(a)]; return a[..., 0] * 0.2126 + a[..., 1] * 0.7152 + a[..., 2] * 0.0722
_y = np.arange(65536) / 65535; STAR = np.where(_y > 0.008856, 116 * np.cbrt(np.maximum(_y, 1e-9)) - 16, 903.3 * _y).astype("f4")
def L(a): return STAR[(lum(a) * 65535 + 0.5).astype("u2")]
MOMENTS = [3.6, 9.5, 12.0, 16.5, 19.0, 21.5, 26.75, 31.0, 32.45, 36.5, 41.5]; W, H = sc.COLS * 16, sc.ROWS * 33
def frames(ground, at=MOMENTS):
    t0, l = load(); r = Replay(l); back = cover(picture(ground), W, H)
    for t in at: r.to(t0 + t); yield t, *r.frame(back), list(r.pal)
def spread(im): l = L(im); return np.sqrt(np.maximum(blur(l * l, 24) - blur(l, 24) ** 2, 0))
def tone(*ideas, grounds=("wall", "busy", "plain"), levels=(0, 1, 2)):
    """As the third iteration was measured: contrast is how far lightness (L*) spreads within about 1.5 cells, away from letters and
    lines; ratio is that against the same spot without the light, for the 1% that grew most. Worst of 11 moments, which come after it."""
    sh = Shader(); print(f"{'':24s}{'brightest of 255':>17s}{'contrast mid / top 1%':>23s}{'ratio top 1%':>14s}")
    for g in grounds:
        rows = {}
        for t, f, cov, pal in frames(g):
            line = np.asarray(sh.run(Image.new("RGB", f.size), bg(pal, None, 0))).max(2) > 20             # lines and what glows round them
            ok = blur(np.maximum(cov, line.astype(float)), 24) < 0.004; ok[:9] = False; ok[-6:] = False
            off = sh.run(f, bg(pal, None, 0)); was = spread(off)
            for i in (None, *(ideas or IDEAS)):
                for lv in (levels if i else [0]):
                    o = off if i is None else sh.run(f, bg(pal, i, lv)); s = spread(o)
                    rows.setdefault((i, lv), []).append((np.quantile(np.asarray(o).max(2)[:ok.shape[0] * 8, :ok.shape[1] * 8][ok.repeat(8, 0).repeat(8, 1)], 0.999), np.median(s[ok]), np.quantile(s[ok], 0.99), np.quantile((s / np.maximum(was, 0.5))[ok], 0.99)))
        for (i, lv), r in rows.items(): m = np.max(r, 0); print(f"{g:6s}{i or 'as it is':10s}{('low medium high'.split()[lv]) if i else '':8s}{m[0]:17.0f}{m[1]:14.2f} /{m[2]:6.2f}{m[3]:14.2f}   " + " ".join(f"{x[3]:.2f}" for x in r), flush=True)
def text():
    sh = Shader(); print("contrast of letters, worst 1% / median, the worst of 11 moments")
    def of(im, cov):
        l = lum(im); out = []
        for y in range(3, sc.ROWS - 2):
            for x in range(2, sc.COLS - 2):
                a = cov[y * 33:y * 33 + 33, x * 16:x * 16 + 16]
                if a.max() < 0.5: continue
                box = np.s_[y * 33 - 4:y * 33 + 37, x * 16 - 4:x * 16 + 20]; g = l[box][cov[box] < 0.02]
                if g.size: out.append((l[y * 33:y * 33 + 33, x * 16:x * 16 + 16][a >= a.max() * 0.95].mean() + 0.05) / (np.percentile(g, 90) + 0.05))
        return np.percentile(out, 1), np.median(out)
    for g in ("wall", "plain"):
        fr = list(frames(g)); print(f"{g:6s} as it is  %.2f / %.2f" % tuple(np.min([of(sh.run(f, bg(p, None, 0)), c) for _, f, c, p in fr], 0)))
        for i in IDEAS: print(f"{g:6s} {i:9s}", "   ".join("%.2f / %.2f" % tuple(np.min([of(sh.run(f, bg(p, i, lv)), c) for _, f, c, p in fr[3:]], 0)) for lv in (1, 2)), flush=True)
def steps(*ideas):
    t0, l = load(); sh = Shader(); black = Image.new("RGB", (W, H))
    for i in ideas or IDEAS:
        r = Replay(l); last = None; most = {}
        for n in range(0, 42 * 30):
            r.to(t0 + n / 30); d = np.asarray(sh.run(black, bg(r.pal, i, 1)).reduce(4)).astype(int).max(2) - np.asarray(sh.run(black, bg(r.pal, None, 1)).reduce(4)).astype(int).max(2)
            k = max(at for at, _ in STORY if at <= n / 30)
            if last is not None: most[k] = max(most.get(k, 0), int(np.abs(d - last).max()))
            last = d
        print(f"{i:10s}", most, flush=True)
def gpu():
    sh = Shader()
    for name, t in (("quiet", 3.6), ("3 work, 1 waits", 21.5)):
        _, f, _, pal = next(iter(frames("busy", [t]))); x = sh.c.texture(f.size, 3, f.tobytes(), alignment=1); fb = sh.c.simple_framebuffer(f.size, 4)
        for i in (None, *IDEAS):
            sh.run(f, bg(pal, i, 1)); x.use(0); fb.use(); best = []
            for _ in range(10):
                a = time.perf_counter(); [sh.v.render() for _ in range(40)]; sh.c.finish(); best.append((time.perf_counter() - a) / 40)
            print(f"{name:16s} {i or 'phactory.glsl':14s} {1000 * min(best):.3f} ms a picture", flush=True)
if __name__ == "__main__": dict(tone=tone, text=text, steps=steps, gpu=gpu)[sys.argv[1]](*sys.argv[2:])
