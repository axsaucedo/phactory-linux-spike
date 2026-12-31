#!/usr/bin/env python3
"""Draws docs/film.svg, the film at the top of the README: make film

A real ph runs here, with a daemon, a socket, a home and a folder of its own below tmp/film. phfake plays the agents under the name
of claude, so no model runs. The script types the keys of STORY into a shell on a pseudo-terminal, ph's own emulator (ph screen-text)
says what that window shows, and each screen is one picture of the film. Nothing in the pictures is written by this script but the line
under them. The projects are made up: they are AGENTS and the words in story()."""
import fcntl, html, json, os, pty, re, select, shutil, signal, struct, subprocess, sys, termios, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PH, FAKE = ROOT + "/target/release/ph", ROOT + "/target/tools/release/phfake"
HOME = ROOT + "/tmp/film"
SOCK, DIR, BIN = HOME + "/s", HOME + "/.ph", HOME + "/bin"
COLS, ROWS, W, H, SIZE = 100, 22, 8, 17, 13.2
PAGE, SCREEN, INK, DIM, PINK = "#1e1430", "#0c0c10", "#e6e6e6", "#b0b0ba", "#ff5e87"
AGENTS = [("shop", "make the basket faster"), ("game", "add a second level"), ("garden", "plan the spring beds")]
# Nothing of whoever runs this is handed on: no variable, no home, no settings, no socket.
ENV = {"HOME": HOME, "PATH": BIN + ":/usr/bin:/bin", "TERM": "xterm-256color", "COLORTERM": "truecolor", "LANG": "en_US.UTF-8", "SHELL": "/bin/sh", "PS1": "$ ", "HISTFILE": "/dev/null",
       "PH_SOCK": SOCK, "PH_DIR": DIR, "PH_BIN": BIN + "/ph", "PH_STORES": HOME, "PH_DEFAULT_CMD": "/bin/sh", "PH_NO_PHANTOM": "1", "PH_NOTIFY_DRY": HOME + "/banners",
       "PH_CAFFEINATE": "/usr/bin/true", "PH_POWER_FILE": HOME + "/power", "PH_LOAD_FILE": HOME + "/load", "PH_LOGIN_FILE": HOME + "/login", "HEAVY_DIR": HOME + "/heavy",
       "PH_RUN_DIR": HOME, "CLAUDE_CONFIG_DIR": HOME + "/claude", "CODEX_HOME": HOME + "/codex", "COPILOT_HOME": HOME + "/copilot", "XDG_STATE_HOME": HOME + "/state"}
KEYS = {"C-a": b"\x01", "Enter": b"\r"}


