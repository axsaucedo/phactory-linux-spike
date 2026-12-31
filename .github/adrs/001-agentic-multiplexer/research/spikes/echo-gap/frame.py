#!/usr/bin/env python3
"""Where the core's time goes between the echo and its frame, from a trace of a
build with patches/marks.patch: medians of the time from each mark to the next."""
import sys
NAMES = {9: "loop: when is something due", 10: "batch taken", 11: "output handled", 12: "timers done", 20: "before the library reads the output", 21: "library has read it",
         30: "frame begins", 31: "changed rows read", 40: "tab bar and views made", 41: "panes drawn into the grid", 32: "status line, whole grid", 33: "compared with the last frame"}
keys, cur = [], None
for line in open(sys.argv[1]):
    p = line.rstrip("\n").split("\t")
    if p[0] == "K":
        cur = []; keys.append(cur)
    else:
        cur.append((float(p[1]), float(p[2]), p[5], int(p[6]), int(p[7]), p[5]))
steps = {}
for c in keys:
    send = [e for e in c if e[2] == "send" and e[4] > 100]
    marks = sorted((e for e in c if e[2] == "ioctl" and e[3] < -8), key=lambda e: e[0])
    if not send: continue
    marks = [m for m in marks if m[0] < send[0][0]]
    start = [i for i, m in enumerate(marks) if m[3] == -20]
    if not start: continue
    seq = marks[max(start[-1] - 1, 0):]
    for a, b in zip(seq, seq[1:] + [(send[0][0],) * 2 + ("", 0, 0, "")]):
        steps.setdefault((NAMES[-a[3]], NAMES.get(-b[3], "frame at the socket")), []).append(b[0] - a[0])
for (a, b), v in steps.items():
    if len(v) > len(keys) / 2:
        v.sort(); print(f"{v[len(v)//2]:6.1f} us  {a} -> {b}")
