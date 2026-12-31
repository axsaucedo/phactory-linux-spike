#!/usr/bin/env python3
"""Key table in a two-pane split, for our UI client (amux) and tmux 3.4, against `direct`.

Uses the round 2 oracle (../oracle): libghostty-vt as the outer terminal, probe.py in the
panes. Both targets get tmux-like keys through the outer terminal: C-a s splits left/right,
C-h / C-l move between panes. Left pane: probe in kitty mode. Right pane: probe in legacy mode.
Both probes run at once, so every row also records whether anything leaked into the OTHER pane.
The events run puts an events probe (paste, SGR mouse, focus) in both panes.

Usage: keys_split.py [amux] [tmux]   -> markdown table on stdout, JSON under tmp/oracle/
"""
import json, os, re, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "oracle"))
import harness as h
import keys as k

AMUX = os.path.join(HERE, "bin", "amux")


class Amux(h.Target):
    """Our daemon plus the `amux ui` client, run in the harness pty."""
    name = "amux"
    origin = (0, 1)

    def start(self):
        self.env["AMUX_SOCK"] = os.path.expanduser("~/.r3-o%d.sock" % h.PID)
        self.env["AMUX_SHELL"] = "/bin/sh"
        self.log = os.path.join(h.TMP, "amux-daemon.log")
        self.dpid = int(subprocess.run([AMUX, "daemon", self.log], env=self.env, capture_output=True, text=True).stdout)
        for _ in range(50):
            if os.path.exists(self.env["AMUX_SOCK"]): break
            time.sleep(0.02)
        self.a("new", "-cwd", self.env["HOME"], "--", "/bin/sh")
        self.run = h.PtyRun([AMUX, "ui"], self.env, self.cols, self.rows, cwd=self.env["HOME"], filt=self.filt)
        self.run.wait_text("$")

    def a(self, *args):
        return subprocess.run([AMUX] + list(args), env=self.env, capture_output=True, text=True).stdout

    def layout(self):
        return json.loads(self.a("list", "-json"))

    def stop(self):
        try: os.kill(self.dpid, 15)
        except (ProcessLookupError, AttributeError): pass
        super().stop()


h.TARGETS["amux"] = Amux
LETTER = k.letter
PREFIX = (LETTER("a"), k.C, "a")


def press(t, key, mods=0, text=""):
    t.send(t.run.outer.key(key, mods, text)); time.sleep(0.15)


def setup(tname, left_mode, right_mode, tag):
    t = h.TARGETS[tname](100, 30)
    t.start(); t.ready()
    press(t, *PREFIX); press(t, LETTER("s"), 0, "s")  # split: focus moves to the new right pane
    time.sleep(0.5)
    logs = {}
    for side, mode, move in (("right", right_mode, None), ("left", left_mode, (LETTER("h"), k.C, "h"))):
        if move: press(t, *move)
        logs[side] = os.path.join(h.TMP, "probe-%s-%s-%s.log" % (tname, tag, side))
        open(logs[side], "wb").close()
        t.type("%s %s %s %s\r" % (sys.executable, os.path.join(h.HERE, "probe.py"), logs[side], " ".join(k.MODES[mode])))
        time.sleep(0.6)
    t.wait_text("READY")
    time.sleep(0.4)
    return t, logs


def ready_pos(t, which):
    """Outer (col, row) of the READY text in the left or right pane."""
    scr = t.run.screen()
    hits = [(l.index("READY"), i) for i, l in enumerate(scr["lines"]) if "READY" in l]
    for i, l in enumerate(scr["lines"]):
        for m in re.finditer("READY", l):
            hits.append((m.start(), i))
    hits = sorted(set(hits))
    return hits[0] if which == "left" else hits[-1]


def refocus(t, side):
    if t.name == "amux":
        t.a("focus", "1" if side == "left" else "2")
    else:
        t.tm("select-pane", "-t", "{left}" if side == "left" else "{right}")
    time.sleep(0.05)


def sizes(logs): return {s: os.path.getsize(f) for s, f in logs.items()}


def got(logs, before, side):
    return k.delivered(logs[side], before[side])


