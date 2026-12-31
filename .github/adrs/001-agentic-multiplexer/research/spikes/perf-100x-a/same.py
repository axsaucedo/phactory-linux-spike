#!/usr/bin/env python3
"""Whether two shaders draw the same, through every transition: pictures in Metal, as Ghostty, of what a real ph sends.
usage: same.py TODAY1.metal+TODAY2.metal NEW1.metal+NEW2.metal"""
import json, os, pathlib, subprocess, sys
import numpy as np
import scenes as s
from scenes import sc, ROOT, OUT, W, H
total = [0, 0, 0]
def compare(names):
    d = ROOT / "tmp/same"; d.mkdir(exist_ok=True)
    subprocess.run([ROOT / "tmp/bench", OUT, ",".join(names), "out", d, f"a={sys.argv[1]}", f"b={sys.argv[2]}"], check=True, stdout=subprocess.DEVNULL)
    for n in names:
        a, b = [np.fromfile(d / f"{n}-{v}.rgba", np.uint8).reshape(H, W, 4)[..., :3].astype(int) for v in "ab"]; x = np.abs(a - b).max(axis=2); k = int((x > 1).sum())
        total[0] += 1; total[1] += k > 0; total[2] = max(total[2], k)
        if k: ys, xs = np.nonzero(x > 1); print(f"{n}: {k} pixels, by up to {x.max()}, within {xs.min()},{ys.min()} to {xs.max()},{ys.max()}", flush=True)
        for v in "ab": (d / f"{n}-{v}.rgba").unlink()
def ages(c, name, ms=(0, 20, 60, 120, 180)):
    s.save(c, "t", 0); pal = json.loads((OUT / "t.json").read_text()); names = []
    for a in ms:
        p = list(pal); p[17] = pal[17] + a; n = f"t-{name}-{a}"; (OUT / f"{n}.json").write_text(json.dumps(p)); l = OUT / f"{n}.rgba"; l.unlink(missing_ok=True); os.symlink("t.rgba", l); names.append(n)
    compare(names)
    for n in names: (OUT / f"{n}.json").unlink(); (OUT / f"{n}.rgba").unlink()
def main():
    d = sc.Daemon()
    try:
        for look in ("sidebar=on pad=0", "sidebar=off pad=1 glow=high", "sidebar=on pad=2 theme=ice"):
            d.look(look); c = sc.Client(d); tag = look.replace(" ", "_")
            if look.startswith("sidebar=on pad=0"):
                s.panes(d); d.do("newtab", name="neon", argv=["/bin/sh", "-c", "printf '\\n\\n\\033[38;2;184;44;255mneon here\\033[m text \\033[48;2;55;13;77m deep \\033[m\\n'; sleep 600"]); d.do("focus", pane="a")
            c.run(1.5)
            def go(name, f, ms=(0, 20, 60, 120, 180)): f(); c.run(0.05); ages(c, f"{tag}-{name}", ms); c.run(0.6)
            go("work", lambda: d.say("a", "work")); go("ask", lambda: d.say("b", "ask"), (0, 100, 400, 690, 710, 3000)); go("done", lambda: d.say("b", "finish"), (0, 100, 600, 1250, 1500))
            go("pane", lambda: d.do("focus", pane="s1")); go("tab", lambda: d.do("focus", pane="t2")); go("back", lambda: d.do("focus", pane="a"))
            go("zoom", lambda: d.do("zoom", pane="a")); go("unzoom", lambda: d.do("zoom", pane="a")); go("split", lambda: d.do("split", name="x", argv=["/bin/sleep", "600"], pane="s1", data="h")); go("close", lambda: d.do("kill", pane="x"))
            go("neon", lambda: d.do("focus", pane="neon")); d.do("focus", pane="a"); c.run(1); go("overview", lambda: c.type(b"\x01w"), (0, 60, 180, 250)); c.type(b"\x1b"); c.run(0.5); c.s.close()
    finally: d.close()
    print(f"{total[0]} pictures, {total[1]} differ, the worst in {total[2]} pixels")
if __name__ == "__main__": main()
