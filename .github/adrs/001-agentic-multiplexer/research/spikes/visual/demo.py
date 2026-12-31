#!/usr/bin/env python3
"""A believable phactory screen drawn in cells, driven by a script (no keyboard input).

usage: demo.py <mode> [scene...]
  mode   cells   - the client animates layout changes in whole cells at 60 Hz (approach a)
         shader  - the client jumps in one frame and tells the shader old/new rects via the palette (approach b)
         none    - jumps, no animation, no signals (what iTerm2 or plain Ghostty would show)
  scene  any of: static focus split zoom close popup states all (default all)

Chrome colours are reserved keys. A shader can find them; without a shader they are just the colours.
Pane text that happens to use a key colour is nudged by the sanitiser so it never matches.
"""
import math, os, sys, time

MODE = sys.argv[1] if len(sys.argv) > 1 else "cells"
SCENES = sys.argv[2:] or ["all"]
SANITISE = os.environ.get("PH_SANITISE", "1") == "1"
DIM_CELLS = os.environ.get("PH_DIM", "0") == "1"      # effect 7 done in cells
LOG = os.environ.get("PH_LOG")                        # frame timing log
POKE = os.environ.get("PH_POKE", "0") == "1"          # with custom-shader-animation = false: ask for frames only while animating

# Reserved key colours. Mid-range values (no channel under 30) because we measured that very low
# channel values come back one step off in the shader's texture.
K_ACTIVE = (43, 183, 253)    # active pane border, active tab line
K_BLOCKED = (251, 183, 41)   # blocked tab mark (shader pulses it)
K_DONE = (41, 201, 121)      # done tab mark (shader settles it)
K_POPUP = (197, 141, 251)    # popup frame
KEYS = [K_ACTIVE, K_BLOCKED, K_DONE, K_POPUP]
GREY = (88, 88, 92)
FG = (187, 187, 187)
BG = None

COLS, ROWS = os.get_terminal_size(sys.stdin.fileno())
w = sys.stdout.buffer.write


def sanitise(c):
    """Nudge a pane's colour off any key by 3 steps so keying never false-matches program output."""
    if not SANITISE or c is None:
        return c
    for k in KEYS:
        if max(abs(a - b) for a, b in zip(c, k)) <= 2:
            return tuple(min(255, v + 3) if v < 128 else v - 3 for v in c)
    return c


# --- the palette signal channel (approach b) -------------------------------------------------
# Entries 248-254 carry data. The client never uses these indices for drawing (a real client
# re-emits any pane cell that uses them as true colour), so changing them is invisible.
MAGIC = (80, 72, 1)  # 'P' 'H' version 1, lets the shader know the channel is live


def osc4(i, rgb):
    return b"\x1b]4;%d;rgb:%02x/%02x/%02x\x1b\\" % (i, *rgb)


def signal(anchor, old, new, kind, dur_cs, popup=None, flags=0, popup_open=None):
    """anchor = cursor (col,row) we park at; old/new = (x,y,w,h) cells; kind 1=move,2=zoom; dur in 1/100 s."""
    ox, oy, ow, oh = old
    nx, ny, nw, nh = new
    px, py, pw, ph = popup or (0, 0, 0, 0)
    out = osc4(248, MAGIC)
    out += osc4(249, (anchor[0], anchor[1], flags))
    out += osc4(250, (ox, oy, ow))
    out += osc4(251, (oh, nx, ny))
    out += osc4(252, (nw, nh, kind * 16 + 0))
    out += osc4(253, (px, py, pw))
    out += osc4(254, (ph, (1 if popup else 0) if popup_open is None else popup_open, dur_cs))
    return out


cursor_flip = [False]


def stamp():
    """Change the cursor colour by one step: Ghostty sets iTimeCursorChange, our animation clock."""
    cursor_flip[0] = not cursor_flip[0]
    return b"\x1b]12;#%s\x1b\\" % (b"bcbcbc" if cursor_flip[0] else b"bbbbbb")


