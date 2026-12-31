#!/usr/bin/env python3
"""film.py OUTDIR [panes=1] [yours=1] [knob=value...]    A story in a real window of ours, behind what he does: calm, agents work, one
asks, it is answered, one finishes, one fails. Writes story.mp4, a still of each moment, and says which app was in front all along."""
import re, threading
from stage import *
def front(): return " ".join(re.findall(r'^"[^"]*"|pid = \d+', subprocess.run("lsappinfo info $(lsappinfo front)", shell=True, capture_output=True, text=True).stdout, re.M)[:2])
class Watch:
    def __init__(self): self.seen = [front()]; self.on = True; self.t = threading.Thread(target=self.run); self.t.start()
    def run(self):
        while self.on:
            f = front()
            if f != self.seen[-1]: self.seen.append(f)
            time.sleep(0.2)
    def end(self): self.on = False; self.t.join(); print("in front:", " -> ".join(self.seen), flush=True)
def record(w, secs, out, name):
    d = out / f"{name}-frames"; subprocess.run(["rm", "-rf", str(d)]); return subprocess.Popen([tool("wincap"), w.id, str(secs), str(d)], stdout=subprocess.DEVNULL), d
def join(p, d, out, name):
    p.wait(); t = [float(x) for x in (d / "times.txt").read_text().split()]; fs = sorted(d.glob("*.jpg"))
    (d / "list").write_text("".join(f"file '{f}'\nduration {max(b - a, 0.001):.4f}\n" for f, a, b in zip(fs, t, t[1:] + [t[-1] + 0.03])))
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", str(d / "list"), "-vf", "fps=30,scale=1800:-2", "-c:v", "libx264", "-crf", "17", "-preset", "slow", "-pix_fmt", "yuv420p", str(out / f"{name}.mp4")], check=True)
    subprocess.run(["rm", "-rf", str(d)]); gaps = sorted(b - a for a, b in zip(t, t[1:])); print(f"{name}: {len(t)} frames in {t[-1] - t[0]:.1f} s, half of them within {1000 * gaps[len(gaps) // 2]:.0f} ms", flush=True)
# Three panes: what happens is in a pane here. One pane: it is in other tabs, and the whole picture can be seen.
STORY = [(0, "calm", None), (13, "working", (("a", "work"), ("b", "work"))), (25, "waiting", (("c", "ask"),)), (39, "answered", (("c", "y"),)), (44, "done", (("t2", "work"), ("t2", "finish"))), (55, "failed", (("t3", "work"), ("t3", "fail"))), (64, "end", None)]
ONE = [(0, "calm", None), (13, "working", (("a", "work"), ("t2", "work"), ("t4", "work"))), (25, "waiting", (("t3", "ask"),)), (39, "answered", (("t3", "y"),)), (44, "done", (("t2", "finish"),)), (55, "failed", (("t4", "fail"),)), (64, "end", None)]
def main():
    out = pathlib.Path(sys.argv[1]).resolve(); out.mkdir(parents=True, exist_ok=True); knobs = dict(a.split("=") for a in sys.argv[2:]); knobs = {k: int(v) if v.isdigit() else v for k, v in knobs.items()}; panes = knobs.pop("panes", 3); yours = knobs.pop("yours", 0); story = ONE if panes == 1 else STORY
    watch = Watch(); d = daemon(); w = None
    try:
        w = Window(d, knobs, yours=bool(yours), loop="always" if yours else "false"); time.sleep(0.5); scene(d, panes); awake(d); time.sleep(3); d.look("colours=always"); time.sleep(6)
        p, frames = record(w, story[-1][0] + 1, out, "story"); t0 = time.time(); time.sleep(0.8); t0 = time.time()
        for (at, name, say), (nxt, _, _) in zip(story, story[1:]):
            time.sleep(max(0, t0 + at - time.time()))
            for s in say or (): d.say(*s); time.sleep(0.3)
            time.sleep(max(0, t0 + (at + 1.4 if name in ("done", "failed") else at + (nxt - at) * 0.75) - time.time())); w.shot(out / f"{name}.png")
            if name in ("done", "failed"): time.sleep(max(0, t0 + nxt - 1.5 - time.time())); w.shot(out / f"{name}-later.png")
        join(p, frames, out, "story")
    finally:
        if w: w.close()
        d.close(); time.sleep(1); watch.end()
if __name__ == "__main__": main()
