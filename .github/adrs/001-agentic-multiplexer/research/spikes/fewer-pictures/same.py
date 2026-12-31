#!/usr/bin/env python3
"""Whether two shaders draw the same, through every transition: pictures in Metal, as Ghostty makes them, of what a real ph
sends, at a large window size. One command: same.py OLD.glsl [NEW.glsl]   (NEW is the worktree's own by default)
  GHOSTTY_SRC   Ghostty's source, for src/renderer/shaders/shadertoy_prefix.glsl alone
  it needs glslangValidator, spirv-cross and swiftc, and the packages of `make shader-check`
Every transition is drawn at several ages of its newest event; then rows of what stands: icons on and off, a popup, C-a waiting,
a click's sparks, tabs as headings, both paces of the working light. A pixel differs if it is off by more than 1 of 255."""
import json, os, pathlib, subprocess, sys
HERE = pathlib.Path(__file__).resolve().parent; A = HERE.parent / "perf-100x-a"; sys.path.insert(0, str(A))
import numpy as np, scenes as s
from scenes import sc, ROOT, OUT, W, H
os.environ["PH_SHADER_SOCK"] = "~/.ph-pf-same"
T = ROOT / "tmp/same"; T.mkdir(parents=True, exist_ok=True); (T / "m").mkdir(exist_ok=True)
total = {"n": 0, "differ": 0, "pixels": 0, "by": 0, "one": 0, "events": 0}

def metal(glsl, name):
    text = pathlib.Path(glsl).read_text(); out = []
    for k in (1, 2):
        (T / f"{name}{k}.glsl").write_text(text.replace("#define PART 1", f"#define PART {k}", 1))
        subprocess.run(["bash", A / "msl.sh", T / f"{name}{k}.glsl", T / f"{name}{k}.metal"], check=True, env={**os.environ, "TMPDIR": str(T / "m")}); out.append(str(T / f"{name}{k}.metal"))
    return "+".join(out)
def compare(names):
    subprocess.run([ROOT / "tmp/bench", OUT, ",".join(names), "out", T, f"a={OLD}", f"b={NEW}"], check=True, stdout=subprocess.DEVNULL)
    pics = []
    for n in names:
        a, b = [np.fromfile(T / f"{n}-{v}.rgba", np.uint8).reshape(H, W, 4)[..., :3].astype(np.int16) for v in "ab"]; x = np.abs(a - b).max(axis=2); k = int((x > 1).sum()); pics.append(a)
        total["n"] += 1; total["differ"] += k > 0; total["pixels"] = max(total["pixels"], k); total["by"] = max(total["by"], int(x.max())); total["one"] = max(total["one"], int((x == 1).sum()))
        if k: ys, xs = np.nonzero(x > 1); print(f"{n}: {k} pixels, by up to {x.max()}, within {xs.min()},{ys.min()} to {xs.max()},{ys.max()}", flush=True)
        for v in "ab": (T / f"{n}-{v}.rgba").unlink()
    return pics
