#!/usr/bin/env python3
"""Screen-parity check: run scenarios from the parity list (scenarios.json) on tmux
(the reference, driven by its keys) and another target (driven by its CLI), then
compare normalised state: pane geometry as fractions of the tab area, tab count and active tab,
and what each scenario expects on screen or in the clipboard file.

Usage: screens.py [target] [--conf tmux.conf]   (target default zellij; "tmux" compares tmux to itself)
"""
import json, os, re, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness as h

S, C, A = 1, 2, 4


class TmuxKeys:
    """tmux driven with key bindings through the outer terminal."""
    def __init__(self, t): self.t = t; self.o = t.run.outer
    def prefix(self, ch): self.t.send(self.o.key(20, C, "a") + ch.encode())
    def act(self, name, arg=None):
        t, o = self.t, self.o
        if name == "split_right": self.prefix("s")
        elif name == "split_down": self.prefix("i")
        elif name == "new_tab": self.prefix("c")
        elif name == "select_tab": t.send(o.key(6 + arg, A, str(arg)))
        elif name == "shrink_left": t.send(o.key(76, C | S, "") * arg)   # C-S-Left, 5 cells each
        elif name == "move_tab_right": t.send(b"\x1b[9001~")              # iTerm's Cmd-Right hex code
        elif name == "zoom": self.prefix("z")
        elif name == "copy_line":  # copy mode, line above the cursor, vi select, y
            self.prefix("[")
            for k in b"k0v$y": time.sleep(0.15); t.send(bytes([k]))
        elif name == "scroll_up": self.prefix("["); time.sleep(0.2); t.send(o.key(74, 0, "") * arg)
        elif name == "focus_left": t.send(o.key(20 + 7, C, "h"))
        else: raise NotImplementedError(name)
    def state(self):
        t = self.t
        win = [l.split() for l in t.windows()]
        lay = t.layout()
        W, H = t.run.screen()["cols"], t.run.screen()["rows"] - 1
        panes = sorted((round(int(p["x"]) / W, 2), round(int(p["y"]) / H, 2), round(int(p["w"]) / W, 2), round(int(p["h"]) / H, 2)) for p in lay)
        zoomed = t.tm("display", "-p", "#{window_zoomed_flag}").strip() == "1"
        return {"tabs": len(win), "active_tab": [i for i, w in enumerate(win) if w[2] == "1"][0] + 1,
                "panes": panes, "zoomed": zoomed, "tab_names": [w[1] for w in win]}


class ZellijCli:
    """Zellij driven through `zellij action`, the way an agent would drive it."""
    def __init__(self, t): self.t = t
    def act(self, name, arg=None):
        z = lambda *a: self.t.z("action", *a)
        if name == "split_right": z("new-pane", "--direction", "right")
        elif name == "split_down": z("new-pane", "--direction", "down")
        elif name == "new_tab": z("new-tab")
        elif name == "select_tab": z("go-to-tab", str(arg))
        elif name == "shrink_left":
            for _ in range(arg * 2): z("resize", "increase", "left")  # focused pane is the right one
        elif name == "move_tab_right": z("move-tab", "right")
        elif name == "zoom": z("toggle-fullscreen")
        elif name == "scroll_up":
            for _ in range(arg): z("page-scroll-up")
        elif name == "focus_left": z("move-focus", "left")
        elif name == "copy_line": raise NotImplementedError("copy needs a mouse drag or a config")
        else: raise NotImplementedError(name)
    def state(self):
        panes = json.loads(self.t.z("action", "list-panes", "--json", "--all") or "[]")
        tabs = json.loads(self.t.z("action", "list-tabs", "--json") or "[]")
        term = [p for p in panes if not p["is_plugin"] and not p.get("is_suppressed")]
        cur = [tb["position"] for tb in tabs if tb["active"]][0]
        W = self.t.run.screen()["cols"]; H = self.t.run.screen()["rows"] - 2  # tab bar + status bar
        mine = [p for p in term if p["tab_position"] == cur]
        full = any(p["is_fullscreen"] for p in mine)
        panes = sorted((round(p["pane_x"] / W, 2), round((p["pane_y"] - 1) / H, 2), round(p["pane_columns"] / W, 2), round(p["pane_rows"] / H, 2)) for p in mine)
        ntabs = len({p["tab_position"] for p in term})
        return {"tabs": ntabs, "active_tab": cur + 1, "panes": panes, "zoomed": full,
                "tab_names": sorted({p["tab_name"] for p in term})}


def run(tname, scen, conf=None):
    kw = {"conf": conf} if (tname == "tmux" and conf) else {}
    t = h.TARGETS[tname](120, 40, **kw); t.start(); t.ready()
    drv = TmuxKeys(t) if tname == "tmux" else ZellijCli(t)
    res = {"ok": True, "notes": []}
    t0 = time.time()
    try:
        os.makedirs(os.path.join(t.env["HOME"], "proj", "sub"), exist_ok=True)
        t.type("cd proj/sub && clear\r"); time.sleep(0.3)
        for st in scen["steps"]:
            if "do" in st:
                drv.act(st["do"], st.get("arg")); time.sleep(0.4); t.run.wait_stable(0.15)
            elif "type" in st:
                t.type(st["type"]); t.run.wait_stable(0.15)
            elif "wait_text" in st:
                try: t.wait_text(st["wait_text"], 4)
                except TimeoutError: res["ok"] = False; res["notes"].append("missing text %r" % st["wait_text"])
            elif "outer_resize" in st:
                t.run.resize(*st["outer_resize"]); time.sleep(0.6)
            elif "clip" in st:
                p = os.path.join(t.env["HOME"], "clip")
                got = open(p).read() if os.path.exists(p) else None
                if got != st["clip"]: res["ok"] = False; res["notes"].append("clip %r" % got)
        res["state"] = drv.state()
    except NotImplementedError as e:
        res["ok"] = None; res["notes"].append("not automated: %s" % e)
    finally:
        res["secs"] = round(time.time() - t0, 2)
        t.stop()
    return res


def same(a, b, tol=0.05):
    if a is None or b is None: return False
    if a["tabs"] != b["tabs"] or a["active_tab"] != b["active_tab"] or a["zoomed"] != b["zoomed"]: return False
    if len(a["panes"]) != len(b["panes"]): return False
    return all(abs(x - y) <= tol for p, q in zip(a["panes"], b["panes"]) for x, y in zip(p, q))


def main():
    args = sys.argv[1:]
    conf = None
    if "--conf" in args: i = args.index("--conf"); conf = args[i + 1]; del args[i:i + 2]
    other = args[0] if args else "zellij"
    scens = json.load(open(os.path.join(h.HERE, "scenarios.json")))
    out = []
    for sc in scens:
        ref = run("tmux", sc)
        got = run(other, sc, conf=conf)
        verdict = "same" if (ref["ok"] and got["ok"] and same(ref.get("state"), got.get("state"))) else ("n/a" if got["ok"] is None else "DIFF")
        out.append({"scenario": sc["name"], "verdict": verdict, "ref": ref, "got": got})
        print("%-22s %-5s ref %.1fs %s | %s %.1fs %s %s" % (sc["name"], verdict, ref["secs"], ref.get("state", {}).get("panes"),
              other, got["secs"], got.get("state", {}).get("panes"), "; ".join(ref["notes"] + got["notes"])), flush=True)
    json.dump(out, open(os.path.join(h.TMP, "screens-%s.json" % other), "w"), indent=1)


if __name__ == "__main__":
    main()
