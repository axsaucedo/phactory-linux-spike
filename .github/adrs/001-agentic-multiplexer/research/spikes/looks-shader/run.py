#!/usr/bin/env python3
"""Showpieces: ./run.py <name>   opens our own Ghostty window, plays it, and closes it.

  all       everything below in one go, about 40 s
  tabs      idle, switching, a tab asking for you, one that is done
  focus     focus moving between panes
  split     a pane opening and closing
  zoom      a pane filling the tab and going back; a divider moved
  states    working, blocked, done, error
  popup     a finder over the panes
  sidebar   the sidebar sliding in and out
  many      22 panes, states changing all over
  play      just the window, with your keys (C-a is the prefix); close it to end

The window comes to the front: stock Ghostty cannot open one behind the others.

Options: --yours  other shaders chained with ours: their files in SHADERS, with : between them
         --light  a light theme       --live  keep the slow lights running while agents work
         --stamp  Ghostty's own animation loop runs the clock instead of the daemon
         --poke   the daemon stamps the clock and asks for each frame by touching one blank cell
         --record write media/<name>.mp4 from our window only
"""
import os, pathlib, subprocess, sys, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent / "tools"))
from stage import HERE, TMP, Stage
W = time.sleep

def tabs(s, a, b, c, d, e, f):
    for t in (2, 3, 4, 1): s.do("tab", a=t); W(0.7)
    s.state(d, "blocked", "deploy to staging?"); W(3); s.state(e, "done"); W(2.2)
    s.do("tab", a=2); W(1.2); s.state(d, "idle"); W(0.8); s.do("tab", a=1); W(1)
def focus(s, a, b, c, *_):
    for p in (b, c, a, b, a, c, a): s.do("focus", pane=p); W(0.55)
    for p in (b, c, a, b, c, a): s.do("focus", pane=p); W(0.12)      # faster than the animation
    W(0.8)
def split(s, a, b, c, *_):
    x = s.agent("split", "shell", "api", pane=b); W(0.9); y = s.agent("split", "reviewer", "api", pane=a, data="v"); W(0.9)
    s.do("kill", pane=x); W(0.9); s.do("kill", pane=y); W(1.1)
def zoom(s, a, b, c, *_):
    s.do("focus", pane=c); W(0.6)
    for _ in range(2): s.do("zoom"); W(0.8); s.do("zoom"); W(0.8)
    s.do("resize-pane", pane=c, data="U", a=8); W(0.7); s.do("resize-pane", pane=c, data="L", a=20); W(0.7)
    s.do("resize-pane", pane=c, data="R", a=20); s.do("resize-pane", pane=c, data="D", a=8); W(1)
def states(s, a, b, c, *_):
    s.state(b, "working"); s.state(c, "working"); W(2.2); s.state(c, "done"); W(1.8); s.state(b, "blocked", "run make release?"); W(4.5)
    s.state(b, "working"); W(1.2); s.state(b, "error"); W(1.6); s.state(b, "idle"); s.state(c, "idle"); W(0.6)
def popup(s, *_):
    for _ in range(2): s.do("popup"); W(1.4); s.do("popup"); W(0.9)
def sidebar(s, *_):
    s.do("sidebar"); W(1.4); s.do("tab", a=2); W(0.8); s.do("tab", a=1); W(0.8); s.do("sidebar"); W(1)
def many(s, a, *_):
    s.do("sidebar") if "--side" in sys.argv else None
    s.do("tab", a=4); lv = [_[-1]]
    n = 0
    while len(lv) < 22:
        big = lv.pop(0); n += 1
        lv += [big, s.agent("split", ("builder", "reviewer", "shell")[n % 3], "api", pane=big, data="v" if n in (2, 3, 8, 9, 10, 11, 12, 13, 14, 15) else "h")]; W(0.12)
    for i, p in enumerate(lv): s.state(p, "working"); W(0.03)
    W(1)
    for i in (3, 9, 14, 20): s.state(lv[i], "blocked", "may I?"); W(0.4); s.state(lv[(i * 7) % 22], "done"); W(0.4)
    for i in (5, 12, 19, 1): s.do("focus", pane=lv[i]); W(0.5)
    s.do("zoom"); W(0.7); s.do("zoom"); W(1.2)
SCENES = dict(tabs=tabs, focus=focus, split=split, zoom=zoom, states=states, popup=popup, sidebar=sidebar, many=many)

def main():
    names = [a for a in sys.argv[1:] if not a.startswith("-")]
    if not names or set(names) - {*SCENES, "all", "play"}: sys.exit(__doc__)
    name = names[0]
    opt = lambda o: o in sys.argv
    ours = str(HERE / "phactory.glsl")
    kw = {}
    if opt("--yours"): kw["shaders"] = [ours] + [x for x in os.environ.get("SHADERS", "").split(":") if x]
    if opt("--light"): kw["extra"] = "background = #f7f5ef\nforeground = #33333a\ncursor-color = #33333a"
    if opt("--stamp"): kw.update(mode="stamp", loop="always")
    if opt("--poke"): kw["mode"] = "poke"
    if opt("--yours"): kw["loop"] = "always"
    s = Stage("show", idle=30 if opt("--live") else 0, **kw)
    try:
        ids = s.scene(); W(1.2)
        if name == "play":
            print("close the window (or C-a d) to end"); s.proc.wait(); return
        todo = list(SCENES) if name == "all" else names
        tag = "".join(o.replace("--", "-") for o in ("--yours", "--light", "--stamp", "--poke", "--live") if opt(o))
        for n in todo:
            if opt("--record"): rec, d = s.record(90, n); W(0.8)
            s.do("input", data="\x1b[I"); W(0.1)
            SCENES[n](s, *ids); W(0.3)
            if opt("--record"): s.record_end(rec, d, HERE / "media" / f"{n}{tag}.mp4"); print(n + tag)
    finally: s.close()
main()
