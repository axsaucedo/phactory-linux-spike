"""gpu.py ORIGINAL.glsl   GPU time of one frame off screen, the shader of main against the patched one."""
import pathlib, sys, statistics, scene
from scene import sc
d = scene.start()
try:
    c = sc.Client(d); scene.says(d); c.run(1.5); scene.mode(d, "shader"); c.run(1); im, pal = c.image(), list(c.pal)
    a = sc.Shader(); p = sc.ROOT / "shader/phactory.glsl"; keep = p.read_text()
    try: p.write_text(pathlib.Path(sys.argv[1]).read_text()); b = sc.Shader()
    finally: p.write_text(keep)
    # moderngl framebuffers are released by run(), so draw into one of our own
    for s in (a, b): s.f = s.c.simple_framebuffer(im.size, 3)
    def time(s):
        tex = s.c.texture(im.size, 3, im.tobytes(), alignment=1); tex.use(0); s.f.use(); q = s.c.query(time=True)
        with q:
            for _ in range(50): s.v.render()
        s.c.finish(); return q.elapsed / 50e6
    s0 = [(s.run(im, pal), [time(s) for _ in range(9)])[1] for _ in range(3) for s in (a, b)]
    print("patched ms", round(statistics.median(sum(s0[0::2], [])), 3), " main ms", round(statistics.median(sum(s0[1::2], [])), 3))
finally: d.close()
