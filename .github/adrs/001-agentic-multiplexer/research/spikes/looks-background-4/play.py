#!/usr/bin/env python3
"""See it live: ./play.sh      Opens a Ghostty window of ours with fake agents in it. The keys below work in the
terminal you started it from."""
import sys, termios, tty, select
if not (sys.stdin.isatty() and sys.stdout.isatty()): sys.exit("play.py opens a window in front of you, so it only runs when you start it from a terminal.")
from window import *
KEYS = """
  which one    1 rise (it starts with this)   2 tide   3 strings   4 swell   5 aurora   6 contours   7 dots   0 none, as today
  how strong   l  medium, high, low
  behind it    g  the picture in WP_PICTURE, no picture, a loud one   o  the shaders in SHADERS on or off
  the agents   w  one more starts to work (up to four)
               b  the pane at the lower right asks you something      a  the same in another tab      y  you answer
               f  one is done      x  one fails      s  you go and see them, and come back
               e  the whole story by itself, 40 seconds
  how          m  motion on or off
               t  come to rest when idle, as on battery: 5 s after your last key in the new window
               q  close
"""
ORDER = dict(zip("1234567", "rise tide strings swell aurora contours dots".split())) | {"0": "off"}
def main():
    print(__doc__ + "\nopening..."); d = sc.Daemon(); w = None; old = termios.tcgetattr(0); level = ["medium", "high", "low"]; motion, rest = True, False
    try:
        d.look("colours=always ground=rise level=medium"); w = Window(d, front=True); time.sleep(0.5); scene(d); state = dict.fromkeys(("a", "b", "c", "t2", "t3", "t4"), "idle"); print(KEYS); tty.setcbreak(0)
        def say(want, word, new, of):
            p = next((p for p in of if state[p] in want), None)
            if p: d.say(p, word); state[p] = new; print(f"agent {p}: {new}")
            else: print("no agent is in a state for that: w starts one, y answers, s sees what is done or failed")
        def key(c):
            nonlocal motion, rest
            calm = ("idle", "done", "error")
            if c in ORDER: d.look(f"ground={ORDER[c]}"); print(ORDER[c])
            elif c == "l": level.append(level.pop(0)); d.look(f"level={level[0]}"); print("level", level[0])
            elif c == "g": w.change(ground=GROUNDS[(GROUNDS.index(w.ground) + 1) % 3]); print({"wall": "your wallpaper", "plain": "no picture", "busy": "a loud picture"}[w.ground])
            elif c == "o": w.change(yours=not w.yours); print("the other shaders", "on" if w.yours else "off")
            elif c == "w": say(calm, "work", "working", ("a", "b", "t2", "t4"))
            elif c == "b": say(calm + ("working",), "ask", "blocked", ("c", "b", "a"))
            elif c == "a": say(calm + ("working",), "ask", "blocked", ("t3", "t4"))
            elif c == "y": say(("blocked",), "y", "working", ("c", "t3", "b", "a", "t4"))
            elif c in "fx":
                p = next((p for want in ("working", "idle") for p in ("b", "c", "t2", "t4", "t3") if state[p] == want), None)
                if not p: print("nobody is left for that: s sees what is done or failed"); return
                if state[p] != "working": d.say(p, "work"); time.sleep(0.8)
                d.say(p, "finish" if c == "f" else "fail"); state[p] = "done" if c == "f" else "error"; print(f"agent {p}: {state[p]}")
            elif c == "s":
                for p in state:
                    if state[p] in ("done", "error"): d.do("focus", pane=p); time.sleep(0.8); state[p] = "idle" if state[p] == "done" else state[p]
                d.do("focus", pane="a"); print("seen. A failed one stays red until it works again: w")
            elif c == "e":
                for k, secs in ("w", 6), ("w", 0.5), ("w", 6), ("b", 7), ("y", 3), ("f", 6), ("x", 6), ("a", 6), ("s", 0): key(k); time.sleep(secs)
            elif c == "m": motion = not motion; d.look(f"motion={'on' if motion else 'off'}"); print("motion", "on" if motion else "off")
            elif c == "t": rest = not rest; d.look(f"colours={'active' if rest else 'always'}"); print("it comes to rest when idle" if rest else "it goes on")
        while w.alive():
            if select.select([0], [], [], 1.0)[0]:
                if (c := sys.stdin.read(1)) == "q": break
                key(c)
            elif not rest: awake(d)           # his hands are in this terminal, so the other window would count as left alone
    finally:
        termios.tcsetattr(0, termios.TCSADRAIN, old)
        if w: w.close()
        d.close(); print("closed")
if __name__ == "__main__": main()
