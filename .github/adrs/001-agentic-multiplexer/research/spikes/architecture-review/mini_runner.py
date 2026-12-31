# A small Python copy of the Go workflow runner, enough for five workflows
# (w01, w02, d01, d02, d12), to compare speed and size. Not for main.
#   python3 mini_runner.py PH TOOLS_DIR WORKFLOW_DIR NAME...
import fcntl, json, os, pty, re, shlex, shutil, signal, struct, subprocess, sys, tempfile, termios, threading, time
from phsock import do

ph, tools, wfdir = map(os.path.abspath, sys.argv[1:4])
fake, fakebin = f"{tools}/phfake", f"{tools}/fakebin"
KEYS = {"Up": b"\x1b[A", "Down": b"\x1b[B", "Right": b"\x1b[C", "Left": b"\x1b[D"}
NAMED = {"Enter": 13, "Tab": 9, "Escape": 27, "Backspace": 127, "Space": 32, "backslash": 92}
ANSWERS = [(b"\x1b[?u", b"\x1b[?0u"), (b"\x1b]10;?", b"\x1b]10;rgb:c0c0/c0c0/c0c0\x1b\\"), (b"\x1b]11;?", b"\x1b]11;rgb:1010/2020/3030\x1b\\"),
           (b"\x1b[16t", b"\x1b[6;33;16t"), (b"\x1b[c", b"\x1b[?62;22c")]


def key(spec):
    if spec in KEYS:
        return KEYS[spec]
    mods = 1
    while len(spec) > 2 and spec[1] == "-":
        mods += {"S": 1, "M": 2, "C": 4}[spec[0]]; spec = spec[2:]
    if spec in ("PageUp", "PageDown"):
        return b"\x1b[%d;%d~" % (5 + (spec == "PageDown"), mods)
    cp = NAMED.get(spec) or ord(spec[0])
    if mods == 1:
        return {13: b"\r", 27: b"\x1b[27u"}.get(cp, chr(cp).encode())
    return b"\x1b[%d;%du" % (cp, mods)


class Term:
    def __init__(self, d, cols, rows, args):
        self.cols, self.rows, self.out = cols, rows, bytearray()
        env = {k: v for k, v in os.environ.items() if not k.startswith(("PH_", "TMUX", "LC_"))}
        env.update(PH_SOCK=d.sock, PH_DIR=d.dir, TERM="xterm-256color", LANG="en_US.UTF-8")
        self.m, s = pty.openpty()
        fcntl.ioctl(self.m, termios.TIOCSWINSZ, struct.pack("4H", rows, cols, 0, 0))
        self.p = subprocess.Popen([ph, *args], env=env, cwd=d.dir, stdin=s, stdout=s, stderr=s, start_new_session=True,
                                  preexec_fn=lambda: fcntl.ioctl(0, termios.TIOCSCTTY, 0))
        os.close(s)
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        while True:
            try:
                b = os.read(self.m, 65536)
            except OSError:
                return
            if not b:
                return
            self.out += b
            for q, a in ANSWERS:
                if q in b:
                    os.write(self.m, a)

    def keys(self, n):
        r = subprocess.run([ph, "screen-text", str(self.cols), str(self.rows)], input=bytes(self.out), capture_output=True)
        v = json.loads(r.stdout)
        m = {f"{n}.row.{y}": s for y, s in enumerate(v["rows"])}
        m.update({f"{n}.sgr.{x}.{y}": c for y, r in enumerate(v["styles"]) for x, c in enumerate(r)})
        raw = not termios.tcgetattr(self.m)[3] & termios.ICANON
        m.update({f"{n}.cursor": "%d,%d" % tuple(v["cursor"]), f"{n}.cursor_visible": str(v["cursor_visible"]).lower(), f"{n}.modes": v["modes"],
                  f"{n}.tty": "raw" if raw else "cooked", f"{n}.alive": str(self.p.poll() is None).lower()})
        return m


class Daemon:
    def __init__(self, name):
        self.dir = tempfile.mkdtemp(prefix=name + "-", dir=os.path.abspath(os.environ.get("AR_TMP", ".")))
        self.sock, self.terms = os.path.expanduser(f"~/.ph-ar-{os.getpid()}.sock"), {}
        env = {**os.environ, "PH_DEFAULT_CMD": f"{fake} sh", "PATH": f"{fakebin}:{os.path.dirname(ph)}:{os.environ['PATH']}"}
        self.p = subprocess.Popen([ph, "daemon", self.sock, f"{self.dir}/state.json"], env=env, cwd=self.dir, stderr=subprocess.DEVNULL)
        while True:
            try:
                do(self.sock, "version"); return
            except OSError:
                time.sleep(0.002)

    def snap(self):
        return json.loads(do(self.sock, "state")["text"])

    def close(self):
        for t in self.terms.values():
            t.p.kill(); t.p.wait(); os.close(t.m)
        self.p.send_signal(signal.SIGTERM)
        self.p.wait(5)
        shutil.rmtree(self.dir)


