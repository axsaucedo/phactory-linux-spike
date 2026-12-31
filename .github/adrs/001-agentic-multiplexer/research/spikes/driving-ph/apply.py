"""Spike: one document that says the tabs and panes, over today's ph commands. Not the feature.

    apply.py FILE             open what is missing, move what is misplaced, say what was done (A, one-off)
    apply.py FILE --dry-run   only say it
    apply.py FILE --keep      do it again each second for ever: ph makes the screen match the file (B)
    apply.py --now            the document of what is open now

A pane is known by its session, else by its name. Nothing is ever closed, and tabs that the document
does not name stay where they are.
"""
import json
import os
import subprocess
import sys
import time

PH = os.environ.get("PH_BIN", "ph")


def ph(*all_, together=False):
    """Each a command. One after the other, or together; what each printed."""
    out, running = [], []
    for a in all_:
        p = subprocess.Popen([PH, *map(str, a)], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        running.append((a, p))
        if not together:
            out.append(end(*running.pop()))
    return out + [end(a, p) for a, p in running]


def end(a, p):
    out, err = p.communicate(timeout=60)
    if p.returncode:
        raise SystemExit(f"ph {' '.join(map(str, a))}: {err.strip()}")
    return out.strip()


def now():
    return json.loads(ph(["ls", "--json"])[0])


def apply(doc, dry=False):
    did, panes = [], now()
    wanted = [(t, p) for t in doc["tabs"] for p in t["panes"]]
    for _, p in wanted:
        if not p.get("name"):
            raise SystemExit(f"a pane needs a name, or a second apply would open it again: {p}")

    def find(p):
        by_session = [q for q in panes if p.get("session") and q["session"] == p["session"]]
        return next(iter(by_session + [q for q in panes if q["pane"] == p["name"]]), None)

    # 1. What is missing opens, all of it together, each in a tab of its own.
    new, typed = [], []
    for t, p in wanted:
        if find(p):
            continue
        did.append(f"open {p['name']} in {t['name']}")
        new.append(["new", "-n", p["name"], "-c", os.path.expanduser(p["folder"]), "--about", p.get("about", ""), "--no-focus"])
        run = p.get("command") or (f"claude --resume {p['session']}" if p.get("session") else "")
        if run:
            typed.append(["send", p["name"], run, "--enter"])
    if dry and new:
        return did + ["and then the tabs get their names and order"]
    ph(*new, together=True)
    ph(*typed, together=True)
    panes = now() if new else panes

    # 2. Each pane into the tab of the first one of its tab. Numbers change, so look after each.
    for t in doc["tabs"]:
        for p in t["panes"][1:]:
            first, it = find(t["panes"][0]), find(p)
            if it["tab"] != first["tab"]:
                did.append(f"move {it['pane']} to {t['name']}")
                if not dry:
                    ph(["move-pane", it["pane"], first["tab"]])
                    panes = now()

    # 3. Names, and the order among the places that these tabs have now.
    at = [find(t["panes"][0])["tab"] for t in doc["tabs"]]
    called = {q["tab"]: q["tab_name"] for q in panes}
    names = [(n, t["name"]) for n, t in zip(at, doc["tabs"]) if called[n] != t["name"]]
    did += [f"name tab {n} {name}" for n, name in names]
    moves = []
    tabs = list(range(1, max(called) + 1))
    for to, tab in zip(sorted(at), at):
        i = tabs.index(tab)
        if i + 1 != to:
            tabs.insert(to - 1, tabs.pop(i))
            moves.append((i + 1, to))
    did += [f"move tab {a} to {b}" for a, b in moves]
    if not dry:
        ph(*[["rename-tab", *n] for n in names], together=True)
        ph(*[["move-tab", *m] for m in moves])
    return did


def document():
    tabs = {}
    for p in now():
        t = tabs.setdefault(p["tab"], {"name": p["tab_name"], "panes": []})
        one = {"name": p["pane"], "folder": p["folder"], "about": p["about"], "session": p["session"]}
        t["panes"].append({k: v for k, v in one.items() if v})
    return {"tabs": [tabs[n] for n in sorted(tabs)]}


if __name__ == "__main__":
    a = sys.argv[1:]
    if a == ["--now"]:
        print(json.dumps(document(), indent=1))
    elif "--keep" in a:
        while True:
            for line in apply(json.load(open(a[0]))):
                print(line, flush=True)
            time.sleep(1)
    else:
        print("\n".join(apply(json.load(open(a[0])), "--dry-run" in a) or ["nothing to do"]))
