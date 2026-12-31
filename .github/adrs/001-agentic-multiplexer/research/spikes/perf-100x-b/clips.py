#!/usr/bin/env python3
"""Short clips of what slower paces look like, drawn off screen: usage clips.py SCENES OUT

Each clip is two panes of the "work" scene (an idle one and, at the right, an agent at work) at half
size, 2 seconds, as a GIF that plays at the pace it was drawn for. The daemon's clock and the turn of the
colours are set by hand for every picture, as the daemon would send them. Also prints, for every pace of the
turning colours, the most that any pixel changes from one picture to the next: under about 4 of 255 nobody
sees a step.
"""
import pathlib, sys
import numpy as np
from PIL import Image
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import bench

ROOT = HERE.parents[5]
BOX = (546 * 2, 20 * 2, 1090 * 2, 430 * 2)         # two panes of the scene: an idle one and the one at work

def frames(chain, tex, size, pal, ms, turn_ms, every, n):
    out = []; clock0, phase0 = pal[17], (pal[34] >> 8) / 65535
    for i in range(n):
        p = list(pal); t = i * every
        p[17] = (clock0 + t) & 0xffffff
        p[34] = int(((phase0 + t / turn_ms) % 1.0) * 65535) << 8 | (pal[34] & 0xff)
        chain.uniforms(size, p); f = chain.picture(tex)
        out.append(np.frombuffer(f.read(components=3), "u1").reshape(size[1], size[0], 3)[BOX[1]:BOX[3], BOX[0]:BOX[2]])
    return out

def main():
    scenes = bench.load(sys.argv[1]); out = pathlib.Path(sys.argv[2]); out.mkdir(parents=True, exist_ok=True)
    size, tex, pal = scenes["work"]
    today = str(ROOT / "shader/phactory.glsl")
    slow = ROOT / "tmp/slow-lap.glsl"; slow.write_text(pathlib.Path(today).read_text().replace("NOW / 5200.0", "NOW / 15600.0").replace("NOW / 1500.0", "NOW / 4500.0"))
    chains = {"today": bench.Chain([today, today + ":2"], size), "slow": bench.Chain([str(slow), str(slow) + ":2"], size)}
    def gif(name, chain, every, turn=9000):
        fr = frames(chains[chain], tex, size, pal, 0, turn, every, int(2000 / every))
        ims = [Image.fromarray(f).resize(((BOX[2] - BOX[0]) // 2, (BOX[3] - BOX[1]) // 2), Image.LANCZOS) for f in fr]
        ims[0].save(out / f"{name}.gif", save_all=True, append_images=ims[1:], duration=max(every, 20), loop=0)
    gif("work-60-today", "today", 20)            # a GIF cannot play faster than 50 a second
    gif("work-30", "today", 33)
    gif("work-15", "today", 66)
    gif("work-20-slow-lap", "slow", 50)          # one lap in 15.6 s and not 5.2: the same step as today at 60
    # The turning colours alone: the scene at rest, and how far a pixel jumps between two pictures.
    size, tex, pal = scenes["rest"]
    print("the turning colours at rest: the most a pixel changes between two pictures, of 255 (and the 99.9th percentile of those that change)")
    for what, every, turn in (("today: 30 a second, a turn in 9 s", 33, 9000), ("10 a second, 9 s", 100, 9000), ("5 a second, 9 s", 200, 9000),
                              ("10 a second, a turn in 30 s", 100, 30000), ("3 a second, 90 s", 333, 90000), ("1 a second, 270 s", 1000, 270000), ("1 a second, 90 s", 1000, 90000)):
        fr = [f.astype(int) for f in frames(chains["today"], tex, size, pal, 0, turn, every, 6)]
        d = np.concatenate([np.abs(b - a).max(axis=2).ravel() for a, b in zip(fr, fr[1:])]); d = d[d > 0]
        print(f"  {what:36} most {int(d.max()) if len(d) else 0:3}   99.9%: {int(np.percentile(d, 99.9)) if len(d) else 0:3}")
if __name__ == "__main__": main()
