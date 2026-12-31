#!/usr/bin/env python3
"""Real Claude Code in both panes of a split, driven through `amux ui` with libghostty-vt as
the outer terminal (keys encoded as Ghostty would). Checks: shift-enter inserts a newline, a
three-line paste does not submit, the wheel goes to the pane under the pointer, a click
focuses a pane, typing in one pane never shows up in the other.

Usage: claude_split.py <worktree tmp dir>   (needs the owner's Claude login: real HOME)
"""
import json, os, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "oracle"))
import harness as h

AMUX = os.path.join(HERE, "bin", "amux")
TMP = os.path.abspath(sys.argv[1])
env = {k: v for k, v in os.environ.items() if not k.startswith(("TMUX", "ITERM", "TERM_PROGRAM"))}
env.update(AMUX_SOCK=os.path.expanduser("~/.r3-tc.sock"), AMUX_SHELL="/bin/zsh -f", TERM="xterm-256color")
CLAUDE = ["/bin/zsh", "-fc", "exec command claude --setting-sources project,local --model claude-haiku-5-5"]


def a(*args): return subprocess.run([AMUX] + list(args), env=env, capture_output=True, text=True).stdout
def text(pid): return a("text", str(pid))
def L(): return json.loads(a("list", "-json"))


def wait(pred, timeout=30, what=""):
    end = time.time() + timeout
    while time.time() < end:
        if pred(): return True
        time.sleep(0.2)
    raise TimeoutError(what)


def main():
    for p in ("proj-a", "proj-b"):
        os.makedirs(os.path.join(TMP, p), exist_ok=True)
    dpid = int(subprocess.run([AMUX, "daemon", os.path.join(TMP, "claude-split.log")], env=env, capture_output=True, text=True).stdout)
    time.sleep(0.5)
    res = {}
    try:
        a("new", "-cwd", os.path.join(TMP, "proj-a"), "--", *CLAUDE)
        a("split", "1", "h", "--", *CLAUDE)  # split inherits the folder of pane 1; move pane 2 by cd is not possible, fine
        run = h.PtyRun([AMUX, "ui"], env, 160, 45, cwd=TMP)
        o = run.outer
        for pid in (1, 2):  # trust dialog for the throwaway folder, if shown
            try:
                wait(lambda: "trust" in text(pid).lower() or ">" in text(pid), 40, "claude start %d" % pid)
            except TimeoutError:
                pass
            if "trust" in text(pid).lower():
                a("focus", str(pid)); time.sleep(0.3); run.write(b"\r"); time.sleep(3)
        wait(lambda: all("\u276f" in text(p) for p in (1, 2)), 60, "both prompts")
        lay = L(); panes = {p["id"]: p for p in lay["tabs"][0]["panes"]}
        print("layout", [(p["id"], p["x"], p["y"], p["w"], p["h"], p["state"]) for p in panes.values()])

        # 1. click focuses pane 1 (left)
        p1 = panes[1]
        run.write(o.mouse(0, 1, p1["x"] + 5, p1["y"] + 5) + o.mouse(1, 1, p1["x"] + 5, p1["y"] + 5)); time.sleep(0.5)
        res["click focuses left"] = L()["focus"] == 1
        # 2. type + shift-enter + type in pane 1
        for ch in "alpha":
            run.write(o.key(20 + ord(ch) - 97, 0, ch))
        run.write(o.key(58, 1, "")); time.sleep(0.2)  # shift-enter
        for ch in "beta":
            run.write(o.key(20 + ord(ch) - 97, 0, ch))
        time.sleep(1.0)
        t1, t2 = text(1), text(2)
        res["shift-enter newline"] = ("alpha" in t1 and "beta" in t1 and
                                      any(l.rstrip().endswith("alpha") for l in t1.splitlines()))
        res["no leak into right"] = "alpha" not in t2 and "beta" not in t2
        # 3. click pane 2, paste three lines
        p2 = panes[2]
        run.write(o.mouse(0, 1, p2["x"] + 5, p2["y"] + 5) + o.mouse(1, 1, p2["x"] + 5, p2["y"] + 5)); time.sleep(0.5)
        res["click focuses right"] = L()["focus"] == 2
        run.write(o.paste("one-line\ntwo-line\nthree-line")); time.sleep(2.0)
        t2 = text(2)
        st2 = [p for p in L()["tabs"][0]["panes"] if p["id"] == 2][0]["state"]
        res["paste not submitted"] = st2 not in ("working",) and ("three-line" in t2 or "Pasted text" in t2)
        res["paste no leak into left"] = "one-line" not in text(1)
        res["_right_state_after_paste"] = st2
        # 4. wheel over the left pane while right is focused: right pane must not get it
        before1, before2 = text(1), text(2)
        a("send", "2", "")  # nothing
        run.write(o.mouse(0, 4, p1["x"] + 5, p1["y"] + 5) * 3); time.sleep(0.5)
        res["focus unchanged by wheel"] = L()["focus"] == 2
        res["right unchanged by wheel on left"] = text(2) == before2
        with open(os.path.join(TMP, "claude-split-screens.txt"), "w") as f:
            f.write("== outer screen ==\n" + run.text() + "\n== pane 1 ==\n" + text(1) + "\n== pane 2 ==\n" + text(2))
        # clean the prompts (ctrl-c twice clears Claude's input) so nothing is pending
        for pid in (2, 1):
            a("focus", str(pid)); time.sleep(0.2)
            run.write(o.key(20 + 2, 2, "c")); time.sleep(0.3)
        run.stop()
    finally:
        os.kill(dpid, 15)
    print(json.dumps(res, indent=1))


if __name__ == "__main__":
    main()
