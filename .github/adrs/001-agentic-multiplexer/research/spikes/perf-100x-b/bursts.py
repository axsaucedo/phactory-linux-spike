#!/usr/bin/env python3
"""How many frames the daemon sends after one event, in steps of 100 ms: usage bursts.py

A headless client with the shader, as scenes.py, colours off so that only the event itself is counted.
Every frame is a picture in Ghostty. Says for how long the daemon sends at its fastest pace, 125 a second.
"""
import os, pathlib, sys, time
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[5] / "tools"))
os.environ["PH_SHADER_SOCK"] = "~/.ph-pfb-bu"
import shadercheck as sc
sc.COLS, sc.ROWS = 169, 51

def burst(c, what, act, secs=2.0):
    times = []; feed = c.feed
    def count(b): times.append(time.time()); feed(b)
    c.feed = count; t0 = time.time(); act(); c.run(secs); c.feed = feed
    bins = [sum(1 for t in times if i * 0.1 <= t - t0 < (i + 1) * 0.1) for i in range(int(secs * 10))]
    last = max((t - t0 for t in times), default=0)
    print(f"{what:34} {len(times):4} frames, the last after {last * 1000:5.0f} ms; in each 100 ms: {' '.join(map(str, bins))}", flush=True)

def main():
    d = sc.Daemon()
    try:
        c = sc.Client(d); c.run(0.4)
        d.agent("newtab", "a"); d.do("kill", pane="p1")
        for new, of, how in (("b", "a", "h"), ("c", "b", "h"), ("d", "a", "v"), ("e", "b", "v"), ("f", "c", "v")): d.agent("split", new, pane=of, data=how)
        d.agent("newtab", "t2"); d.do("focus", pane="a"); d.look("sidebar=on colours=off"); c.type(b"\x1b[I"); c.run(2.0)
        burst(c, "a change of pane", lambda: d.do("focus", pane="f"))
        burst(c, "a tab switch", lambda: d.do("focus", pane="t2"))
        burst(c, "and back", lambda: d.do("focus", pane="a"))
        burst(c, "one key typed", lambda: c.type(b"x"))
        burst(c, "a popup opens", lambda: d.do("popup", argv=[str(sc.FAKE), "sh"], title="q", size="60x60"))
        burst(c, "and closes", lambda: c.type(b"\x1b[27u"))
        burst(c, "an agent starts to work", lambda: d.say("b", "work"), 3.0)
        burst(c, "it finishes (done, not seen)", lambda: d.say("b", "finish"), 3.0)
        burst(c, "an agent asks (blocked)", lambda: d.say("c", "ask"), 8.0)
        burst(c, "a pane opens", lambda: d.agent("split", "g", pane="a", data="h"))
        burst(c, "a pane closes", lambda: d.do("kill", pane="g"))
    finally: d.close()
if __name__ == "__main__": main()
