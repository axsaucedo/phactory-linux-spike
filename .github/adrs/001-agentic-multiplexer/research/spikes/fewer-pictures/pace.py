#!/usr/bin/env python3
"""How many pictures ph asks Ghostty for in each state, and how long a key takes to its first picture and to the end of its
glide, awake and resting. No window: the headless client of tools/shadercheck.py at a large window size, 10 panes, the sidebar.

  tmp/venv/bin/python -B pace.py [PH] [SETTINGS...]     PH is the binary, so that an older one can be compared;
                                                        SETTINGS are given to `ph look` first
Every write of ph is a picture in Ghostty. "Resting" is made with the fake clock (PH_NOW_FILE), two minutes ahead."""
import os, pathlib, statistics as st, sys, time
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parents[5]
sys.path.insert(0, str(ROOT / "tools")); os.environ["PH_SHADER_SOCK"] = "~/.ph-pf-pace"
import shadercheck as sc
sc.COLS, sc.ROWS = 169, 51
if len(sys.argv) > 1: sc.PH = pathlib.Path(sys.argv[1]).resolve()
sc.Client.feed = lambda self, b: feed(self, b)      # the numbers only: drawing the cells in Python takes longer than a tick
import re
def feed(c, b):
    for m in re.finditer(rb"\x1b\]4((?:;\d+;#[0-9a-f]{6})+)\x1b\\", b):
        for i, v in re.findall(rb";(\d+);#([0-9a-f]{6})", m[1]): c.pal[int(i)] = int(v, 16)
    c.at.append((time.perf_counter(), [c.pal[16 + i] >> 8 for i in (7, 10, 17)], b"\x1b[?2026h" in b))
minute = [0]
def later(d): minute[0] += 2; d.now(f"2026-12-26 {9 + minute[0] // 60:02}:{minute[0] % 60:02}")
def rate(c, what, secs, act=lambda: None):
    c.at = []; act(); c.run(secs); print(f"{what:46}{len(c.at):6} pictures in {secs} s {len(c.at) / secs:7.1f} a second", flush=True)
def key(c, k, slot, secs=0.5):
    """ms to the first frame that shows the move, to the first picture in which it is over, and pictures till then."""
    c.at = []; t = time.perf_counter(); c.type(k); c.run(secs)
    first = next(i for i, a in enumerate(c.at) if a[1][slot]); over = next(i for i, a in enumerate(c.at) if i > first and not a[1][slot])
    return (c.at[first][0] - t) * 1000, (c.at[over][0] - t) * 1000, over - first + 1
def main():
    d = sc.Daemon()
    try:
        c = sc.Client(d); c.at = []; c.run(0.4); d.agent("newtab", "a"); d.do("kill", pane="p1")
        for new, of, how in (("b", "a", "h"), ("c", "b", "h"), ("d", "a", "v"), ("e", "b", "v"), ("f", "c", "v"), ("g", "a", "h"), ("h", "d", "h"), ("i", "e", "h"), ("j", "f", "h")): d.agent("split", new, pane=of, data=how)
        d.agent("newtab", "t2"); d.do("focus", pane="a"); d.look("sidebar=on colours=auto motion=on " + " ".join(sys.argv[2:])); c.type(b"\x1b[I"); c.run(2)
        old = "before" in str(sc.PH)                       # it knows no fake clock
        rate(c, "at rest, nobody at work", 5)
        d.say("b", "work"); d.say("e", "work"); c.run(1); rate(c, "two agents at work", 5)
        rate(c, "and one asks: the next 6 s", 6, lambda: d.say("c", "ask"))
        for p in "be": d.say(p, "finish")
        c.run(2); d.say("c", "finish"); c.run(2); rate(c, "one asks, nobody at work: the next 6 s", 6, lambda: d.say("c", "ask"))
        for n, s in (("focus pane", 0), ("change tab", 1)):
            rows = {"awake": [], "resting": []}
            for i in range(40):
                rest = i % 4 > 1
                if rest and old: continue
                if rest: later(d); c.run(1.9)
                else: c.run(0.3)
                k = (b"\x0c" if i % 2 == 0 else b"\x08") if s == 0 else (b"\x1b2" if i % 2 == 0 else b"\x1b1")
                rows["resting" if rest else "awake"].append(key(c, k, s))
            for w, r in rows.items():
                if r: print(f"{n}, {w:8}{len(r):4} times: first picture after {st.median(x[0] for x in r):5.2f} ms (worst {max(x[0] for x in r):5.2f}), over after {st.median(x[1] for x in r):5.1f} ms (worst {max(x[1] for x in r):5.1f}), {st.median(x[2] for x in r):.0f} pictures", flush=True)
        if old: return
        d.say("b", "work"); d.say("e", "work"); c.run(1); later(d); c.run(2.5); rate(c, "idle: two at work, one blocked", 5)
        d.say("c", "y"); c.run(1); later(d); c.run(2.5); rate(c, "idle, and one asks: the next 6 s", 6, lambda: d.say("c", "ask")); rate(c, "and after that", 5)
    finally: d.close(); (d.dir / "settings.json").unlink(missing_ok=True)      # make shader-check has the same folder and wants the defaults
if __name__ == "__main__": main()
