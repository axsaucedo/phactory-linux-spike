#!/usr/bin/env python3
"""Can the shader arrive while Ghostty runs, from one optional include line? And does it work last in the
chain, after others? Their files are in SHADERS, with : between them. Our window, our config: a main file with those shaders and `config-file = ?...`."""
import os, pathlib, signal, sys, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "tools"))
from stage import HERE, TMP, Stage
from PIL import Image
others = [x for x in os.environ.get("SHADERS", "").split(":") if x]
inc = TMP / "ph-ghostty.conf"; inc.unlink(missing_ok=True)
s = Stage("ship", shaders=others, loop="always", extra=f"config-file = ?{inc}")
def border():     # coloured pixels on the left edge of the first pane, where only our shader draws colour
    s.do("input", data="\x1b[I"); time.sleep(0.5); s.shot(TMP / "ship.png"); im = Image.open(TMP / "ship.png").convert("RGB")
    return sum(max(im.getpixel((x, 700))) > 150 for x in range(3, 14)), im.getpixel((8, 700))
try:
    a, b, *_ = s.scene(); time.sleep(1.2); print("the others only         ", border())
    inc.write_text(f"custom-shader = {HERE / 'phactory.glsl'}\n"); s.proc.send_signal(signal.SIGUSR2); time.sleep(1.2); print("include written, reloaded", border())
    s.do("focus", pane=b); time.sleep(0.09); s.shot(TMP / "ship-move.png")
    inc.unlink(); s.proc.send_signal(signal.SIGUSR2); time.sleep(1.2); print("include removed, reloaded", border())
finally: s.close(); inc.unlink(missing_ok=True)
