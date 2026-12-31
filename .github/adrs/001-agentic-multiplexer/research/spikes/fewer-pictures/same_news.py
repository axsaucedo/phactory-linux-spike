#!/usr/bin/env python3
"""That the picture at a time after an agent asks, finishes or fails is the same from two builds of ph; only how often one is
drawn may differ. Also the largest step of a pixel from one picture to the next while a blocked agent breathes, at 8 and at 33 ms.
  tmp/venv/bin/python -B same_news.py OLD_PH NEW_PH"""
import os, pathlib, sys
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parents[5]
sys.path.insert(0, str(ROOT / "tools")); os.environ["PH_SHADER_SOCK"] = "~/.ph-pf-news"
import numpy as np, shadercheck as sc
STAMPS = [7, 10, 16, 17, 228, 229, 230, 235, 238] + [24 + 4 * i + 2 for i in range(16)] + [88 + 6 * i + k for i in range(11) for k in (4, 5)]
def at(pal, age):
    """The numbers `age` ms after the event: every stamp moved to one place, the colours where they started."""
    p = list(pal); p[17] = 400000 + age; p[34] = 0x400000 | p[34] & 255; p[37] = 0
    for i in STAMPS:
        if p[16 + i] >> 8: p[16 + i] = 100000 % 65536 << 8 | p[16 + i] & 255
    return p
def shots(ph, ages):
    sc.PH = pathlib.Path(ph).resolve(); d = sc.Daemon(); out = {}
    try:
        c = sc.Client(d); d.agent("newtab", "a"); d.do("kill", pane="p1"); d.agent("split", "b", pane="a", data="h"); d.agent("newtab", "t2"); d.do("focus", pane="a"); c.type(b"\x1b[I"); c.run(1.5)
        for what in ("ask", "y", "finish", "fail"):
            d.say("b", what); c.run(0.3)
            if what == "y": continue
            pal = list(c.pal); c.run(6.5); out[what] = (c.image(), pal)
    finally: d.close()
    sh = sc.Shader(); pic = {(w, a): np.asarray(sh.run(im, at(p, a))).astype(int) for w, (im, p) in out.items() for a in ages}
    im, p = out["ask"]
    step = {ms: max(int(np.abs(np.asarray(sh.run(im, at(p, a))).astype(int) - np.asarray(sh.run(im, at(p, a + ms)))).max()) for a in range(740, 1500, 40)) for ms in (8, 33)}
    return pic, step
ages = (0, 60, 150, 400, 690, 710, 1000, 1290, 1310, 1590, 2500, 4000, 5500, 5990)
(a, _), (b, step) = shots(sys.argv[1], ages), shots(sys.argv[2], ages)
worst = max(((np.abs(a[k] - b[k]).max(), (np.abs(a[k] - b[k]).max(axis=2) > 0).sum(), k) for k in a), key=lambda x: x[:2])
print(f"{len(a)} pictures; the largest difference is {worst[0]} of 255 in {worst[1]} pixels ({worst[2]})")
print("a blocked agent's breath, largest step of a pixel from one picture to the next:", ", ".join(f"{v} of 255 every {k} ms" for k, v in step.items()))
assert np.abs(b["ask", 690] - b["ask", 1000]).max() > 0      # they do move
sys.exit(int(worst[0] > 0))
