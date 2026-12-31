#!/usr/bin/env python3
"""The pictures and numbers that ph sends, at a large window (169 x 51 cells of 16 x 33, 2704 x 1698 pixels), kept
in tmp/scenes for bench.swift and look.py: at rest, with agents at work, in a switch of tabs, between panes, under a popup.
Run with tmp/venv/bin/python -B from the worktree's root."""
import json, os, pathlib, sys
ROOT = pathlib.Path(__file__).resolve().parents[6]
os.environ["PH_SHADER_SOCK"] = "~/.ph-pfa-scenes"
sys.path.insert(0, str(ROOT / "tools"))
import shadercheck as sc
import numpy as np
sc.COLS, sc.ROWS = 169, 51
W, H, ORGY = 2704, 1698, 7
OUT = ROOT / "tmp/scenes"; OUT.mkdir(parents=True, exist_ok=True)

def save(c, name, age=None):
    grid = np.asarray(c.image()).astype(int)
    y, x = np.mgrid[0:H, 0:W]                    # a dim smooth picture behind the text, as a wallpaper at 14%
    back = np.stack([18 + 14 * np.sin(x / 300 + y / 500), 14 + 12 * np.sin(x / 410), 22 + 12 * np.cos(y / 350 + x / 900)], axis=2)
    im = back.copy(); g = im[ORGY:ORGY + 51 * 33]; ink = grid.max(axis=2, keepdims=True) > 0; np.copyto(g, grid, where=ink)
    np.dstack([im.clip(0, 255).astype(np.uint8), np.full((H, W), 255, np.uint8)]).tofile(OUT / f"{name}.rgba")
    pal = list(c.pal)
    if age is not None:                          # the clock that long after the newest event
        now = pal[17]; stamps = [pal[16 + i] >> 8 for i in (7, 10, 16, 17, 228, 238)] + [pal[16 + 88 + 6 * i + 4] >> 8 for i in range(19)]
        newest = max((s for s in stamps if s and (now - s * 4) % 262144 < 1000), key=lambda s: -((now - s * 4) % 262144), default=None)
        if newest: pal[17] = newest * 4 + age
        else: print("no event in", name)
    (OUT / f"{name}.json").write_text(json.dumps(pal)); print(name, "panes", pal[20] >> 16, "tabs", pal[20] >> 8 & 255, "neon", [hex(p) for p in pal[218:224]])

def panes(d):
    text = ["/bin/sh", "-c", "head -140 src/fx.rs; sleep 600"]
    d.agent("newtab", "a"); d.do("kill", pane="p1")
    d.agent("split", "b", pane="a", data="h"); d.do("split", name="s1", argv=text, cwd=str(ROOT), pane="b", data="v")
    for n in ("t2", "t3"):
        d.agent("newtab", n, n); d.do("split", name=n + "s", argv=text, cwd=str(ROOT), pane=n, data="h"); d.do("split", name=n + "v", argv=text, cwd=str(ROOT), pane=n, data="v")
    d.do("focus", pane="a")

def main():
    d = sc.Daemon()
    try:
        d.look("sidebar=on"); c = sc.Client(d)
        panes(d); c.run(1.5); save(c, "rest")
        d.say("a", "work"); d.say("b", "work"); c.run(1.5); save(c, "work")
        d.do("focus", pane="s1"); c.run(0.06); save(c, "pane", 60); c.run(1)
        d.do("focus", pane="t2"); c.run(0.06); save(c, "switch", 60); c.run(1)
        d.do("focus", pane="a"); c.run(1); d.do("zoom", pane="a"); c.run(1); save(c, "popup")
    finally: d.close()
if __name__ == "__main__": main()
