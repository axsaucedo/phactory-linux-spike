#!/usr/bin/env python3
"""film.py log                       plays the story once in a daemon of ours and keeps all it sent (tmp/bg4/story.log)
film.py sheet                       every idea in every moment, over the plain ground, the loud picture and the dark one
film.py clip IDEA GROUND [FROM TO] [level]    a clip of it, drawn off screen from that log at 30 pictures a second
Grounds: plain, busy, wall. wall is the picture in WP_PICTURE, and what shows it goes to tmp/ and is never committed."""
import pickle, subprocess
from bench import *
from PIL import ImageDraw
STORY = [(0, ()), (4, (("a", "work"),)), (10, (("b", "work"), ("t2", "work"))), (17, (("c", "ask"),)), (24, (("c", "y"),)), (26, (("b", "finish"),)), (32, (("c", "fail"),)), (37, (("t2", "ask"),)), (42, ())]
AT = dict(quiet=3.6, working_1=9.5, working_3=16.5, waiting=21.5, done=26.75, done_after=31.0, failed=32.45, failed_after=36.5, other_tab=41.5)
OUT = TMP / "out"; OUT.mkdir(parents=True, exist_ok=True)
def log():
    d = sc.Daemon()
    try:
        d.look("colours=always ground=swell"); c = Log(d); c.run(0.4); scene(d); c.type(b"\x1b[I"); c.run(4); t0 = time.time()
        for at, say in STORY:
            c.run(max(0, t0 + at - time.time()))
            for s in say: d.say(*s)
    finally: d.close()
    pickle.dump((t0, c.log), open(TMP / "story.log", "wb")); print(len(c.log), "messages,", sum(len(b) for t, b in c.log if t > t0) / 42 / 1024, "KiB a second")
def load(): return pickle.load(open(TMP / "story.log", "rb"))
def sheet(level=1):
    t0, l = load(); r = Replay(l); sh = Shader(); w, h = sc.COLS * 16, sc.ROWS * 33; grounds = {g: cover(picture(g), w, h) for g in ("plain", "busy", "wall")}; tile = (900, 560)
    ims = {}
    for name, at in AT.items():
        r.to(t0 + at)
        for g, back in grounds.items():
            f, _ = r.frame(back)
            for i in IDEAS: ims[g, i, name] = sh.run(f, bg(r.pal, i, level)).resize(tile, Image.LANCZOS)
    for g in grounds:
        for i in IDEAS:
            o = Image.new("RGB", (tile[0] * 3 + 20, (tile[1] + 40) * 3), "#222222"); d = ImageDraw.Draw(o)
            for n, name in enumerate(AT):
                x, y = n % 3 * (tile[0] + 10), n // 3 * (tile[1] + 40); o.paste(ims[g, i, name], (x, y + 34)); d.text((x + 6, y + 2), f"{i}: {name.replace('_', ' ')}", font=sc.font(True), fill="#dddddd")
            o.save(OUT / f"sheet-{i}-{g}.jpg", quality=88)
    keys = ["quiet", "working_1", "working_3", "waiting", "done", "failed"]; s = (560, 348)
    for g in grounds:
        o = Image.new("RGB", (s[0] * 6 + 50, (s[1] + 40) * len(IDEAS)), "#222222"); d = ImageDraw.Draw(o)
        for b, i in enumerate(IDEAS):
            for a, name in enumerate(keys): o.paste(ims[g, i, name].resize(s, Image.LANCZOS), (a * (s[0] + 10), b * (s[1] + 40) + 34)); d.text((a * (s[0] + 10) + 6, b * (s[1] + 40) + 2), f"{i}: {name.replace('_', ' ')}", font=sc.font(True), fill="#dddddd")
        o.save(OUT / f"overview-{g}.jpg", quality=88)
def clip(idea, ground, a=0, b=42, level=1, fps=30):
    t0, l = load(); r = Replay(l); sh = Shader(); w, h = sc.COLS * 16, sc.ROWS * 33; back = cover(picture(ground), w, h); f = OUT / f"{idea}-{ground}.mp4"
    p = subprocess.Popen(["ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{w}x{h}", "-r", str(fps), "-i", "-", "-vf", "scale=1600:-2:flags=lanczos", "-c:v", "libx264", "-crf", "20", "-preset", "medium", "-pix_fmt", "yuv420p", str(f)], stdin=subprocess.PIPE)
    for n in range(int((float(b) - float(a)) * fps)): r.to(t0 + float(a) + n / fps); p.stdin.write(sh.run(r.frame(back)[0], bg(r.pal, idea, int(level))).tobytes())
    p.stdin.close(); p.wait(); print(f)
if __name__ == "__main__": dict(log=log, sheet=sheet, clip=clip)[sys.argv[1]](*sys.argv[2:])