def flat(s):
    m = {"tabs": len(s["tabs"]), "active": ""} | {k: s[k] for k in ("focus", "clients", "subs", "unhandled", "drops", "cols", "rows")}
    for i, t in enumerate(s["tabs"], 1):
        for p in t["panes"]:
            m |= {f"{p['name']}.{k}": v for k, v in p.items()}
            n = p["name"]
            m |= {f"{n}.size": f"{p['w']}x{p['h']}", f"{n}.pos": f"{p['x']},{p['y']}", f"{n}.tab": i, f"{n}.prog": p["title"].removeprefix("size=")}
        m |= {f"tab.{i}.{k}": t[k] for k in ("mark", "shown", "name", "zoom")} | {f"tab.{i}.panes": ",".join(p["name"] for p in t["panes"])}
        if t["active"]:
            m["active"] = i
    return {k: str(v).lower() if isinstance(v, bool) else str(v) for k, v in m.items()}


def invariants(d, s):
    bad = []
    for t in s["tabs"]:
        cells = set()
        for p in t["panes"]:
            if (p["w"], p["h"]) != (p["term_w"], p["term_h"]):
                bad.append(f"{p['name']}: box and terminal differ")
            if p["title"].startswith("size=") and p["title"] != f"size={p['w']}x{p['h']}":
                bad.append(f"{p['name']}: program told {p['title']}")
            if t["zoom"] and p["name"] != t["zoom"]:
                continue
            box = {(x, y) for y in range(p["y"] - 1, p["y"] + p["h"] + 1) for x in range(p["x"] - 1, p["x"] + p["w"] + 1)}
            if box & cells:
                bad.append(f"{p['name']} overlaps")
            cells |= box
        if t["panes"] and len(cells) != s["cols"] * (s["rows"] - 2):
            bad.append("the boxes do not cover the area")
    if s["tabs"] and sum(t["active"] for t in s["tabs"]) != 1:
        bad.append("not one active tab")
    for n, t in d.terms.items():
        if t.p.poll() is None and s["tabs"] and s["clients"] and (t.cols, t.rows) == (s["cols"], s["rows"]):
            m = t.keys(n)
            if not m[f"{n}.row.0"].startswith(" 1 "):
                bad.append("row 0 is not the tab bar")
            corners = sum(c == "╭" and "38;2;43;183;253" in m[f"{n}.sgr.{x}.{y}"] for y in range(t.rows) for x, c in enumerate(m[f"{n}.row.{y}"]))
            if corners != 1:
                bad.append(f"{corners} focused borders")
    return bad


def settle(d, check):
    end = time.time() + 2
    while True:
        bad = check(d.snap())
        if not bad or time.time() > end:
            return bad
        time.sleep(0.002)


OPS = {"=": lambda a, b: a == b, "~=": lambda a, b: b in a, "!~=": lambda a, b: b not in a, "<=": lambda a, b: float(a) <= float(b), ">=": lambda a, b: float(a) >= float(b)}


def step(d, w, line):
    def ok(op, **kw):
        r = do(d.sock, op, **kw)
        return [] if r["ok"] else [r["err"]]
    argv = lambda a: [fake, *a[1:]] if a[:1] == ["fake"] else a
    joined = lambda a: b"".join(map(key, a))
    match w[0]:
        case "size": return ok("ui-size", cols=int(w[1]), rows=int(w[2]))
        case "newtab": return ok("newtab", name=w[1], argv=argv(w[2:]))
        case "split": return ok("split", pane=w[1], data=w[2].encode(), name=w[3], argv=argv(w[4:]))
        case "kill" | "focus": return ok(w[0], pane=w[1])
        case "tab": return ok("tab", a=int(w[1]))
        case "attach" | "detach": return ok(w[0])
        case "keys": return ok("input", data=joined(w[1:]))
        case "say": return ok("send", pane=w[1], data=(" ".join(w[2:]) + "\r").encode())
        case "term": d.terms[w[1]] = Term(d, int(w[2]), int(w[3]), w[4:]); return []
        case "termkeys": os.write(d.terms[w[1]].m, joined(w[2:])); return []
        case "expect":
            want = [re.match(r"(.+?)(!~=|~=|<=|>=|=)(.*)", e, re.S).groups() for e in w[1:]]
            def check(s):
                m = flat(s)
                for n, t in d.terms.items():
                    if n + "." in line:
                        m |= t.keys(n)
                return [f"expected {k}{o}{v!r}, got {m.get(k)!r}" for k, o, v in want if k not in m or not OPS[o](m[k], v)]
            return settle(d, check)
    return [f"unknown step {w[0]}"]


for name in sys.argv[4:]:
    d, t0, n = Daemon(name), time.time(), 0
    bad = []
    for line in open(f"{wfdir}/{name}.wf"):
        line = line.strip()
        if not line or line[0] == "#" or line.startswith("ref:"):
            continue
        n += 1
        words = [w.replace('\\\\', '\\') for w in shlex.split(line)]
        bad = step(d, words, line) or settle(d, lambda s: invariants(d, s))
        if bad:
            break
    print("FAIL" if bad else "PASS", name, f"steps={n} ms={(time.time() - t0) * 1000:.0f}", *([line, bad] if bad else []))
    d.close()
