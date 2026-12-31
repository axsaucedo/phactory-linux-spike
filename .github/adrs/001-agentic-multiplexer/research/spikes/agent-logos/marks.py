#!/usr/bin/env python3
"""The pictures for the kitty way, drawn by the shader's own toolMark so that both ways show the same shapes.
marks.py OUT [CW CH]   writes OUT/upload (kitty commands) and OUT/*.png. Official logos go in only if
tmp/official holds them; they never leave tmp/."""
import base64, io, pathlib, re, sys, zlib
import moderngl, numpy as np
from PIL import Image
HERE = pathlib.Path(__file__).resolve().parent
TMP = pathlib.Path(sys.argv[1]).resolve().parent
OUT = pathlib.Path(sys.argv[1]); CW, CH = map(int, sys.argv[2:4]) if len(sys.argv) > 3 else (16, 33)
NAMES = ["", "claude", "codex", "copilot", "shell"]
src = (TMP / "ph/shader/phactory.glsl").read_text()
ctx = moderngl.create_standalone_context(require=410)
HEAD = "#version 410 core\nuniform vec3 iResolution, iBackgroundColor; uniform vec4 iCurrentCursor, iPreviousCursor; uniform float iTime, iTimeCursorChange; uniform vec3 iPalette[256]; uniform sampler2D iChannel0; out vec4 o_; uniform vec2 cell; uniform int tool; uniform float paper;\n"
MAIN = "\nvoid main() { CELL = cell; vec3 c = toolMark(vec3(paper), gl_FragCoord.xy - vec2(cell.x, floor(cell.y * MARKY)), tool, 1.0); o_ = vec4(c, 1.0); }\n"
prog = ctx.program(vertex_shader="#version 410 core\nin vec2 v; void main() { gl_Position = vec4(v, 0, 1); }", fragment_shader=HEAD + src + MAIN)
va = ctx.vertex_array(prog, ctx.buffer(np.array([-1, -1, 3, -1, -1, 3], "f4")), "v")

def own(t, k):
    w, h = CW * 2 * k, CH * k; f = ctx.simple_framebuffer((w, h), 3, dtype="f4"); f.use(); out = []
    for paper in (0.0, 1.0):
        prog["cell"].value, prog["tool"].value, prog["paper"].value = (CW * k, CH * k), t, paper; va.render()
        out.append(np.frombuffer(f.read(dtype="f4"), "f4").reshape(h, w, 3))
    a = np.clip(1 - (out[1] - out[0]).mean(axis=2), 0, 1)
    return np.dstack([np.where(a[..., None] > 0, out[0] / np.maximum(a[..., None], 1e-4), 0), a])

def official(t):
    f = {1: "claude", 2: "openai", 3: "githubcopilot"}.get(t); f = f and TMP / f"official/{f}.svg"
    if not f or not f.exists(): return own(t, 1)
    import resvg_py
    size = round(CH * 0.72); svg = re.sub(r'(height|width)="1em"', "", f.read_text())
    a = np.asarray(Image.open(io.BytesIO(bytes(resvg_py.svg_to_bytes(svg_string=svg, width=size, height=size)))).convert("RGBA"))[..., 3] / 255
    im = np.zeros((CH, CW * 2, 4)); x, y = (CW * 2 - size) // 2, int(CH * 0.545) - size // 2
    im[y:y + size, x:x + size, 3] = a; im[..., :3] = {1: (0.85, 0.47, 0.34), 2: (0.92, 0.93, 0.97), 3: (0.60, 0.55, 1.0)}[t]
    return im

def p3(a):     # Ghostty turns the colours of cells to Display P3 and those of pictures not
    lin = np.where(a > 0.04045, ((a + 0.055) / 1.055) ** 2.4, a / 12.92) @ np.array([[.8225, .1774, 0], [.0332, .9669, 0], [.0171, .0724, .9108]]).T
    return np.where(lin > 0.0031308, 1.055 * np.clip(lin, 0, 1) ** (1 / 2.4) - 0.055, lin * 12.92)

OUT.mkdir(exist_ok=True); cmds = b""; pixels = 0
for s, make in enumerate((lambda t: own(t, 1), official, lambda t: own(t, 4))):
    for t in range(1, 5):
        im = make(t); Image.fromarray((im * 255).round().astype("uint8")).save(OUT / f"{'own real big'.split()[s]}-{NAMES[t]}.png")
        for front in (0, 1):
            rgb = p3(np.clip(im[..., :3], 0, 1)) * (1 if front else 0.72)
            px = (np.dstack([rgb, im[..., 3]]) * 255).round().astype("uint8"); h, w = px.shape[:2]; n = 80 << 16 | 72 << 8 | s * 16 + t * 2 + front
            d = base64.b64encode(zlib.compress(px.tobytes())); parts = [d[i:i + 4096] for i in range(0, len(d), 4096)]
            for i, part in enumerate(parts):
                more = int(i + 1 < len(parts)); cmds += (f"\x1b_Ga=t,q=2,i={n},f=32,o=z,s={w},v={h},m={more};" if i == 0 else f"\x1b_Gq=2,m={more};").encode() + part + b"\x1b\\"
            cmds += f"\x1b_Ga=p,U=1,q=2,i={n},c=2,r=1\x1b\\".encode()
    if s == 0: print("one set of 8 pictures:", len(cmds), "bytes")
(OUT / "upload").write_bytes(cmds); print("all three sets:", len(cmds), "bytes")
