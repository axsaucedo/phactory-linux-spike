#!/usr/bin/env python3
"""Key-delivery check: press keys on the outer terminal (encoded by libghostty-vt for the modes
the multiplexer set on it, as Ghostty would) and record what bytes reach a probe in the pane.
The `direct` target (no multiplexer) is the reference.

Usage: keys.py [target ...]   -> prints a markdown table and writes tmp/oracle/keys-<target>.json
"""
import json, os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness as h

S, C, A = 1, 2, 4  # GHOSTTY_MODS_*
K = dict(enter=58, tab=64, bs=53, esc=120, space=63, down=75, left=76, right=77, up=78, home=71, end=69,
         pgup=74, pgdn=73, delete=68, f1=121, f5=125, f12=132, period=47, slash=50, d1=7)
def letter(c): return 20 + ord(c) - 97

# (label, kind, args). kind: key (key, mods, text) | paste (text) | click | wheel | focus
KEYS = [
    ("a", "key", (letter("a"), 0, "a")), ("é (text)", "key", (0, 0, "é")),
    ("enter", "key", (K["enter"], 0, "")), ("shift-enter", "key", (K["enter"], S, "")),
    ("ctrl-enter", "key", (K["enter"], C, "")), ("alt-enter", "key", (K["enter"], A, "")),
    ("tab", "key", (K["tab"], 0, "")), ("shift-tab", "key", (K["tab"], S, "")),
    ("backspace", "key", (K["bs"], 0, "")), ("alt-backspace", "key", (K["bs"], A, "")),
    ("esc", "key", (K["esc"], 0, "")), ("ctrl-c", "key", (letter("c"), C, "c")),
    ("ctrl-r", "key", (letter("r"), C, "r")), ("ctrl-l", "key", (letter("l"), C, "l")),
    ("ctrl-a", "key", (letter("a"), C, "a")), ("ctrl-shift-a", "key", (letter("a"), C | S, "a")),
    ("ctrl-/", "key", (K["slash"], C, "/")), ("alt-b", "key", (letter("b"), A, "b")),
    ("alt-.", "key", (K["period"], A, ".")), ("alt-1", "key", (K["d1"], A, "1")),
    ("up", "key", (K["up"], 0, "")), ("shift-up", "key", (K["up"], S, "")),
    ("ctrl-left", "key", (K["left"], C, "")), ("alt-left", "key", (K["left"], A, "")),
    ("home", "key", (K["home"], 0, "")), ("end", "key", (K["end"], 0, "")),
    ("pgup", "key", (K["pgup"], 0, "")), ("delete", "key", (K["delete"], 0, "")),
    ("f1", "key", (K["f1"], 0, "")), ("f5", "key", (K["f5"], 0, "")), ("shift-f5", "key", (K["f5"], S, "")),
    ("f12", "key", (K["f12"], 0, "")),
]
EVENTS = [
    ("paste 2 lines", "paste", ("line1\nline2",)),
    ("click", "click", ()), ("wheel up", "wheel", ()),
    ("focus out+in", "focus", ()),
]
MODES = {"legacy": [], "kitty": ["kitty"], "events": ["paste", "mouse", "focus"]}


def delivered(log, before, quiet=0.12, timeout=0.6):
    end = time.time() + timeout; last = None; t_last = time.time()
    while time.time() < end:
        n = os.path.getsize(log)
        if n != last: last, t_last = n, time.time()
        elif n > before and time.time() - t_last >= quiet: break
        time.sleep(0.01)
    with open(log, "rb") as f:
        f.seek(before); return b"".join(bytes.fromhex(l.strip().decode()) for l in f.read().splitlines() if l.strip())


def run_mode(tname, mode, filt=None):
    t = h.TARGETS[tname](100, 30, filt=filt)
    log = os.path.join(h.TMP, "probe-%s-%s.log" % (tname, mode))
    open(log, "wb").close()
    t.start(); t.ready()
    try:
        t.type("%s %s %s %s\r" % (sys.executable, os.path.join(h.HERE, "probe.py"), log, " ".join(MODES[mode])))
        t.wait_text("READY")
        time.sleep(0.2)
        scr = t.run.screen()
        row = next(i for i, l in enumerate(scr["lines"]) if "READY" in l)
        col = scr["lines"][row].index("READY")
        o = t.run.outer; res = {}
        if mode == "events":  # first chunk is the probe's cursor report, pane-relative (1-based)
            import re
            m = re.search(rb"\x1b\[(\d+);(\d+)R", delivered(h_log := log, 0))
            r = int(m.group(1)) if m else 0
            res["_expect_click_row"] = r + 1
        for label, kind, args in (KEYS if mode != "events" else EVENTS):
            before = os.path.getsize(log)
            if kind == "key": b = o.key(*args)
            elif kind == "paste": b = o.paste(*args)
            elif kind == "click": b = o.mouse(0, 1, col + 5, row + 2) + o.mouse(1, 1, col + 5, row + 2)
            elif kind == "wheel": b = o.mouse(0, 4, col + 5, row + 2)
            elif kind == "focus": b = o.focus(True) + o.focus(False)
            t.send(b)
            res[label] = {"sent": b.hex(), "got": delivered(log, before).hex()}
        res["_origin"] = [col, row]
        return res
    finally:
        t.stop()


def show(b):
    s = bytes.fromhex(b)
    if not s: return "(nothing)"
    return "`" + "".join("^[" if c == 27 else ("^" + chr(c + 64) if c < 32 else ("^?" if c == 127 else chr(c))) for c in s.decode("utf-8", "replace").encode("latin-1", "replace")) + "`" if all(c < 128 for c in s) else "`" + s.decode("utf-8", "replace") + "`"


def main(targets):
    allres = {}
    for tn in ["direct"] + [x for x in targets if x != "direct"]:
        t0 = time.time()
        allres[tn] = {m: run_mode(tn, m) for m in MODES}
        allres[tn]["_secs"] = round(time.time() - t0, 1)
        json.dump(allres[tn], open(os.path.join(h.TMP, "keys-%s.json" % tn), "w"), indent=1)
    names = list(allres)
    print("| mode | key | " + " | ".join(names) + " |")
    print("|---|---|" + "---|" * len(names))
    for m in MODES:
        for label, _, _ in (KEYS if m != "events" else EVENTS):
            ref = allres["direct"][m][label]["got"]
            cells = [show(ref)] + [("same" if allres[n][m][label]["got"] == ref else show(allres[n][m][label]["got"])) for n in names[1:]]
            print("| %s | %s | %s |" % (m, label, " | ".join(cells)))
    print("\nseconds per target:", {n: allres[n]["_secs"] for n in names})
    print("click: expected pane row vs delivered:", {n: (allres[n]["events"].get("_expect_click_row"), bytes.fromhex(allres[n]["events"]["click"]["got"])[:12]) for n in names})
    print("origins:", {n: {m: allres[n][m]["_origin"] for m in MODES} for n in names})


if __name__ == "__main__":
    main(sys.argv[1:] or ["tmux"])
