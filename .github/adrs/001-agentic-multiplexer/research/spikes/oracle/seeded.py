#!/usr/bin/env python3
"""Seeded bugs: does the harness catch known faults? Key faults are input filters between the
outer terminal and a perfect target (direct); layout faults are tmux configs with one binding
broken. A fault is caught when at least one row or scenario differs from the clean run."""
import json, os, re, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness as h, keys, screens

KEY_MUTANTS = {
    "drops shift-enter": lambda b: b.replace(b"\x1b[27;2;13~", b"\r").replace(b"\x1b[13;2u", b"\r"),
    "strips paste brackets": lambda b: b.replace(b"\x1b[200~", b"").replace(b"\x1b[201~", b""),
    "swallows focus events": lambda b: b.replace(b"\x1b[I", b"").replace(b"\x1b[O", b""),
    "mouse row off by one": lambda b: re.sub(rb"\x1b\[<(\d+);(\d+);(\d+)([Mm])", lambda m: b"\x1b[<%s;%s;%d%s" % (m.group(1), m.group(2), int(m.group(3)) + 1, m.group(4)), b),
    "drops alt on arrows": lambda b: b.replace(b"\x1b[1;3D", b"\x1b[D"),
    "kitty esc as plain esc": lambda b: b.replace(b"\x1b[27u", b"\x1b"),
}
CONF_MUTANTS = {
    "split at 40%": ("bind s split-window -h -c", "bind s split-window -h -l 40% -c"),
    "split loses folder": ('bind s split-window -h -c "#{pane_current_path}"', "bind s split-window -h"),
    "new tab loses folder": ('bind c new-window -c "#{pane_current_path}"', "bind c new-window"),
    "resize step 1 not 5": ("bind -n C-S-Left resize-pane -L 5", "bind -n C-S-Left resize-pane -L 1"),
}


def main():
    clean = {m: keys.run_mode("direct", m) for m in keys.MODES}
    rows = []
    for name, f in KEY_MUTANTS.items():
        diffs = [(m, k) for m in keys.MODES for k, v in keys.run_mode("direct", m, filt=f).items()
                 if not k.startswith("_") and v["got"] != clean[m][k]["got"]]
        rows.append((name, "keys", len(diffs), diffs[:3]))
        print(rows[-1], flush=True)
    base = open(os.path.join(h.HERE, "tmux.conf")).read()
    scens = json.load(open(os.path.join(h.HERE, "scenarios.json")))
    ref = {sc["name"]: screens.run("tmux", sc) for sc in scens}
    for name, (a, b) in CONF_MUTANTS.items():
        assert a in base, a
        p = os.path.join(h.TMP, "mutant.conf"); open(p, "w").write(base.replace(a, b))
        bad = []
        for sc in scens:
            got = screens.run("tmux", sc, conf=p)
            if not (got["ok"] == ref[sc["name"]]["ok"] and screens.same(got.get("state"), ref[sc["name"]].get("state"), tol=0.0)):
                bad.append(sc["name"])
        rows.append((name, "screens", len(bad), bad))
        print(rows[-1], flush=True)
    caught = sum(1 for r in rows if r[2] > 0)
    print("caught %d of %d seeded bugs" % (caught, len(rows)))


if __name__ == "__main__":
    main()