# --- screen model ----------------------------------------------------------------------------
TEXT = [
    [((150, 150, 255), "● "), (FG, "Read daemon/layout.go")],
    [(GREY, "  ⎿  142 lines")],
    [((150, 150, 255), "● "), (FG, "Update daemon/layout.go")],
    [((90, 200, 90), "  + func (l *Layout) Split(p PaneID, dir Dir) error {")],
    [((220, 90, 90), "  - func (l *Layout) split(p int) {")],
    [((43, 183, 253), "  text printed in the active-border key colour")],
    [(FG, "  Running go test ./daemon/...")],
    [((90, 200, 90), "  ok   phactory/daemon   0.41s")],
    [((150, 150, 255), "● "), (FG, "The split now keeps the focused pane's size.")],
    [(FG, "")],
    [((200, 160, 255), "❯ "), (FG, "")],
]
TEXT2 = [
    [((255, 150, 90), "$ "), (FG, "ph ls")],
    [(FG, "api-refactor    claude   working   12m")],
    [(FG, "docs-sweep      codex    "), ((251, 183, 41), "blocked"), (FG, "   3m")],
    [(FG, "fix-flaky-ci    claude   done      41m")],
    [((255, 150, 90), "$ "), (FG, "")],
]
TEXT3 = [
    [((200, 160, 255), "codex "), (FG, "wants to run:")],
    [(FG, "  rm -rf build/ && make release")],
    [((251, 183, 41), "  approve? [y/n]")],
]
PANES = {"A": ("1 claude · api-refactor", TEXT), "B": ("2 shell", TEXT2), "C": ("3 codex · docs-sweep", TEXT3)}
TABS = [("api", "working"), ("docs", "blocked"), ("ci", "done"), ("notes", "idle")]


class Screen:
    def __init__(self):
        self.ch = [[" "] * COLS for _ in range(ROWS)]
        self.fg = [[FG] * COLS for _ in range(ROWS)]
        self.bg = [[BG] * COLS for _ in range(ROWS)]

    def put(self, x, y, s, fg=FG, bg=BG):
        for i, c in enumerate(s):
            if 0 <= x + i < COLS and 0 <= y < ROWS:
                self.ch[y][x + i], self.fg[y][x + i], self.bg[y][x + i] = c, fg, bg

    def emit(self):
        out = [b"\x1b[?2026h\x1b[H"]
        cur = (None, None)
        for y in range(ROWS):
            out.append(b"\x1b[%d;1H" % (y + 1))
            for x in range(COLS):
                f, b = self.fg[y][x], self.bg[y][x]
                if (f, b) != cur:
                    s = b"\x1b[0;38;2;%d;%d;%dm" % f
                    if isinstance(b, int):          # a palette index the client animates with OSC 4
                        s += b"\x1b[48;5;%dm" % b
                    elif b:
                        s += b"\x1b[48;2;%d;%d;%dm" % b
                    out.append(s)
                    cur = (f, b)
                out.append(self.ch[y][x].encode())
        return b"".join(out)


def box(s, r, color, title=""):
    x, y, bw, bh = r
    if bw < 2 or bh < 2:
        return
    s.put(x, y, "╭" + "─" * (bw - 2) + "╮", color)
    s.put(x, y + bh - 1, "╰" + "─" * (bw - 2) + "╯", color)
    for yy in range(y + 1, y + bh - 1):
        s.put(x, yy, "│", color)
        s.put(x + bw - 1, yy, "│", color)
    if title and bw > len(title) + 6:
        s.put(x + 2, y, " " + title + " ", (230, 230, 230) if color == K_ACTIVE else GREY)


def dim(c, k=0.55):
    return tuple(int(v * k) for v in c)


