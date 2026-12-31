#!/usr/bin/env python3
"""Showpieces: ./run.py <name>...   opens our own Ghostty window behind what you do, plays them, closes it.

  tabs-line tabs-pill tabs-slant tabs-wave tabs-liquid tabs-aurora tabs-glass tabs-lamp tabs-neon
  tabs-pixels tabs-island                                                the tab bar, 11 styles
  border-line border-corners border-top border-tab border-hidden         the pane's line and title
  marks-orbit marks-breathe marks-spinner marks-badge marks-tab          state marks and how work moves
  status-plain status-segments status-hidden                             the last row
  popup-lift popup-sheet popup-spot                                      the finder
  glow-off glow-low glow-medium glow-high                                how much light
  title-three title-rainbow                                              colours of the name in front
  drift-3 drift-5 drift-8 drift-always drift-off                         when the colours turn
  split zoom                                                             as in round 1, on the new shader
  cells-plain cells-best                                                 no shader: what iTerm2 would show
  all             everything

  play ["knobs"]  just the window, with your keys (click it; C-a is the prefix), for example
                  ./run.py play "tabs=7 border=1 work=3 status=2 popup=1 glow=2 title=0 turn=1"
                  Close it with C-a d.

Options: --record   write media/<name>.mp4 and media/still-<name>.jpg from our window only, and captions.json
         --sheets   only put the stills together into media/still-all-*.jpg (needs Pillow)
Needs ./build.sh once.
"""
import json, os, pathlib, subprocess, sys, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent / "tools"))
from stage import HERE, TMP, Stage
M = HERE / "media"
BASE = "look=0 tabs=1 bar=1 border=1 work=3 status=1 popup=1 glow=2 title=0 turn=1"

def W(t): time.sleep(t)
def tabs(s):
    """1.2 s at rest, 4 switches, a tab opens and closes, a tab gets blocked, one is done."""
    docs, deploy, web, infra, notes = s.t
    W(1.2)
    for t in (4, 5, 2, 1): s.do("tab", a=t); W(0.8)
    x = s.agent(kind="builder", folder="hotfix"); W(1.1); s.do("kill", pane=x); W(0.3); s.do("tab", a=1); W(0.9)
    s.state(web, "blocked", "may I?"); W(1.6); s.state(infra, "working"); W(0.3); s.state(infra, "done"); W(1.8)
def border(s):
    """Focus goes round the 6 panes; one pane goes through blocked, error and done."""
    a, b, c, d, e, f = s.p
    W(0.8)
    for p in (b, c, f, e, d, a): s.do("focus", pane=p); W(0.7)
    s.state(b, "blocked", "run it?"); W(1.8); s.state(b, "error"); W(1.5); s.state(b, "working"); W(0.4); s.state(b, "done"); W(2)
def marks(s): W(20)
def status(s):
    """Something changes, then C-a is held."""
    W(1.5); s.state(s.p[1], "blocked", "run it?"); W(1.8); s.do("input", data="\x01"); W(1.8); s.do("input", data="\x1b"); W(0.8); s.state(s.p[1], "working"); W(1.2)
def popup(s):
    W(0.6)
    for _ in range(3): s.do("popup"); W(1.4); s.do("popup"); W(0.8)
def glow(s):
    a, b, c, d, e, f = s.p
    W(0.8)
    for p in (b, e, a): s.do("focus", pane=p); W(0.8)
    for t in (4, 1): s.do("tab", a=t); W(0.8)
def title(s):
    a, b, *_ = s.p
    W(2.5); s.do("focus", pane=b); W(2); s.do("focus", pane=a); W(3)
def drift(s):
    """Typing, hands off until everything stands still, then a key wakes it."""
    x = s.agent(kind="draft", folder="draft"); say = "the colours turn while you type"
    for ch in say: s.do("input", data=ch); W(0.09)
    W(12)
    for ch in " and again": s.do("input", data=ch); W(0.09)
    W(2); s.do("kill", pane=x)
