#!/usr/bin/env python3
"""See it live: ./play.sh      Opens a Ghostty window of ours with the picture and fake agents in it.
Your own window, ph, config and pictures are not touched. The keys below work in the terminal you started it from."""
import sys, termios, tty, select
if not (sys.stdin.isatty() and sys.stdout.isatty()): sys.exit("play.py opens a window in front of you, so it only runs when you start it from a terminal.")
from stage import *
KEYS = """
  which one      3  the third iteration (it starts with this)      2  the second      1  the first      0  the picture as it is today
  its pieces     l  the level: medium, high, low, off              v  the breath on or off
  the factory    w  the next agent starts to work: light on a record, light runs faster, breath a little quicker (up to four times)
                 b  the pane below asks you something: warm light gathers there, one long breath      y  you answer
                 a  the same in another tab: the light comes down from the tab
                 f  one is done: a green wave, then a faint green stays at its tab
                 x  one fails: a red swell, then a dim red edge stays
                 s  you go and see them all: green and red leave
                 k  all of it at once
  how            p  one pane or three (one shows the whole picture)    m  motion on or off
                 t  come to rest when idle, as on battery: 5 s after your last key in the new window. Off at first, or the
                    breath would stop while you are here
                 q  close
Everything eases, so give each key two or three seconds. After a key of the first two rows the light needs a moment to load.
"""
LOOKS = {"3": ("the third iteration", {}), "2": ("the second iteration", dict(round=3, treat=3, eyes=1)), "1": ("the first iteration", dict(iter=1)), "0": ("the picture as it is", None)}
def main():
    print(__doc__ + "\nopening..."); d = daemon(); w = None; look, breath, motion, rest = "3", True, True, False; level = ["medium", "high", "low", "off"]; old = termios.tcgetattr(0)
    try:
        d.look("colours=always"); w = Window(d, LOOKS[look][1], front="WP_BACK" not in os.environ); time.sleep(0.5); scene(d); state = dict.fromkeys(("a", "b", "c", "t2", "t3", "t4"), "idle"); print(KEYS); tty.setcbreak(0)
        def say(want, word, new, of):
            p = next((p for p in of if state[p] in want), None)
            if p: d.say(p, word); state[p] = new; print(f"agent {p}: {new}")
            else: print("no agent is in a state for that: w starts one, y answers, s sees what is done or failed")
        def busy(p):
            if state[p] != "working": d.say(p, "work"); time.sleep(0.2); state[p] = "working"
        calm = ("idle", "done", "error")
        while w.alive():
            if not select.select([0], [], [], 1.0)[0]:
                if not rest: awake(d)       # his hands are in this terminal, so the other window would count as left alone
                continue
            c = sys.stdin.read(1)
            if c == "q": break
            elif c in LOOKS:
                look = c; name, k = LOOKS[look]; w.light = k is not None; w.change(**(k or {})); print(name)
                d.look(f"glow={'medium' if look == '3' or level[0] == 'off' else level[0]}")       # the first two have their level from there
            elif c == "l": level.append(level.pop(0)); d.look(f"wallpaper={level[0]}" + (f" glow={level[0]}" if look in "12" and level[0] != "off" else "")); print("level", level[0])
            elif c == "v": breath = not breath; d.look(f"breath={'on' if breath else 'off'}"); print("breath", "on" if breath else "off: what is in the air still goes")
            elif c == "w": say(calm, "work", "working", ("a", "b", "t2", "t4", "c", "t3"))
            elif c == "b": say(calm + ("working",), "ask", "blocked", ("c", "b", "a"))
            elif c == "a": say(calm + ("working",), "ask", "blocked", ("t3", "t4"))
            elif c == "y": say(("blocked",), "y", "working", ("c", "t3", "b", "a", "t4"))
            elif c in "fx":
                p = next((p for p in ("t2", "t4", "b", "c", "t3") if state[p] in ("idle", "working")), None)
                if p: busy(p); d.say(p, "finish" if c == "f" else "fail"); state[p] = "done" if c == "f" else "error"; print(f"agent {p}: {state[p]}")
                else: print("nobody is left for that: s sees what is done or failed")
            elif c == "s":
                for p in state:
                    if state[p] in ("done", "error"): d.do("focus", pane=p); time.sleep(0.8); state[p] = "idle" if state[p] == "done" else state[p]
                d.do("focus", pane="a"); print("seen")
            elif c == "k":
                for p in ("a", "b", "t2", "t4"): busy(p)
                d.say("c", "ask"); state["c"] = "blocked"; time.sleep(1.5); d.say("t2", "finish"); state["t2"] = "done"; time.sleep(1.5); d.say("t4", "fail"); state["t4"] = "error"; print("two work, one asks, one is done, one has failed")
            elif c == "m": motion = not motion; d.look(f"motion={'on' if motion else 'off'}"); print("motion", "on" if motion else "off")
            elif c == "t": rest = not rest; d.look(f"colours={'active' if rest else 'always'}"); print("it comes to rest when idle" if rest else "it goes on")
            elif c == "p": d.do("input", data="\x01z"); print("one pane or three")
    finally:
        termios.tcsetattr(0, termios.TCSADRAIN, old)
        if w: w.close()
        d.close(); print("closed")
if __name__ == "__main__": main()
