#!/usr/bin/env python3
"""Opens one small window of ours with channels.glsl and reads the squares off screenshots."""
import pathlib, sys, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "tools"))
from stage import HERE, TMP, Stage
from PIL import Image
N = ["palette 16-255", "cursor pixel colour", "OSC 12 colour", "OSC 10", "OSC 11", "cursor style", "cursor hidden", "clock stamped just now", "cells, 4 bits a channel", "cells, 8 bits a channel", "OSC 17 selection"]
s = Stage("probe", mode="off", shaders=[str(HERE / "probes/channels.glsl")], loop="always", window=False)
try:
    t = time.time(); s.open_window(["/usr/bin/python3", str(HERE / "probes/channels.py")])
    for when, what in ((3, "before the cursor changes colour"), (5, "cursor colour just changed"), (10, "cursor hidden"), (12, "colour changed while hidden")):
        time.sleep(max(0, t + 0.6 + when - time.time())); s.shot(TMP / "p.png")
        im = Image.open(TMP / "p.png").convert("RGB"); y0 = im.height - 0
        y = next(y for y in range(150, 300) if im.getpixel((20, y))[2] < 90 and max(im.getpixel((20, y))[:2]) > 200) + 20
        print(what + ":", ", ".join(f"{n} {'ok' if im.getpixel((k * 40 + 20, y))[1] > im.getpixel((k * 40 + 20, y))[0] else 'NO'}" for k, n in enumerate(N)))
finally: s.close()