def split(s):
    a, b, c, d, e, f = s.p
    W(0.6); x = s.agent("split", "shell", "api", pane=a, data="v"); W(1); y = s.agent("split", "reviewer", "api", pane=b); W(1)
    s.do("kill", pane=x); W(1); s.do("kill", pane=y); W(1.1)
def zoom(s):
    W(0.5); s.do("focus", pane=s.p[4]); W(0.7)
    for _ in range(2): s.do("zoom"); W(0.9); s.do("zoom"); W(0.9)
    s.do("resize-pane", pane=s.p[0], data="R", a=16); W(0.8); s.do("resize-pane", pane=s.p[0], data="L", a=16); W(1)
def cells(s):
    a, b, *_ = s.p
    W(1); s.do("focus", pane=b); W(1); s.do("focus", pane=a); W(0.8); s.do("tab", a=4); W(1); s.do("tab", a=1); W(1.5); s.do("popup"); W(1.2); s.do("popup"); W(1.5)

# name: scene, knobs, title, what to look at
S = {}
def add(kind, f, knob, *rows, still=None):
    for i, (n, t, look) in enumerate(rows): S[f"{kind}-{n}"] = dict(f=f, knobs=knob(i), title=t, look=look, group=kind)
add("tabs", tabs, lambda i: f"tabs={i + 1} bar={2 if i == 10 else 1}",
    ("line", "Tabs: line", "A thin turning line under the tab in front. It stretches to the next tab. From the first mockup."),
    ("pill", "Tabs: pill", "The turning line goes all round the tab as a capsule. From the first mockup."),
    ("slant", "Tabs: slant", "Leaning blocks. From the first mockup."),
    ("wave", "Tabs: wave", "One line runs under every tab and rises over the one in front. Switching sends the hill along."),
    ("liquid", "Tabs: liquid", "A filled drop with dark letters. It thins while it flows and wobbles when it lands."),
    ("aurora", "Tabs: aurora", "No shape at all: light stands up from the line behind the name and sways."),
    ("glass", "Tabs: glass", "Tiles with a lit upper edge. A glint crosses the tile you arrive on."),
    ("lamp", "Tabs: lamp", "A small bar above the tab throws light down on its name."),
    ("neon", "Tabs: neon", "The letters themselves are the light. They catch like a tube when you arrive."),
    ("pixels", "Tabs: pixels", "Round pixels that twinkle, bright at the foot. They scatter and gather when you switch."),
    ("island", "Tabs: island", "All tabs in one dark capsule, the one in front a lit key. Needs 2 rows, so it costs you one row of screen."))
add("border", border, lambda i: f"border={i + 1}",
    ("line", "Pane line: full line", "A thin line with a soft glow. It ends before the title and starts again after it."),
    ("corners", "Pane line: corners", "Only the 4 corners are drawn."),
    ("top", "Pane line: top edge", "Only the edge with the title is drawn. States have less room to show."),
    ("tab", "Pane line: title tab", "The line climbs over the title, so the title sits in a tab of its own."),
    ("hidden", "Pane line: hidden until needed", "No line on a pane unless it has the focus or has news."))
add("marks", marks, lambda i: f"work={i + 1}",
    ("orbit", "Marks: a light round the pane", "3 panes work: a light runs round each. Watch 20 s and ask whether it pulls at you."),
    ("breathe", "Marks: dots that breathe", "One dot for every state. The dot and the line of a working pane swell every few seconds."),
    ("spinner", "Marks: small turning ring", "A ring turns next to the word working, on panes and tabs. The lines stand still."),
    ("badge", "Marks: badges", "The state sits in a soft badge in the title. A sheen crosses the badge while it works."),
    ("tab", "Marks: tab only", "Nothing moves in the panes. Only the name of a working tab in the bar shimmers (tab 4)."))