STAMPS = [7, 10, 16, 17, 228, 229, 230, 235, 238] + [24 + 4 * i + 2 for i in range(16)] + [88 + 6 * i + k for i in range(11) for k in (4, 5)]
def ages(c, name, ms):
    s.save(c, "t", None); pal = json.loads((OUT / "t.json").read_text()); names = []
    now = pal[17]; ago = [(now // 4 - (pal[16 + i] >> 8)) % 65536 * 4 for i in STAMPS if pal[16 + i] >> 8]; ago = [a for a in ago if a < 8000]
    if ms != (0,) and ago: total["events"] += 1
    if ms != (0,) and not ago: print(f"{name}: no event in it, a state alone")
    start = now - min(ago, default=0)
    for a in ms:
        p = list(pal); p[17] = start + a; n = f"t-{name}-{a}"; (OUT / f"{n}.json").write_text(json.dumps(p)); l = OUT / f"{n}.rgba"; l.unlink(missing_ok=True); os.symlink("t.rgba", l); names.append(n)
    pics = compare(names)
    if len(pics) > 1 and ago and all((pics[0] == p).all() for p in pics[1:]): print(f"{name}: nothing moved in it")
    for n in names: (OUT / f"{n}.json").unlink(); (OUT / f"{n}.rgba").unlink()

def main():
    (ROOT / "tmp/shader-check/settings.json").unlink(missing_ok=True); d = sc.Daemon()
    try:
        first = True
        for look in ("sidebar=on pad=0 icons=on", "sidebar=off pad=1 glow=high icons=on", "sidebar=on pad=2 theme=ice icons=off group=tabs", "sidebar=on pad=0 theme=purple glow=medium icons=on group=tabs lights=20-slow"):
            d.look(look); c = sc.Client(d); tag = look.replace(" ", "_").replace("=", "")
            if first:
                s.panes(d); d.do("newtab", name="neon", argv=["/bin/sh", "-c", "printf '\\n\\n\\033[38;2;184;44;255mneon here\\033[m text \\033[48;2;55;13;77m deep \\033[m\\n'; sleep 600"]); d.do("focus", pane="a"); first = False
            c.type(b"\x1b[I"); c.run(1.5)
            def go(name, f, ms=(0, 20, 60, 120, 180, 210)): f(); c.run(0.05); ages(c, f"{tag}-{name}", ms); c.run(0.6)
            still = lambda name, f: (f(), c.run(0.7), ages(c, f"{tag}-{name}", (0,)))
            still("rest", lambda: None)
            go("work", lambda: d.say("a", "work")); go("ask", lambda: d.say("b", "ask"), (0, 100, 400, 690, 710, 3000)); go("done", lambda: d.say("b", "finish"), (0, 100, 600, 1250, 1500)); go("fail", lambda: d.say("b", "fail"), (0, 150, 450, 700))
            go("pane", lambda: d.do("focus", pane="s1")); go("tab", lambda: d.do("focus", pane="t2")); go("back", lambda: d.do("focus", pane="a"))
            go("zoom", lambda: d.do("zoom", pane="a")); still("zoomed", lambda: None); go("unzoom", lambda: d.do("zoom", pane="a")); go("split", lambda: d.do("split", name="x", argv=["/bin/sleep", "600"], pane="s1", data="h")); go("close", lambda: d.do("kill", pane="x"))
            go("neon", lambda: d.do("focus", pane="neon")); still("neon-stands", lambda: None); d.do("focus", pane="a"); c.run(1)
            go("overview", lambda: c.type(b"\x01w"), (0, 60, 180, 250)); c.type(b"\x1b"); c.run(0.7)
            go("waits", lambda: c.type(b"\x01"), (0, 60, 180, 400)); still("waiting", lambda: None); go("waits-no-more", lambda: c.type(b"\x1b[27u"), (0, 60, 180, 210))
            go("popup", lambda: d.do("popup", argv=[str(sc.FAKE), "sh"], title="a question", size="60x60")); still("popup-open", lambda: None)
            go("popup-waits", lambda: c.type(b"\x01"), (0, 100, 300)); c.type(b"\x1b[27u"); c.run(0.5); go("popup-closes", lambda: c.type(b"\x1b[27u"))
            go("click-tab", lambda: c.type(b"\x1b[<0;16;1M\x1b[<0;16;1m"), (0, 60, 150, 300, 440))
            if "sidebar=on" in look: go("click-entry", lambda: c.type(b"\x1b[<0;8;4M\x1b[<0;8;4m"), (0, 60, 150, 300, 440)); c.type(b"\x1b[27u"); c.run(0.7)
            d.do("focus", pane="s1"); c.run(0.7); go("select", lambda: c.type(b"\x1b[<0;100;40M\x1b[<32;130;42M"), (0, 100, 300)); go("copied", lambda: c.type(b"\x1b[<0;130;42m"), (0, 80, 200)); d.do("focus", pane="a"); c.run(0.7)
            c.type(b"\x1b[O"); c.run(0.5); ages(c, f"{tag}-no-focus", (0,)); c.s.close(); c.run
            for p in "ab": d.say(p, "finish")
    finally: d.close(); (ROOT / "tmp/shader-check/settings.json").unlink(missing_ok=True)
    print(f"{total['n']} pictures of {total['events']} transitions and what stands between them: {total['differ']} differ by more than 1 of 255; the largest difference is {total['by']} of 255, and at most {total['one']} pixels of a picture are off by exactly 1")
if __name__ == "__main__":
    if not (ROOT / "tmp/bench").exists(): subprocess.run(["swiftc", "-O", "-o", ROOT / "tmp/bench", A / "bench.swift"], check=True)
    OLD, NEW = metal(sys.argv[1], "old"), metal(sys.argv[2] if len(sys.argv) > 2 else ROOT / "shader/phactory.glsl", "new"); main()
