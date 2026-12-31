#!/usr/bin/env python3
"""GPU time of a picture, off screen, for shaders run one after the other as Ghostty runs them.

  bench.py SCENES name=a.glsl[,b.glsl...] ...     ms a picture for each named chain, in every scene
  bench.py SCENES --diff a.glsl,b.glsl c.glsl     how far the second chain's pictures are from the first's
  bench.py SCENES --draw OUT name=a.glsl,...      the pictures themselves

Every picture is a pass of its own into a framebuffer of its own, in turns, and the chains take turns
too (learnings 2026-12-24: many pictures into one framebuffer in one pass come out 20 times too fast).
A file name ending in :2 is the file with `#define PART 1` turned into `#define PART 2`.
"""
import json, pathlib, sys, time
import moderngl, numpy as np
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import mkmask
from PIL import Image

# Ghostty's own prefix (src/renderer/shaders/shadertoy_prefix.glsl in 1.4), for OpenGL 4.1: the numbers come
# in one std140 block, as there, so that a read of iPalette costs here what it costs in Ghostty as nearly as we can.
HEAD = """#version 410 core
layout(std140) uniform Globals {
    vec3 iResolution; float iTime; float iTimeDelta; float iFrameRate; int iFrame; float iChannelTime[4]; vec3 iChannelResolution[4];
    vec4 iMouse; vec4 iDate; float iSampleRate; vec4 iCurrentCursor; vec4 iPreviousCursor; vec4 iCurrentCursorColor; vec4 iPreviousCursorColor;
    int iCurrentCursorStyle; int iPreviousCursorStyle; int iCursorVisible; float iTimeCursorChange; float iTimeFocus; int iFocus;
    vec3 iPalette[256]; vec3 iBackgroundColor; vec3 iForegroundColor; vec3 iCursorColor; vec3 iCursorText; vec3 iSelectionForegroundColor; vec3 iSelectionBackgroundColor;
};
uniform sampler2D iChannel0; out vec4 o_;
void mainImage(out vec4 c, in vec2 f);
void main() { mainImage(o_, gl_FragCoord.xy); }
"""
def block(size, pal, cursor=(0, 0, 0, 0), was=(0, 0, 0, 0), t=10.0, since=10.0):
    b = np.zeros(4496, "u1"); f = b.view("f4"); i = b.view("i4")
    f[0:3] = (*size, 1.0); f[3] = t; f[52:56] = cursor; f[56:60] = was; f[71] = since; i[73] = 1
    f[76:76 + 1024].reshape(256, 4)[:, :3] = [((v >> 16) / 255, (v >> 8 & 255) / 255, (v & 255) / 255) for v in pal]
    return b.tobytes()
ctx = moderngl.create_standalone_context(require=410)
corners = ctx.buffer(np.array([-1, -1, 3, -1, -1, 3], "f4"))

def source(name):
    two = name.endswith(":2"); t = pathlib.Path(name.removesuffix(":2")).read_text()
    return t.replace("#define PART 1", "#define PART 2", 1) if two else t

class Chain:
    def __init__(self, files, size):
        self.progs = []; self.files = files
        for f in files:
            p = ctx.program(vertex_shader="#version 410 core\nin vec2 v; void main() { gl_Position = vec4(v, 0, 1); }", fragment_shader=HEAD + source(f))
            self.progs.append((p, ctx.vertex_array(p, corners, "v")))
        # Two sets of targets, used in turn, so that no picture is drawn over the one before in the same pass.
        self.sets = [[(t := ctx.texture(size, 4), ctx.framebuffer([t])) for _ in files] for _ in range(2)]
        self.n = 0
    def uniforms(self, size, pal, **k):
        """One block of numbers for each file: mask.glsl gets the bits its gate reads, for its part."""
        self.ubos = getattr(self, "ubos", None) or [ctx.buffer(reserve=4496) for _ in self.progs]
        self.calm = next((c for t, c, p in KEYED.values() if p is pal), 0)
        for (p, _), u, f in zip(self.progs, self.ubos, self.files):
            q = list(pal)
            if "mask" in f: q[16 + mkmask.MASKX:16 + mkmask.MASKX + 14] = mkmask.quiet(pal)
            if "key" in f: q[16 + mkmask.KEYCALM] = self.calm
            u.write(block(size, q, **k))
    def picture(self, tex):
        if any("key" in f for f in self.files): tex = KEYED[tex.glo][0]      # the scene with the key colour under our cells
        self.n ^= 1; src = tex
        for (p, va), (t, f), u in zip(self.progs, self.sets[self.n], self.ubos):
            u.bind_to_uniform_block(1); p["Globals"].binding = 1; f.use(); src.use(0); va.render(); src = t
        return f

KEYED = {}       # by a scene's texture: the same with the key colour, and whether all is calm in it
def load(d):
    out = {}
    for j in sorted(pathlib.Path(d).glob("*.json")):
        im = Image.open(j.with_suffix(".png")).convert("RGBA")   # row 0 of the data is y 0 for the shader, the top, as in Ghostty
        out[j.stem] = (im.size, ctx.texture(im.size, 4, im.tobytes()), json.loads(j.read_text()))
        k, calm = mkmask.keyed(im, out[j.stem][2]); KEYED[out[j.stem][1].glo] = (ctx.texture(im.size, 4, k.tobytes()), calm, out[j.stem][2])
    return out


def main():
    scenes = load(sys.argv[1]); args = sys.argv[2:]
    size = next(iter(scenes.values()))[0]
    if args[0] in ("--diff", "--draw"):
        out = pathlib.Path(args[1]) if args[0] == "--draw" else None
        chains = [(a.split("=")[0], Chain(a.split("=")[-1].split(","), size)) for a in args[(2 if out else 1):]]
        for s, (sz, tex, pal) in scenes.items():
            ims = []
            for name, c in chains:
                c.uniforms(sz, pal); f = c.picture(tex)
                ims.append(np.frombuffer(f.read(components=3), "u1").reshape(sz[1], sz[0], 3).astype(int))
                if out: out.mkdir(parents=True, exist_ok=True); Image.fromarray(ims[-1].astype("u1")).save(out / f"{s}-{name}.png")
            for (name, _), im in zip(chains[1:], ims[1:]):
                far = np.abs(im - ims[0]).max(axis=2)
                print(f"{s:14} {name:28} pixels that differ: {int((far > 0).sum()):8}  by more than 4: {int((far > 4).sum()):8}  most: {int(far.max())}")
        return
    chains = [(a.split("=")[0], Chain(a.split("=")[1].split(","), size)) for a in args]
    N, ROUNDS = 12, 5
    print(f"{'ms a picture, ' + str(size[0]) + ' x ' + str(size[1]):30}" + "".join(f"{s:>15}" for s in scenes))
    best = {(n, s): 1e9 for n, _ in chains for s in scenes}
    for _ in range(ROUNDS):
        for name, c in chains:
            for s, (sz, tex, pal) in scenes.items():
                c.uniforms(sz, pal); c.picture(tex); ctx.finish()
                t = time.perf_counter()
                for _ in range(N): c.picture(tex); ctx.finish()
                best[name, s] = min(best[name, s], (time.perf_counter() - t) / N * 1000)
    for name, _ in chains: print(f"{name:30}" + "".join(f"{best[name, s]:15.2f}" for s in scenes))
if __name__ == "__main__": main()