def run_keys(tname):
    """Left pane kitty, right pane legacy; run every key into each, focused by C-h / C-l."""
    t, logs = setup(tname, "kitty", "legacy", "keys")
    res = {"kitty": {}, "legacy": {}}
    try:
        o = t.run.outer
        for side, mode, move in (("left", "kitty", None), ("right", "legacy", (LETTER("l"), k.C, "l"))):
            if move: press(t, *move); time.sleep(0.3)
            other = "right" if side == "left" else "left"
            for label, kind, args in k.KEYS:
                refocus(t, side)  # a bound key (C-l, C-a ...) may have moved focus; undo it without keys
                before = sizes(logs)
                t.send(o.key(*args))
                g = got(logs, before, side)
                leak = k.delivered(logs[other], before[other], timeout=0.05)
                res[mode][label] = {"got": g.hex(), "leak": leak.hex()}
    finally:
        t.stop()
    return res


def run_events(tname):
    t, logs = setup(tname, "events", "events", "events")
    res = {}
    try:
        o = t.run.outer
        # Each events probe reported its cursor row (pane-relative, 1-based); the click
        # lands two rows below READY, so the expected pane row is that report + 1.
        exp = {}
        for s in logs:
            m = re.search(rb"\x1b\[(\d+);(\d+)R", k.delivered(logs[s], 0, timeout=0.2))
            exp[s] = int(m.group(1)) + 1 if m else None
        res["_expect_row"] = exp
        lc, lr = ready_pos(t, "left"); rc, rr = ready_pos(t, "right")
        rows = [
            ("paste 2 lines", "left", lambda: o.paste("line1\nline2")),
            ("paste 3 lines", "left", lambda: o.paste("one\ntwo\nthree")),
            ("click", "left", lambda: o.mouse(0, 1, lc + 5, lr + 2) + o.mouse(1, 1, lc + 5, lr + 2)),
            ("wheel up", "left", lambda: o.mouse(0, 4, lc + 5, lr + 2)),
            ("focus out+in", "left", lambda: o.focus(True) + o.focus(False)),
            ("wheel over the other pane", "right", lambda: o.mouse(0, 4, rc + 5, rr + 2)),
            ("click the other pane", "right", lambda: o.mouse(0, 1, rc + 5, rr + 2) + o.mouse(1, 1, rc + 5, rr + 2)),
            ("then type a", "right", lambda: o.key(LETTER("a"), 0, "a")),
        ]
        for label, side, fn in rows:
            before = sizes(logs)
            t.send(fn())
            time.sleep(0.05)
            other = "right" if side == "left" else "left"
            res[label] = {"side": side, "got": got(logs, before, side).hex(),
                          "other": k.delivered(logs[other], before[other], timeout=0.1).hex()}
    finally:
        t.stop()
    return res


def direct_ref():
    return {m: k.run_mode("direct", m) for m in ("legacy", "kitty", "events")}


def main(targets):
    ref = direct_ref()
    out = {"direct": ref}
    for tn in targets:
        t0 = time.time()
        out[tn] = {"keys": run_keys(tn), "events": run_events(tn), "secs": round(time.time() - t0, 1)}
    json.dump(out, open(os.path.join(h.TMP, "keys-split.json"), "w"), indent=1)
    show = k.show
    print("| pane | key | direct | " + " | ".join(targets) + " |")
    print("|---|---|---|" + "---|" * len(targets))
    for mode in ("kitty", "legacy"):
        for label, _, _ in k.KEYS:
            r = ref[mode][label]["got"]
            cells = []
            for tn in targets:
                c = out[tn]["keys"][mode][label]
                s = "same" if c["got"] == r else show(c["got"])
                if c["leak"]: s += " **leak: %s**" % show(c["leak"])
                cells.append(s)
            print("| %s | %s | %s | %s |" % (mode, label, show(r), " | ".join(cells)))
    for label in ("paste 2 lines", "paste 3 lines", "click", "wheel up", "focus out+in",
                  "wheel over the other pane", "click the other pane", "then type a"):
        rkey = {"paste 3 lines": None, "wheel over the other pane": "wheel up", "click the other pane": "click",
                "then type a": None}.get(label, label)
        r = ref["events"][rkey]["got"] if rkey else ""
        cells = []
        for tn in targets:
            c = out[tn]["events"][label]
            s = show(c["got"]) if not r or c["got"] != r else "same"
            if c["other"]: s += " (other pane: %s)" % show(c["other"])
            cells.append(s)
        print("| events | %s | %s | %s |" % (label, show(r) if r else "-", " | ".join(cells)))
    print("\nexpected click rows:", {tn: out[tn]["events"]["_expect_row"] for tn in targets})
    print("seconds:", {tn: out[tn]["secs"] for tn in targets})


if __name__ == "__main__":
    main(sys.argv[1:] or ["amux", "tmux"])
