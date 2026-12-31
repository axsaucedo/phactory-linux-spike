#!/usr/bin/env python3
"""Regions to shader: make-shader.py regions.txt [out.glsl] [opacity=0.14] [eyes=1 discs=1 wave=1 pads=1 factory=1 turn=1 guard=1 blink=1]
`build` is what play.py and preview.py use."""
import pathlib, sys
HERE = pathlib.Path(__file__).resolve().parent
KNOBS = dict(opacity=0.14, eyes=1, discs=1, wave=1, pads=1, factory=1, turn=1, guard=1, blink=1)

def read(path):
    r = {}
    for n, line in enumerate(pathlib.Path(path).read_text().splitlines(), 1):
        w = line.split("#")[0].split()
        if not w or w[0] == "nose": continue
        want = 2 if w[0] == "size" else 4
        if w[0] not in ("size", "eye", "disc", "wave", "pads") or len(w) != want + 1: sys.exit(f"{path}:{n}: {line}")
        r.setdefault(w[0], []).append([float(x) for x in w[1:]])
    if "size" not in r: sys.exit(f"{path}: no size")
    return r

def build(path, **knobs):
    r, k = read(path), {**KNOBS, **knobs}
    vec = lambda v: f"vec{len(v)}({', '.join(f'{x:.1f}' for x in v)})"
    out = [f"const vec2 SIZE = {vec(r['size'][0])};", f"const float OPACITY = {float(k['opacity']):.3f};"]
    for name, key, n in (("EYE", "eye", "NEYE"), ("DISC", "disc", "NDISC"), ("PADS", "pads", "NPADS")):
        v = r.get(key) or [[-1e4, -1e4, 1, 1] if key != "pads" else [0, 0, 0, 0]]
        out.append(f"const int {n} = {len(v)}; const vec4 {name}[{len(v)}] = vec4[{len(v)}]({', '.join(map(vec, v))});")
    out.append(f"const vec4 WAVE = {vec(r.get('wave', [[0, 0, 1e4, 1e4]])[0])};")
    for name, key in (("EYES", "eye"), ("DISCS", "disc"), ("WAVE", "wave"), ("PADS", "pads")):
        knob = {"eye": "eyes", "disc": "discs"}.get(key, key)
        out.append(f"const bool DO_{name} = {'true' if int(k[knob]) and key in r else 'false'};")
    out += [f"const bool {n.upper()} = {'true' if int(k[n]) else 'false'};" for n in ("factory", "turn", "guard", "blink")]
    return (HERE / "wallpaper-1.glsl").read_text().replace("@CONSTANTS@", "\n".join(out))

if __name__ == "__main__":
    knobs = dict(a.split("=") for a in sys.argv[1:] if "=" in a); files = [a for a in sys.argv[1:] if "=" not in a]
    if not files or set(knobs) - set(KNOBS): sys.exit(__doc__)
    text = build(files[0], **knobs)
    pathlib.Path(files[1]).write_text(text) if len(files) > 1 else print(text)