class Window:
    """A shell in a pseudo-terminal, and what a terminal shows of it."""

    def __init__(self):
        self.pid, self.fd = pty.fork()
        if not self.pid:
            os.chdir(HOME)
            os.execve("/bin/sh", ["sh"], ENV)
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, 0, 0))
        self.emulator = subprocess.Popen([PH, "screen-text", str(COLS), str(ROWS), "follow"], env=ENV, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.rows, self.cells, self.styles, self.tail = [""] * ROWS, [[]] * ROWS, [[]] * ROWS, b""

    def read(self, seconds):
        """Never ends between the two marks that ph puts round each update: the screen is half drawn there."""
        end = time.time() + seconds
        while (left := end - time.time()) > 0 or self.tail.rfind(b"\x1b[?2026h") > self.tail.rfind(b"\x1b[?2026l"):
            if left < -5: sys.exit("an update of the screen did not end")
            if not select.select([self.fd], [], [], max(left, 0.05))[0]: continue
            b = os.read(self.fd, 65536)
            self.tail = (self.tail + b)[-200000:]
            for ask, answer in ((b"\x1b[?u", b"\x1b[?0u"), (b"\x1b]10;?", b"\x1b]10;rgb:e6e6/e6e6/e6e6\x1b\\"), (b"\x1b]11;?", b"\x1b]11;rgb:0c0c/0c0c/1010\x1b\\"), (b"\x1b[c", b"\x1b[?62;22c")):
                if ask in b: os.write(self.fd, answer)
            self.emulator.stdin.write(struct.pack(">I", len(b)) + b); self.emulator.stdin.flush()
            said = json.loads(self.emulator.stdout.readline())
            for name in ("rows", "cells", "styles"):
                setattr(self, name, [new if new is not None else old for old, new in zip(getattr(self, name), said[name])])
            self.cursor = said["cursor"] if said["cursor_visible"] else None

    def until(self, *words):
        """Reads until the screen has all the words, and then what comes right after."""
        end = time.time() + 15
        while not all(re.search(w, "\n".join(self.rows)) for w in words):
            if time.time() > end: sys.exit("not on the screen: %s\n%s" % (words, "\n".join(self.rows)))
            self.read(0.05)
        self.read(0.3)


def ph(*args):
    p = subprocess.run([PH, *args], env=ENV, cwd=HOME, capture_output=True, text=True, timeout=30)
    if p.returncode: sys.exit("ph %s: %s" % (" ".join(args), p.stderr))
    return p.stdout


def story(w, shot):
    def press(label, keys, *words, seconds=2.0):
        """Types the keys one by one, a picture for each, and then the screen that has the words."""
        shown = ""
        for n, k in enumerate(keys):
            os.write(w.fd, KEYS.get(k, k.encode()))
            shown += (" " if n and (k in KEYS or keys[n - 1] in KEYS) else "") + k
            if n < len(keys) - 1: w.read(0.06); shot(shown, label, 0.35 if k in KEYS else 0.05)
        w.until(*words); shot(shown, label, seconds)

    def happens(label, pane, cue, *words, seconds=2.0):
        ph("send", pane, cue, "--enter"); w.until(*words); shot("", label, seconds)

    w.until(r"\$"); shot("", "a shell", 0.6)
    press("three agents at work, each in a pane", [*"ph", "Enter"], "add a second level", "plan the spring")
    press("the list of who waits for you", ["C-a", "m"], "Nothing waits")
    happens("game needs a permission, and the list says so", "game", "ask", "blocked", r"NEEDS YOU +1")
    press("go to the one that waits", ["C-a", "n"], "Allow edit")
    press("answer it, and it works on", ["y", "Enter"], "approved")
    press("a new tab with a shell", ["C-a", "c"], r"\$")
    press("start one more agent beside it", [*'ph new --right -n docs claude "write the guide"', "Enter"], "write the guide", r"docs")
    happens("shop is done, and the list says so", "shop", "finish", r"NEEDS YOU +1")
    press("go and look at it", ["C-a", "n"], "all done")
    press("leave ph: the agents work on", ["C-a", "d"], r"detached\]\n\$")
    press("come back, and all is still there", [*"ph", "Enter"], "all done", seconds=3.5)


def colour(words):
    """The colour that the numbers after 38 or 48 say, taken off the list."""
    if words.pop(0) == 2: return "#%02x%02x%02x" % tuple(words.pop(0) for _ in range(3))
    n = words.pop(0)
    if n < 16: return ["#1d1f21", "#cc6666", "#b5bd68", "#f0c674", "#81a2be", "#b294bb", "#8abeb7", "#c5c8c6", "#666666", "#d54e53", "#b9ca4a", "#e7c547", "#7aa6da", "#c397d8", "#70c0b1", "#eaeaea"][n]
    if n > 231: return "#%02x%02x%02x" % ((8 + (n - 232) * 10,) * 3)
    return "#%02x%02x%02x" % tuple(0 if v == 0 else 55 + v * 40 for v in ((n - 16) // 36, (n - 16) // 6 % 6, (n - 16) % 6))


def style(sgr):
    words, fg, bg, on = [int(n) for n in sgr[2:-1].split(";")], INK, None, set()
    while words:
        n = words.pop(0)
        if n == 38: fg = colour(words)
        elif n == 48: bg = colour(words)
        elif 30 <= n < 38: fg = colour([5, n - 30])
        elif 90 <= n < 98: fg = colour([5, n - 82])
        elif 40 <= n < 48: bg = colour([5, n - 40])
        elif 100 <= n < 108: bg = colour([5, n - 92])
        else: on.add(n)
    if 7 in on: fg, bg = bg or SCREEN, fg
    return fg, bg, 1 in on, 2 in on, 4 in on


# The lines of a box go from edge to edge of their cell, which the characters of a font do not.
LINES = {"─": "M0 8.5h8", "│": "M4 0v17", "╭": "M4 17v-4.5q0-4 4-4", "╮": "M4 17v-4.5q0-4-4-4", "╰": "M4 0v4.5q0 4 4 4", "╯": "M4 0v4.5q0 4-4 4", "┌": "M4 17v-8.5h4", "┐": "M4 17v-8.5h-4",
         "└": "M4 0v8.5h4", "┘": "M4 0v8.5h-4", "├": "M4 0v17M4 8.5h4", "┤": "M4 0v17M4 8.5h-4", "┬": "M0 8.5h8M4 8.5v8.5", "┴": "M0 8.5h8M4 0v8.5", "┼": "M0 8.5h8M4 0v17"}


def drawn(cells, styles, cursor):
    """A row of the screen: grounds, then lines and text, one element for each run of one look."""
    grounds, ink, x = [], [], 0
    looks = [style(s) for s in styles]
    if cursor is not None and cursor < len(looks): looks[cursor] = (SCREEN, INK, False, False, False)
    while x < len(cells):
        look, start = looks[x], x
        kind = lambda c: "blank" if c in ("", " ") else c if c in LINES else "text" if c.isascii() else None
        k = kind(cells[x]); x += 1
        while x < len(cells) and looks[x] == look and k is not None and (kind(cells[x]) == k or k == "text" and kind(cells[x]) == "blank"): x += 1
        fg, bg, bold, dim, under = look; n = x - start
        if bg:
            if grounds and grounds[-1][2] == bg and grounds[-1][0] + grounds[-1][1] == start: grounds[-1][1] += n
            else: grounds.append([start, n, bg])
        extra = (' opacity=".55"' if dim else "")
        if k == "blank": continue
        if k in LINES:
            d = "M0 8.5h%d" % (n * W) if k == "─" else "".join(re.sub(r"M([\d.]+)", lambda m: "M%g" % (float(m[1]) + i * W), LINES[k]) for i in range(n))
            ink.append('<path transform="translate(%d)" d="%s" stroke="%s" fill="none"%s/>' % (start * W, d, fg, extra)); continue
        text = "".join(c or " " for c in cells[start:x]).rstrip() if k == "text" else cells[start]
        extra += (' font-weight="bold"' if bold else "") + (' text-decoration="underline"' if under else "") + (' textLength="%d"' % (len(text) * W) if k == "text" and len(text) > 1 else "")
        ink.append('<text x="%d" y="13" fill="%s"%s>%s</text>' % (start * W, fg, extra, html.escape(text)))
    return "".join('<rect x="%d" width="%d" height="%d" fill="%s"/>' % (x * W, n * W, H, bg) for x, n, bg in grounds) + "".join(ink)


def film(shots, rows, name):
    """One picture after the other. A row that is the same in several is kept once, which makes the file small."""
    w, h, total, at = COLS * W + 24, ROWS * H + 54, sum(s[3] for s in shots), 0
    out = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 %d %d" width="%d" height="%d" font-family="Menlo, Consolas, \'DejaVu Sans Mono\', monospace" font-size="%s" xml:space="preserve">' % (w, h, w, h, SIZE),
           '<rect width="%d" height="%d" rx="8" fill="%s"/><rect x="8" y="8" width="%d" height="%d" rx="4" fill="%s"/>' % (w, h, PAGE, COLS * W + 8, ROWS * H + 8, SCREEN),
           "<defs>%s</defs>" % "".join('<g id="r%d">%s</g>' % (n, r) for r, n in rows.items())]
    for n, (ids, keys, label, seconds) in enumerate(shots):
        a, b, last = at / total, (at + seconds) / total, n == len(shots) - 1; at += seconds
        values, times = ("visible;hidden", "0;%.5f" % b) if n == 0 else ("hidden;visible", "0;%.5f" % a) if last else ("hidden;visible;hidden", "0;%.5f;%.5f" % (a, b))
        # Without animation the last screen stays.
        out.append('<g visibility="%s"><animate attributeName="visibility" values="%s" keyTimes="%s" dur="%.2fs" calcMode="discrete" repeatCount="indefinite"/>' % ("visible" if last else "hidden", values, times, total))
        out.append("".join('<use href="#r%d" x="12" y="%d"/>' % (i, 12 + y * H) for y, i in enumerate(ids) if i is not None))
        out.append('<text x="14" y="%d" fill="%s" font-size="15" font-weight="bold">%s</text><text x="%d" y="%d" fill="%s" font-size="15" text-anchor="end">%s</text></g>' % (h - 14, PINK, html.escape(keys), w - 14, h - 14, INK, html.escape(label)))
    with open(name, "w") as f: f.write("\n".join(out) + "</svg>\n")
    print("%s: %d pictures, %.1f seconds, %d kB" % (os.path.relpath(name, ROOT), len(shots), total, os.path.getsize(name) // 1000))


def main():
    for program in (PH, FAKE):
        if not os.path.exists(program): sys.exit("no %s: run make build tools" % os.path.relpath(program, ROOT))
    if len(SOCK.encode()) > 103: sys.exit("the path of this checkout is too long for a socket: " + SOCK)
    shutil.rmtree(HOME, ignore_errors=True); os.makedirs(BIN); os.mkdir(DIR)
    os.link(PH, BIN + "/ph"); os.link(FAKE, BIN + "/claude")
    for name, _ in AGENTS: os.makedirs(HOME + "/" + name + "/.git")
    log = open(HOME + "/daemon.log", "w")
    # What the script types is typed by the host user: this program is the terminal they sit at.
    daemon = subprocess.Popen([PH, "daemon", SOCK, HOME + "/state.json", HOME + "/ph.log"], cwd=HOME, stdin=subprocess.DEVNULL, stdout=log, stderr=log, env={**ENV, "PH_TERMINAL": terminal()})
    w = None
    try:
        end = time.time() + 15
        while subprocess.run([PH, "ls"], env=ENV, capture_output=True).returncode:
            if time.time() > end or daemon.poll() is not None: sys.exit("the daemon did not start: see " + HOME + "/daemon.log")
            time.sleep(0.05)
        others = [p["pane"] for p in json.loads(ph("ls", "--json"))]
        if len(others) > 1: sys.exit("this is not a ph of its own: " + str(others))
        for n, (name, prompt) in enumerate(AGENTS):
            place = [[], ["--right", AGENTS[0][0]], ["--below", AGENTS[1][0]]][n]
            ph("new", *place, "-n", name, "-c", HOME + "/" + name, "claude", "--session-id", name + "-1", prompt)
        if others: ph("close", *others)
        ph("set", "width=28")
        ph("wait", *[a[0] for a in AGENTS], "--all", "--state", "working", "--timeout", "15")
        rows, shots, w = {}, [], Window()

        def shot(keys, label, seconds):
            ids = []
            for y in range(ROWS):
                r = drawn(w.cells[y], w.styles[y], w.cursor[0] if w.cursor and w.cursor[1] == y else None)
                ids.append(rows.setdefault(r, len(rows)) if r else None)
            shots.append((ids, keys, label, seconds))
            if "-v" in sys.argv: print("== %s | %s\n%s" % (keys, label, "\n".join(w.rows)))

        story(w, shot)
        film(shots, rows, ROOT + "/docs/film.svg")
    finally:
        if w: os.kill(w.pid, signal.SIGKILL); w.emulator.kill()
        daemon.terminate()
        try: daemon.wait(10)
        except subprocess.TimeoutExpired: daemon.kill()


def terminal():
    """The file that this Python runs from, as macOS says it."""
    import ctypes
    b = ctypes.create_string_buffer(4096)
    ctypes.CDLL(None).proc_pidpath(os.getpid(), b, 4096)
    return b.value.decode()


main()