add("status", status, lambda i: f"status={i + 1}",
    ("plain", "Status line: plain", "As today, with your usage numbers on the right (invented here). Halfway C-a is pressed."),
    ("segments", "Status line: segments", "Keys as key caps, states and usage as capsules. The usage capsule fills up."),
    ("hidden", "Status line: almost hidden", "Only usage, dim, and who needs you. The keys come when you press C-a."))
add("popup", popup, lambda i: f"popup={i + 1}",
    ("lift", "Popup: lift", "It rises over a dimmed screen that goes out of focus."),
    ("sheet", "Popup: sheet", "No backdrop. It unrolls from one bright edge."),
    ("spot", "Popup: spot", "The screen goes dark and a point of light opens into the popup. No line, only its light."))
add("glow", glow, lambda i: f"glow={i}",
    ("off", "Glow: off", "Lines and colours only, no light round them."), ("low", "Glow: low", "Half the light, close to the line."),
    ("medium", "Glow: medium", "The level of all other clips."), ("high", "Glow: high", "Nearly twice the light, and it reaches further in."))
add("title", title, lambda i: f"title={i}",
    ("three", "Name in front: your three colours", "The name turns through your blue, pink and purple, like the line. The state before it keeps its own colour."),
    ("rainbow", "Name in front: full rainbow", "The name turns through every hue. It passes amber and green too, which elsewhere mean blocked and done."))
add("drift", drift, lambda i: ("turn=2 wait=3", "turn=2 wait=5", "turn=2 wait=8", "turn=1", "turn=0")[i],
    ("3", "Colours rest after 3 s", "Typing for 3 s, then hands off. The colours roll to a stop 3 s after the last key and go on from there at the next one, about 15 s in."),
    ("5", "Colours rest after 5 s", "The same with 5 s. Proposed."), ("8", "Colours rest after 8 s", "The same with 8 s."),
    ("always", "Colours always turn", "They never stop, and Ghostty never rests."), ("off", "Colours stand still", "The battery mode. Light still flies when something changes."))
S["split"] = dict(f=split, knobs="", title="Panes open and close", look="As in round 1, with the new titles: letters and light travel with the pane.", group="motion")
S["zoom"] = dict(f=zoom, knobs="", title="Zoom and moving a divider", look="A pane fills the tab and goes back over the others.", group="motion")
S["cells-plain"] = dict(f=cells, knobs="look=2", title="No shader: ph as it is today", look="The same scene in cells only.", group="cells")
S["cells-best"] = dict(f=cells, knobs="look=1 tabs=7 status=2", title="No shader: the best cells can do", look="Colours stand still, the working mark turns in 4 steps, blocked and done colour the pane's line.", group="cells")
# Made by iterm.py, only captioned here.
ITERM = {"iterm-today": dict(title="iTerm2: ph as it is today", look="Real iTerm2, the same scene. No shaders there, so this is cells only.", group="cells"),
         "iterm-best": dict(title="iTerm2: the best cells can do", look="Real iTerm2: tiles for tabs, the name and the line in your colours standing still, a working mark that turns in 4 steps, blocked and done on the pane's line.", group="cells")}
CROP = dict(tabs=(0, 14), status=(-9, None))      # rows of the window worth showing, else all

def reset(s, knobs):
    s.fx(BASE + " " + knobs); s.do("tab", a=1); s.do("focus", pane=s.p[0]); s.awake(); s.states(); W(1.0)
def box(kind, h, ch):
    a, b = CROP.get(kind, (0, None)); a = a * ch if a >= 0 else h + a * ch
    return a, (h if b is None else b * ch)
def captions():
    all_ = {**ITERM, **S}
    out = [dict(file=f"{n}.mp4", title=d["title"], look=d["look"], group=d["group"]) for n, d in all_.items()] + [dict(file=f"still-{n}.jpg", title=d["title"], look=d["look"], group=d["group"]) for n, d in all_.items()]
    out += [dict(file=f"still-all-{k}.jpg", title=f"All side by side: {k}", look="The same moment in every style.", group=k) for k in SHEET]
    (M / "captions.json").write_text(json.dumps([c for c in out if (M / c["file"]).exists()], indent=1) + "\n")

