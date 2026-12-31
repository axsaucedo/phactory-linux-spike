#!/usr/bin/env python3
"""GPU time of one frame of each shader, off screen, on a real screen of ph at 2704x1683. For comparing them with each
other: the chip runs at full speed here and slower in a window. gputime.py"""
from preview import *
import mask as masks
def main():
    sc.COLS, sc.ROWS = 169, 51; pic = Image.open(PICTURE).convert("RGB"); d = daemon()
    try:
        c = sc.Client(d); c.run(0.4); scene(d); [d.say(p, "work") for p in ("a", "b", "t2")]; c.type(b"\x1b[I"); c.run(1.2); f, _ = frame(c, pic, 0.14)
    finally: d.close()
    ctx = moderngl.create_standalone_context(require=410); build = lambda **k: make.build(REGIONS, **k)
    rows = [("nothing (copies the frame)", "void mainImage(out vec4 o, in vec2 p) { o = texture(iChannel0, p / iResolution.xy); }"), ("phactory.glsl", CHROME.read_text()), ("wallpaper-1.glsl, all", build())]
    rows += [(f"  only {k}", build(**{**dict(eyes=0, discs=0, wave=0, pads=0), k: 1})) for k in ("eyes", "discs", "wave", "pads")] + [("  all, no room for letters", build(guard=0))]
    if (m := TMP / "mask.png").exists(): rows += [(f"mask {x}x{y}", masks.build(m, x, y, (1200, 675))) for x, y in ((64, 36), (160, 90), (320, 180), (640, 360))]
    uni = "uniform float iTime, iTimeCursorChange, iTimeFocus; uniform vec4 iPreviousCursor, iCurrentCursorColor, iPreviousCursorColor;\n"
    rows += [(f"yours: {y.name}, while it glows", uni + y.read_text()) for y in YOURS[:1]]
    t = ctx.texture(f.size, 3, f.tobytes(), alignment=1); t.use(0); fb = ctx.simple_framebuffer(f.size, 4); fb.use()
    for name, text in rows:
        t0 = time.time(); s = Shader(text, ctx); fill = dict(iResolution=(*f.size, 1.0), iPalette=[((v >> 16) / 255, (v >> 8 & 255) / 255, (v & 255) / 255) for v in c.pal])
        for k, v in fill.items():
            if k in s.p: s.p[k].value = v
        s.v.render(); ctx.finish(); load = time.time() - t0; best = []
        for _ in range(8):
            t1 = time.perf_counter()
            for _ in range(20): s.v.render()
            ctx.finish(); best.append((time.perf_counter() - t1) / 20)
        print(f"{name:34s} {1000 * min(best):6.2f} ms a frame   {load:5.2f} s to load   {len(text) // 1024} kB", flush=True)
if __name__ == "__main__": main()
