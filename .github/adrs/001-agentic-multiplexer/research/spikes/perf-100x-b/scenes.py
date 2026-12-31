#!/usr/bin/env python3
"""Makes the scenes the timings run on, once: a picture of the cells and the palette, for each state.

  scenes.py OUT        writes OUT/<state>.png and OUT/<state>.json at a large window size
                       (169 x 51 cells of 16 x 33, in 2704 x 1698 pixels), sidebar on, 10 panes

It uses the headless client and the small terminal of tools/shadercheck.py, with a daemon of its own
on ~/.ph-pfb-sc-<pid>.sock. No window. Also prints what the daemon sends in each state: frames,
palette changes and bytes a second, which is how many pictures Ghostty would draw.
"""
import json, os, pathlib, sys, time
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[5]
sys.path.insert(0, str(ROOT / "tools"))
os.environ["PH_SHADER_SOCK"] = "~/.ph-pfb-sc"
import shadercheck as sc
from PIL import Image

sc.COLS, sc.ROWS = 169, 51
W, H = 2704, 1698

def snap(c, out, name):
    im = Image.new("RGB", (W, H)); im.paste(c.image(), (0, 7))      # 15 spare pixels: Ghostty puts half above
    im.save(out / f"{name}.png"); (out / f"{name}.json").write_text(json.dumps(c.pal))

def rate(c, secs, what):
    """Frames, frames with palette entries, and bytes a second that the daemon sends."""
    n = [0, 0, 0]; feed = c.feed
    def count(b):
        n[0] += 1; n[1] += b"\x1b]4;" in b; n[2] += len(b); feed(b)
    c.feed = count; c.run(secs); c.feed = feed
    print(f"{what:34} {n[0] / secs:6.1f} frames/s  {n[1] / secs:6.1f} with numbers/s  {n[2] / secs:8.0f} bytes/s", flush=True)

def main():
    out = pathlib.Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
    d = sc.Daemon()
    try:
        c = sc.Client(d); c.run(0.4)
        # 10 panes in the first tab, 5 more tabs, the sidebar on.
        d.agent("newtab", "a"); d.do("kill", pane="p1")
        for new, of, how in (("b", "a", "h"), ("c", "b", "h"), ("d", "a", "v"), ("e", "b", "v"), ("f", "c", "v"), ("g", "a", "h"), ("h", "d", "h"), ("i", "e", "h"), ("j", "f", "h")):
            d.agent("split", new, pane=of, data=how)
        for n, f in (("t2", "docs"), ("t3", "deploy"), ("t4", "web"), ("t5", "infra")): d.agent("newtab", n, f)
        d.agent("split", "u", pane="t2", data="h")
        d.do("focus", pane="a"); d.look("sidebar=on"); c.type(b"\x1b[I"); c.run(1.0)
        for p in "abcdefghij":
            for t in ("cargo build --release", "   Compiling phactory v0.1.0", "    Finished release in 12.3s", "make test: 184 passed, 0 failed", "git status", "On branch main, nothing to commit"): d.say(p, t)
        c.run(1.5)
        snap(c, out, "rest"); rate(c, 4, "rest, mains, colours turn")
        d.power("battery"); c.run(9); rate(c, 4, "rest, battery, 9 s after a key")
        d.power("mains"); c.run(2)
        d.look("colours=off"); c.run(2); rate(c, 4, "rest, colours=off"); d.look("colours=auto"); c.run(1)
        d.look("motion=off"); c.run(2); rate(c, 4, "rest, motion=off"); d.look("motion=on"); c.run(1)
        d.say("b", "work"); c.run(1.0); snap(c, out, "work"); rate(c, 4, "one agent works, mains")
        d.look("colours=off"); c.run(2); rate(c, 4, "one agent works, colours=off"); d.look("colours=auto"); c.run(1)
        d.say("b", "finish"); c.run(3.0); rate(c, 4, "after it finished (done, unseen)")
        c.type(b"\x1b[O"); c.run(1.0); rate(c, 4, "window without the focus"); c.type(b"\x1b[I"); c.run(0.5)
        # A change of pane, 60 ms in; a tab switch, 60 ms in; a popup opening, 60 ms in and open.
        d.do("focus", pane="f"); c.run(0.06); snap(c, out, "pane"); rate(c, 0.3, "a change of pane (0.3 s)")
        d.do("focus", pane="t2"); c.run(0.06); snap(c, out, "tab"); rate(c, 0.3, "a tab switch (0.3 s)")
        d.do("focus", pane="a"); c.run(1.0)
        d.do("popup", argv=[str(sc.FAKE), "sh"], title="a question", size="60x60"); c.run(0.06); snap(c, out, "popup-opening"); c.run(1.0); snap(c, out, "popup")
        rate(c, 2, "a popup open, at rest")
        c.type(b"\x1b[27u"); c.run(1.0)
        # Typing: what one key makes the daemon send.
        d.do("focus", pane="a"); c.run(0.5)
        n = [0, 0]; feed = c.feed
        def count(b): n[0] += 1; n[1] += b"\x1b]4;" in b; feed(b)
        c.feed = count
        for ch in b"echo hello":
            c.type(bytes([ch])); c.run(0.12)
        c.run(0.6); c.feed = feed
        print(f"10 keys, 120 ms apart: {n[0]} frames, {n[1]} with numbers, over 1.8 s; at rest that stretch has {1.8 * 30:.0f}")
    finally: d.close()
if __name__ == "__main__": main()