SHEET = dict(tabs=(0, 3.2), border=(0, None), marks=(0, None), status=(-3, None), popup=(0, None), glow=(0, 17), title=(0, 3.2))
def sheets():
    """One picture per component with every style under its name."""
    from PIL import Image, ImageDraw, ImageFont
    for n, d in {**ITERM, **S}.items():
        if (f := TMP / "full" / f"{n}.png").exists():
            im = Image.open(f).convert("RGB"); a, b = box(d["group"], im.height, 33); im.crop((0, a, im.width, b)).save(M / f"still-{n}.jpg", quality=72, optimize=True)
    font = ImageFont.truetype("/System/Library/Fonts/Helvetica.ttc", 26)
    for k, (a, b) in SHEET.items():
        if not all((TMP / "full" / f"{n}.png").exists() for n in S if S[n]["group"] == k): continue
        ims = []
        for n in [n for n in S if S[n]["group"] == k]:
            im = Image.open(TMP / "full" / f"{n}.png").convert("RGB"); ch = 33; h = im.height
            ims.append((n.split("-", 1)[1], im.crop((0, int(h + a * ch if a < 0 else a * ch), im.width, int(h if b is None else min(b * ch, h))))))
        big = ims[0][1].height > 400; cols = 2 if big else 1
        if big: ims = [(n, i.resize((i.width * 5 // 8, i.height * 5 // 8), Image.LANCZOS)) for n, i in ims]
        w, h = ims[0][1].width + (16 if big else 150), ims[0][1].height + (46 if big else 14)
        rows = -(-len(ims) // cols); o = Image.new("RGB", (w * cols, h * rows), (34, 36, 42)); d = ImageDraw.Draw(o)
        for i, (n, im) in enumerate(ims):
            x, y = i % cols * w, i // cols * h
            d.text((x + 14, y + (8 if big else h // 2 - 16)), n, font=font, fill=(235, 235, 235)); o.paste(im, (x + 8, y + 42) if big else (x + 140, y + 7))
        o.save(M / f"still-all-{k}.jpg", quality=72, optimize=True)

def main():
    args = [a for a in sys.argv[1:] if not a.startswith("-")]; rec = "--record" in sys.argv
    if "--sheets" in sys.argv: sheets(); captions(); return
    names = list(S) if args == ["all"] else args
    if not names or (names[0] != "play" and set(names) - set(S)): sys.exit(__doc__)
    s = Stage("show")
    try:
        W(0.5); s.scene(); W(0.5)
        if names[0] == "play":
            reset(s, names[1] if len(names) > 1 else "tabs=7 status=2")
            print("the window is behind this one: click it. C-a d in it ends this.")
            while subprocess.run(["kill", "-0", str(s.gh)], capture_output=True).returncode == 0: W(0.5)
            return
        (TMP / "full").mkdir(exist_ok=True)
        if rec: from PIL import Image
        for n in names:
            d = S[n]; reset(s, d["knobs"])
            if rec:
                if d["group"] == "popup": s.do("popup"); W(0.6)
                s.shot(TMP / "full" / f"{n}.png")
                if d["group"] == "popup": s.do("popup"); W(0.6)
                r, cap = s.record(60, n); W(0.6)
            d["f"](s); W(0.2)
            if rec:
                h = Image.open(TMP / "full" / f"{n}.png").height; a, b = box(d["group"], h, 33); crop = f"crop=iw:{b - a}:0:{a}," if d["group"] in CROP else ""
                s.record_end(r, cap, M / f"{n}.mp4", crop=crop)
            print(n, flush=True)
    finally: s.close()
    if rec: sheets(); captions()
if __name__ == "__main__": main()
