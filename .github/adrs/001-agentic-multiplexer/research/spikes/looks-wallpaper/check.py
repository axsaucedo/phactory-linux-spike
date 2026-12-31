#!/usr/bin/env python3
"""check.py tone | contrast | smooth | steps | cost     Off screen, no window.
tone: the picture as it is, the second iteration and the third, in a pane without text: how bright, how contrasty, how banded.
contrast: letters against what is behind them (preview.py, contrast), plain and lit.
smooth: the most any place changes from one picture to the next (33 ms) while agents start, ask, get their answer, finish
        and stop, with the numbers a real daemon sends. The first iteration beside it.   cost: GPU time of one frame."""
from still import *
from preview import cover
def say(name, plain, lit): print(f"{name:44s} {np.percentile(plain, 1):6.2f} / {np.median(plain):5.2f}   {np.percentile(lit, 1):6.2f} / {np.median(lit):5.2f}", flush=True)
TWO = dict(round=3, treat=3, eyes=1)
PUFFS = [dict(puffs=((a, 3, 0), (a + 3.4, 9, 0))) for a in (0.8, 1.7, 3.0)]
def contrasts():
    print(f"{'worst 1% / median':44s} {'plain':>14s} {'lit':>15s}")
    for what, b in (("3 panes", Bench()), ("a pane full of letters", Bench(full=True))):
        plain = contrast(b.frame, b.cov)
        for name, k, lv in (("iteration 2", TWO, {}), ("low", {}, dict(on=0.3)), ("medium", {}, {}), ("high", {}, dict(on=1.0)), ("amber", {}, dict(amber=1.0, x=0.3, y=0.4)), ("the green wave", {}, dict(wg=0.3, ex=0.3, ey=0.0)), ("red", {}, dict(wr=0.3, red=1.0, ex=0.3, ey=0.4)), ("no room for letters", dict(guard=0), {})):
            say(f"{what}: {name}", plain, np.minimum.reduce([contrast(b.lit(k, tide=t, energy=1.0, work=4, **p, **lv), b.cov) for t, p in zip((0.03, 0.2, 0.7), PUFFS)]))     # the worst of three moments
def rough(ctx, text, pic, pal, deep):
    """One frame as floats: from and to floats (deep), or through the 8 bits that Ghostty has."""
    w, h = pic.shape[1], pic.shape[0]; a = pic.astype("f4") if deep else (np.round(pic * 255) / 255).astype("f4"); s = quick(text, ctx) if text else None
    if not s: return a
    t = ctx.texture((w, h), 3, a.tobytes(), dtype="f4"); t.filter = (moderngl.NEAREST,) * 2; fb = ctx.framebuffer([ctx.texture((w, h), 4, dtype="f4")])
    for k, v in dict(iResolution=(w, h, 1.0), iPalette=[((v >> 16) / 255, (v >> 8 & 255) / 255, (v & 255) / 255) for v in pal]).items():
        if k in s.p: s.p[k].value = v
    t.use(0); fb.use(); fb.viewport = (0, 0, w, h); s.v.render(); o = np.frombuffer(fb.read(components=3, dtype="f4"), "f4").reshape(h, w, 3)
    return o if deep else np.round(o * 255) / 255
def tone():
    """contrast: how far lightness (L*) spreads inside a spot of about 1.5 cells, in the middle and at the strongest 1% of spots.
    ratio: the same against that spot in the picture as it is, for the 1% that grew most. steps: how far the mean of a small spot is off what it
    would be without 8 bits, in steps of 255, where the picture itself is smooth. That is what is seen as bands."""
    b = Bench(text=False); ctx = b.top.c; area = np.s_[100:1580, 40:2660]; pic = np.asarray(cover(b.pic.convert("RGB"), 2704, 1683)).astype(float) / 255 * 0.14
    # Off the 8 bits of the file as well: the ideal is the picture a little smoothed.
    soft = bright.blur(pic, 1.2); L = lambda a: (lambda y: np.where(y > 0.008856, 116 * np.cbrt(np.maximum(y, 1e-9)) - 16, 903.3 * y))(np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4) @ [0.2126, 0.7152, 0.0722])
    def spread(a): l = L(a); return np.sqrt(np.maximum(bright.blur(l * l, 24) - bright.blur(l, 24) ** 2, 0))[area]
    even = bright.blur(np.abs(pic - bright.blur(pic, 5)).max(2), 5)[area] < 0.0012; was = spread(soft); now = (0.03, 0.2, 0.7)
    print(f"{'':26s} {'brightest':>9s} {'mean L*':>8s} {'contrast mid / top 1%':>22s} {'ratio':>6s} {'steps':>6s}")
    for name, k, lv in (("the picture as it is", None, {}), ("iteration 2, glow=low", dict(round=3, treat=3, eyes=1), dict(gl=1)), ("iteration 2, glow=medium", dict(round=3, treat=3, eyes=1), {}), ("iteration 2, glow=high", dict(round=3, treat=3, eyes=1), dict(gl=3)), ("iteration 3, low", {}, dict(on=0.3)), ("iteration 3, medium", {}, dict(on=0.6)), ("iteration 3, high", {}, dict(on=1.0))):
        rows = []
        for t in now[: 1 if k is None else 3]:
            lv_ = dict(lv); gl = lv_.pop("gl", 2); pal = levels(b.pal, tide=t, **lv_); pal[31] = pal[31] & ~0xf | gl; pal[255] = pal[16] ^ pal[18] ^ pal[19] ^ pal[20] ^ pal[31] ^ pal[38]; text = shader(k) if k is not None else None
            out, ideal = rough(ctx, text, soft, pal, False), rough(ctx, text, soft, pal, True); s = spread(out); off = (bright.blur(out, 3) - bright.blur(ideal, 3))[area][even] * 255
            rows.append((255 * np.quantile(out[area].max(2), 0.999), L(out)[area].mean(), np.median(s), np.quantile(s, 0.99), np.quantile(s / np.maximum(was, 0.5), 0.99), np.sqrt((off ** 2).mean())))
        r = np.max(rows, 0); print(f"{name:26s} {r[0]:9.0f} {r[1]:8.2f} {r[2]:12.2f} / {r[3]:5.2f}  {r[4]:7.2f} {r[5]:6.2f}", flush=True)
