#!/usr/bin/env python3
"""measure.py place | cost [knob=value...] | load | mask       Each opens one window of ours at a large size, behind what he does.
place: is the picture where the shader thinks it is, and how bright does it get.   cost: CPU and GPU of our own Ghostty.
load: how long Ghostty takes to show a new shader of ours, and a new window developing the characters.
mask: the same for masks of growing size, and how long Ghostty takes to start showing one."""
import re, sys
from stage import *
from preview import cover, np, Image
import mask as masks
def gpu(pid):
    out = subprocess.run(["ioreg", "-r", "-c", "AGXDeviceUserClient", "-l", "-w0"], capture_output=True, text=True).stdout
    return sum(int(x) for b in out.split("+-o ")[1:] if f'"pid {pid},' in b for x in re.findall(r'"accumulatedGPUTime"=(\d+)', b)) / 1e9
def cpu(pid):
    p = subprocess.run(["ps", "-o", "cputime=", "-p", str(pid)], capture_output=True, text=True).stdout.strip().split(":")
    return sum(float(x) * 60 ** i for i, x in enumerate(reversed(p)))
def cost(w, name, secs=6):
    a = (cpu(w.pid), gpu(w.pid), time.time()); end = time.time() + secs
    while time.time() < end: time.sleep(0.25)
    b = (cpu(w.pid), gpu(w.pid), time.time()); s = b[2] - a[2]
    print(f"{name:58s} cpu {100 * (b[0] - a[0]) / s:5.1f}%  gpu {100 * (b[1] - a[1]) / s:5.1f}%", flush=True)
def place():
    pic = Image.open(PICTURE).convert("RGB")
    for size in ((169, 51), (169, 24), (60, 48)):
        d = daemon(); w = None
        try:
            w = Window(d, size=size, yours=False, light=False, chrome=False, command="printf '\\033[?25l'; exec sleep 60"); f = TMP / "place.png"; w.shot(f)
            im = np.asarray(Image.open(f).convert("RGB")).astype(float); im[:40] = 0   # "Last login"
        finally:
            if w: w.close()
            d.close()
        h, wd = im.shape[:2]; want = np.asarray(cover(pic, wd, h)).astype(float); want[:40] = 0; a = im.sum(axis=2); b = want.sum(axis=2); a -= a.mean(); best = []
        for dy in range(-3, 4):
            for dx in range(-3, 4):
                r = np.roll(b, (dy, dx), (0, 1))[8:-8, 8:-8]; r = r - r.mean(); k = a[8:-8, 8:-8]
                best.append((float((k * r).sum() / np.sqrt((k * k).sum() * (r * r).sum())), dx, dy))
        print(f"{wd}x{h}: best match {max(best)[0]:.4f} at {max(best)[1:]} pixels off; brightest {im[48:-8, 8:-8].max():.0f} of 255 on screen", flush=True)
def cost_():
    d = daemon(); w = None
    try:
        w = Window(d, dict(a.split("=") for a in sys.argv[2:]), yours=False, loop="false"); time.sleep(0.5); scene(d); awake(d); d.look("colours=active"); knobs = dict(a.split("=") for a in sys.argv[2:])   # keys sent past a client do not count as his, so colours=always stands for him being active
        for yours, loop in ((False, "false"), (True, "always")):
            w.yours, w.loop = yours, loop
            for light in (False, True):
                w.light = light; w.change(**knobs); d.look(f"wallpaper={'medium' if light else 'off'}"); tag = ("other shaders + " if yours else "") + "ph" + (" + picture light" if light else "")
                for p in ("a", "b"): d.say(p, "finish")
                time.sleep(16); cost(w, f"{tag}: at rest"); d.look("colours=always"); time.sleep(1)
                cost(w, f"{tag}: you are active"); d.look("colours=active")
                for p in ("a", "b"): d.say(p, "work")
                time.sleep(12); cost(w, f"{tag}: at rest, 2 agents work")
    finally:
        if w: w.close()
        d.close()
def load():
    """The window is dark blue until the shader runs, so a shot says whether it does."""
    d = daemon(); w = None
    try:
        w = Window(d, dict(round=3, treat=4), yours=False, loop="false"); t0 = time.time(); awake(d); d.look("colours=always")
        for i in range(12):
            try: w.shot(TMP / f"born-{i}.png"); print(f"born-{i}.png {time.time() - t0:.1f} s after the window", flush=True)
            except subprocess.CalledProcessError: print(f"no picture yet at {time.time() - t0:.1f} s", flush=True)
            time.sleep(0.4)
        scene(d); time.sleep(2)
        def seen(): w.shot(f := TMP / "load.png"); return np.asarray(Image.open(f).convert("RGB")).astype(float)[1000:1600, 200:1200].mean()
        for name, k in (("characters to iteration 2", dict(round=3)), ("to iteration 3", {}), ("to iteration 1", dict(iter=1)), ("to iteration 3", {})):
            a = seen(); c = cpu(w.pid); t = time.time(); w.change(**k)
            while abs(seen() - a) < 0.25 and time.time() - t < 20: time.sleep(0.02)
            print(f"{name:28s} {time.time() - t:5.2f} s, {cpu(w.pid) - c:.2f} s of CPU", flush=True); time.sleep(2)
        w.opacity = 0.001
        w.light = False; w.change()
        for k in ("chars", "braille"):
            d.do("newtab", name=k, argv=[sys.executable, "-B", str(HERE / "cells.py"), k, "30"], cwd=str(ROOT)); time.sleep(5); w.shot(TMP / f"cells-{k}.png")
    finally:
        if w: w.close()
        d.close()
def mask_():
    m = TMP / "mask.png"; d = daemon(); w = None
    try:
        w = Window(d, yours=False, loop="false", light=False); time.sleep(0.5); scene(d); awake(d); d.look("colours=always"); time.sleep(1); cost(w, "no mask: you are active")
        f = w.dir / "mask.glsl"; plain = w.cfg.read_text()
        for x, y in ((64, 36), (160, 90), (320, 180), (640, 360)):
            f.write_text(masks.build(m, x, y, (1200, 675))); w.cfg.write_text(plain.replace(f"custom-shader = {CHROME}", f"custom-shader = {f}\ncustom-shader = {CHROME}")); t = cpu(w.pid); os.kill(w.pid, signal.SIGUSR2); time.sleep(3); t = cpu(w.pid) - t
            cost(w, f"mask {x}x{y}, {f.stat().st_size // 1024} kB of text, {t:.1f} s of CPU to load: active"); w.shot(TMP / f"mask-{x}.png")
    finally:
        if w: w.close()
        d.close()
if __name__ == "__main__": dict(place=place, cost=cost_, load=load, mask=mask_)[sys.argv[1]]()