def draw(layout, active, tabs, t, popup=None, popup_scale=1.0):
    s = Screen()
    # tab bar: labels on row 0, a thin line on row 1 with the active tab's span in the key colour
    x = 1
    spin = "◐◓◑◒"[int(t * 4) % 4]
    for i, (name, tstate) in enumerate(tabs):
        mark = {"working": (spin, (150, 150, 255)), "blocked": ("!", K_BLOCKED), "done": ("✓", K_DONE), "idle": (" ", FG)}[tstate]
        label = f" {i + 1} {name} "
        s.put(x, 0, label, (240, 240, 240) if i == 0 else (150, 150, 150))
        s.put(x + len(label), 0, mark[0] + " ", mark[1])
        s.put(x, 1, ("━" if i == 0 else "─") * (len(label) + 2), K_ACTIVE if i == 0 else (50, 50, 54))
        x += len(label) + 3
    s.put(x, 1, "─" * (COLS - x), (50, 50, 54))
    # panes, each with a full four-sided border, including the window edges
    for pid, r in layout.items():
        title, text = PANES[pid]
        on = pid == active
        box(s, r, K_ACTIVE if on else GREY, title)
        px, py, pw, ph = r
        for i, line in enumerate(text[: max(0, ph - 2)]):
            cx = px + 2
            for color, chunk in line:
                c = sanitise(color)
                if DIM_CELLS and not on:
                    c = dim(c, 0.7)
                chunk = chunk[: max(0, px + pw - 2 - cx)]
                s.put(cx, py + 1 + i, chunk, c)
                cx += len(chunk)
    # status line
    st = f" phactory · 3 agents · 1 blocked · usage 5h 41% · wk 18% · {MODE} "
    s.put(0, ROWS - 1, st.ljust(COLS), (200, 200, 200), (28, 28, 34))
    if popup:
        x, y, pw, ph = popup
        if popup_scale < 1.0:  # cell-stepped grow from the centre
            cw, chh = max(4, int(pw * popup_scale)), max(3, int(ph * popup_scale))
            x, y, pw, ph = x + (pw - cw) // 2, y + (ph - chh) // 2, cw, chh
        for yy in range(ROWS - 1):  # dim the backdrop in cells: works in every terminal
            for xx in range(COLS):
                s.fg[yy][xx] = dim(s.fg[yy][xx], 0.45)
        for yy in range(y, y + ph):
            s.put(x, yy, " " * pw, FG, (14, 14, 20))
        box(s, (x, y, pw, ph), K_POPUP, "find")
        items = state.get("items") or [[((230, 230, 230), "> api")], [(FG, "  api-refactor   claude  working")], [(FG, "  docs-sweep     codex   blocked")], [(FG, "  fix-flaky-ci   claude  done")]]
        for i, line in enumerate(items[: ph - 2]):
            cx = x + 2
            row_bg = state.get("row_bg", {}).get(i, (14, 14, 20))
            s.put(x + 1, y + 1 + i, " " * (pw - 2), FG, row_bg)
            for color, chunk in line:
                if callable(chunk):
                    chunk = chunk(t)
                chunk = chunk[: max(0, x + pw - 2 - cx)]
                s.put(cx, y + 1 + i, chunk, color, row_bg)
                cx += len(chunk)
    return s


def cursor_cell(layout, active):
    x, y, pw, ph = layout[active]
    n = min(len(PANES[active][1]), ph - 2)
    return (x + 4, y + n)  # after the prompt on the last line


def ease(u):  # ease-out cubic with a small overshoot, the "sticky" feel of the cursor smear
    u = max(0.0, min(1.0, u))
    c1 = 1.2
    return 1 + (c1 + 1) * (u - 1) ** 3 + c1 * (u - 1) ** 2


def lerp_rect(a, b, u):
    return tuple(int(round(p + (q - p) * u)) for p, q in zip(a, b))