def smooth():
    b = Bench(); d = daemon(); pals = []
    try:
        c = sc.Client(d); c.run(0.4); scene(d); d.look("colours=always"); c.type(b"\x1b[I"); c.run(3)
        for secs, does in ((1, ()), (3, (("a", "work"),)), (3, (("b", "work"),)), (4, (("c", "ask"),)), (4, (("c", "y"),)), (4, (("t2", "work"), ("t2", "finish"))), (4, (("a", "finish"), ("b", "finish"), ("c", "finish")))):
            for s in does: d.say(*s)
            end = time.time() + secs
            while time.time() < end: c.run(0.033); pals.append((time.time(), str(does), list(c.pal)))
    finally: d.close()
    for name, k in (("iteration 3", {}), ("iteration 1", dict(iter=1)), ("iteration 2", TWO), ("iteration 3, no breath", dict(breath=0))):
        s = quick(shader(k), b.top.c); last = None; most = {}; before = 0
        for t, what, pal in pals:
            for i, (_, x) in enumerate(s.keep): x.use(i + 1)
            now = np.asarray(s.run(b.frame, pal).reduce(4)).astype(float).max(2)
            if last is not None: most[what] = max(most.get(what, 0), float(np.abs(now - last).max()) * min(1.0, 0.033 / (t - before)))     # a busy machine leaves longer gaps
            last, before = now, t
        print(f"{name:24s}", "  ".join(f"{v:5.1f}" for v in most.values()), flush=True)
    print(f"{'after':24s}", " | ".join(most))
def steps():
    """What one change of the text or of the panes does to the light beside it, at once: the most, and the 99th of 100 spots."""
    sc.COLS, sc.ROWS = 169, 51; pic = Image.open(PICTURE).convert("RGB"); d = daemon(); ctx = Shader("void mainImage(out vec4 o, in vec2 p) { o = vec4(0.0); }").c; seen = []
    try:
        c = sc.Client(d); c.run(0.4); scene(d, 1); c.type(b"\x1b[I"); c.run(1.0); rng = np.random.default_rng(1)
        def take(what): c.run(0.4); f, cov = frame(c, pic, 0.14); seen.append((what, f, cov, list(c.pal)))
        d.do("newtab", name="s", argv=["/bin/cat"], cwd=str(d.dir)); take("")
        for n in rng.integers(10, 160, 26): d.say("s", "x" * int(n)); take("one more line")
        d.do("split", name="s2", pane="s", data="h", argv=["/bin/cat"], cwd=str(d.dir)); take("a pane is split")
        d.do("resize-pane", pane="s", data="L", a=12); take("a line between panes moves")
    finally: d.close()
    for name, k in (("iteration 2", TWO), ("iteration 3", {})):
        s = quick(shader(k), ctx); out = {}; last = None
        for what, f, cov, pal in seen:
            for i, (_, x) in enumerate(s.keep): x.use(i + 1)
            add = np.asarray(s.run(f, levels(pal))).astype(float).max(2) - np.asarray(f).astype(float).max(2); clear = bright.blur(cov, 3) < 0.01
            if last: out.setdefault(what, []).append(np.where(clear & last[1], np.abs(bright.blur(add, 2) - bright.blur(last[0], 2)), 0)[70:-70])
            last = add, clear
        print(f"{name:12s}", " | ".join(f"{w}: {max(x.max() for x in v):.1f}, {np.mean([np.quantile(x[x > 0], 0.99) for x in v]):.1f}" for w, v in out.items()), flush=True)
def cost():
    b = Bench(); ctx = b.top.c; pal = levels(b.pal, energy=1.0, amber=0.5, work=4, puffs=((1.5, 3, 0), (4.5, 9, 0))); f = b.frame; t = ctx.texture(f.size, 3, f.tobytes(), alignment=1); fb = ctx.simple_framebuffer(f.size, 4)
    for name, s in [("copies the frame", Shader("void mainImage(out vec4 o, in vec2 p) { o = texture(iChannel0, p / iResolution.xy); }", ctx)), ("phactory.glsl", b.top)] + [(n, quick(shader(k), ctx)) for n, k in (("iteration 1", dict(iter=1)), ("iteration 2", TWO), ("iteration 3", {}), ("  no breath", dict(breath=0)), ("  no room for letters", dict(guard=0)))]:
        for i, (_, x) in enumerate(getattr(s, "keep", [])): x.use(i + 1)
        t.use(0); fb.use(); best = []
        for k, v in dict(iResolution=(*f.size, 1.0), iPalette=[((v >> 16) / 255, (v >> 8 & 255) / 255, (v & 255) / 255) for v in pal]).items():
            if k in s.p: s.p[k].value = v
        for _ in range(12):
            t1 = time.perf_counter()
            for _ in range(60): s.v.render()
            ctx.finish(); best.append((time.perf_counter() - t1) / 60)
        print(f"{name:26s} {1000 * min(best):5.2f} ms a frame", flush=True)
if __name__ == "__main__": dict(tone=tone, contrast=contrasts, smooth=smooth, steps=steps, cost=cost)[sys.argv[1]]()