TOP, BOT = 2, ROWS - 1
H = BOT - TOP
HALF = COLS // 2
L_TWO = {"A": (0, TOP, HALF, H), "B": (HALF, TOP, COLS - HALF, H)}
L_THREE = {"A": (0, TOP, HALF, H), "B": (HALF, TOP, COLS - HALF, H // 2), "C": (HALF, TOP + H // 2, COLS - HALF, H - H // 2)}
L_ZOOM = {"A": (0, TOP, COLS, H)}
POPUP = (COLS // 2 - 26, ROWS // 2 - 5, 52, 9)

state = {"layout": L_TWO, "active": "A", "tabs": list(TABS), "popup": None}
frames = []


def show(scale=1.0, layout=None, popup=None, extra=b""):
    t = time.monotonic()
    lay = layout or state["layout"]
    s = draw(lay, state["active"], state["tabs"], t, popup if popup is not None else state["popup"], scale)
    cx, cy = cursor_cell(state["layout"], state["active"]) if state["active"] in state["layout"] else (0, 0)
    data = s.emit() + extra + b"\x1b[%d;%dH\x1b[?2026l" % (cy + 1, cx + 1)
    w(data)
    sys.stdout.flush()
    frames.append((t, time.monotonic() - t, len(data)))


def transition(new_layout, new_active=None, dur=0.16):
    old, oa = state["layout"], state["active"]
    na = new_active or oa
    if MODE == "cells":
        t0 = time.monotonic()
        while True:
            u = (time.monotonic() - t0) / dur
            if u >= 1:
                break
            k = ease(u)
            lay = {}
            for pid in set(old) | set(new_layout):
                a = old.get(pid) or shrink(new_layout[pid])
                b = new_layout.get(pid) or shrink(old[pid])
                r = lerp_rect(a, b, k)
                if r[2] >= 2 and r[3] >= 2:
                    lay[pid] = r
            state["active"] = na
            show(layout=lay)
            time.sleep(1 / 60)
        state["layout"] = new_layout
        show()
        return
    state["layout"], state["active"] = new_layout, na
    if MODE == "shader":
        a = old.get(oa) or new_layout[na]
        anchor = cursor_cell(new_layout, na)
        kind = 2 if len(new_layout) == 1 or len(old) == 1 else 1
        show(extra=signal(anchor, a, new_layout[na], kind, int(dur * 100)) + stamp())
        rest(dur + 0.05)
        show(extra=signal(anchor, new_layout[na], new_layout[na], 0, 0))  # rest: old = new
    else:
        show()


def rest(sec):
    """Wait out a shader animation. With POKE, rewrite one status cell at 60 Hz so Ghostty renders
    frames (and the shader animates) only now; the rest of the time the screen is idle."""
    end = time.monotonic() + sec
    while time.monotonic() < end:
        if POKE:
            w(b"\x1b7\x1b[%d;%dH \x1b8" % (ROWS, COLS)); sys.stdout.flush()
        time.sleep(1 / 60)


def shrink(r):  # where a new pane grows from: a zero-width strip at its left edge
    x, y, pw, ph = r
    return (x + pw, y, 0, ph)


def hold(sec):
    end = time.monotonic() + sec
    while time.monotonic() < end:
        show()  # 4 Hz: only the working spinner changes
        time.sleep(0.25)


def popup_open(dur=0.12):
    if MODE == "cells":
        t0 = time.monotonic()
        while (u := (time.monotonic() - t0) / dur) < 1:
            show(scale=0.6 + 0.4 * ease(u), popup=POPUP)
            time.sleep(1 / 60)
    state["popup"] = POPUP
    if MODE == "shader":
        anchor = cursor_cell(state["layout"], state["active"])
        r = state["layout"][state["active"]]
        show(extra=signal(anchor, r, r, 0, int(dur * 100), popup=POPUP) + stamp())
        rest(dur + 0.05)
    else:
        show()


def popup_close():
    state["popup"] = None
    if MODE == "shader":
        anchor = cursor_cell(state["layout"], state["active"])
        r = state["layout"][state["active"]]
        show(extra=signal(anchor, r, r, 0, 10, popup=POPUP, popup_open=0) + stamp())
        rest(0.15)
    else:
        show()


SPIN = lambda t: "◐◓◑◒"[int(t * 4) % 4]
DIMG = (110, 110, 116)


def session_items(promoted):
    """The session finder: every row carries state in its mark, colour and position."""
    temp = [(K_DONE, "  ✦ "), (FG, "api-refactor/") , ((230, 230, 230), "spike-glow"), (DIMG, "    promoted just now")] if promoted else \
           [((150, 150, 160), "  ~ "), (DIMG, "scratch: try glow shader"), (DIMG, "        temp · 4m")]
    return [
        [((230, 230, 230), "> "), (FG, "sess")],
        [(K_BLOCKED, "  ! "), ((240, 240, 240), "docs-sweep"), (DIMG, "  codex  "), (K_BLOCKED, "needs you: approve rm -rf build/")],
        [((150, 150, 255), "  "), ((150, 150, 255), SPIN), (FG, " api-refactor"), (DIMG, "  claude  working 12m  ·  2 workers")],
        [(DIMG, "    ├ "), (FG, "worker: tests"), (DIMG, "        running  "), ((150, 150, 255), SPIN)],
        [(DIMG, "    └ "), (FG, "worker: docs"), (DIMG, "         done  "), (K_DONE, "✓")],
        temp,
        [(DIMG, "    fix-flaky-ci  claude  ended 2h ago  ·  resume ⏎")],
    ]


def sessions_scene():
    global POPUP
    old = POPUP
    POPUP = (COLS // 2 - 34, ROWS // 2 - 6, 68, 10)
    state["items"] = session_items(False)
    popup_open(); hold(1.2)
    # promote the temporary session: the row's background is palette 247, faded from bright to the
    # popup colour with a few OSC 4 writes. This one-time highlight works in any terminal, shader or not.
    state["items"] = session_items(True)
    state["row_bg"] = {5: 247}
    for k in range(13):
        u = k / 12
        c = tuple(int(a + (b - a) * u) for a, b in zip((60, 140, 100), (14, 14, 20)))
        show(extra=osc4(247, c))
        time.sleep(1 / 30)
    hold(1.2)
    popup_close(); hold(0.4)
    state["items"] = None; state["row_bg"] = {}
    POPUP = old


def main():
    w(b"\x1b[?1049h\x1b[2J")
    if MODE == "shader":
        r = state["layout"]["A"]
        w(signal(cursor_cell(L_TWO, "A"), r, r, 0, 0))
    want = lambda n: "all" in SCENES or n in SCENES
    rounds = int(os.environ.get("PH_ROUNDS", "1"))
    for _ in range(rounds):
        state.update(layout=L_TWO, active="A", tabs=list(TABS), popup=None)
        show()
        if want("static"):
            hold(float(os.environ.get("PH_STATIC", "2")))
        if want("focus"):
            transition(L_TWO, "B"); hold(0.8)
            transition(L_TWO, "A"); hold(0.8)
        if want("split"):
            transition(L_THREE, "C"); hold(1.0)
        if want("zoom"):
            if "C" in state["layout"]:
                transition(L_THREE, "A"); hold(0.5)
            transition(L_ZOOM, "A", dur=0.2); hold(0.8)
            transition(L_THREE if "C" in PANES and want("split") else L_TWO, "A", dur=0.2); hold(0.8)
        if want("close"):
            transition(L_TWO, "A"); hold(1.0)
        if want("popup"):
            popup_open(); hold(1.2); popup_close(); hold(0.6)
        if want("sessions"):
            sessions_scene()
        if want("states"):
            state["tabs"][0] = ("api", "blocked"); hold(1.5)
            state["tabs"][0] = ("api", "done"); hold(1.5)
    if LOG:
        with open(LOG, "w") as f:
            for t, d, n in frames:
                f.write(f"{t:.4f} {d * 1000:.2f} {n}\n")
    time.sleep(float(os.environ.get("PH_TAIL", "0.5")))
    w(b"\x1b[?1049l")
    sys.stdout.flush()


if __name__ == "__main__":
    main()
