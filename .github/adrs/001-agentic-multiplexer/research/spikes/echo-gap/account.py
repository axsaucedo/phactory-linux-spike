#!/usr/bin/env python3
"""Splits every key of a trace (echo -T ... -o FILE) into the steps of its trip.

account.py FILE [--one NAME]    medians and quartiles; --one prints the calls of
                                the key at the first quartile instead.
A key whose calls came in another order than usual is left out and counted.
"""
import collections, sys

runs, cur = [], None
for line in open(sys.argv[1]):
    p = line.rstrip("\n").split("\t")
    if p[0] == "K":
        cur = (p[1], float(p[3]), [])
        runs.append(cur)
    else:
        t0, t1, role, tid, call, fd, ret = float(p[1]), float(p[2]), p[3], p[4], p[5], int(p[6]), int(p[7])
        cur[2].append((t0, t1, role, tid, call, fd, ret))

def one(calls, role, names, after, ok=lambda e: True):
    """The first call that ended after `after`."""
    for e in sorted(calls, key=lambda e: e[1]):
        if e[1] > after and e[2] == role and e[4] in names and ok(e):
            return e
    raise LookupError

def ph(total, c):
    s = []
    def step(name, t):
        s.append((name, t - step.at)); step.at = t
    step.at = 0
    a = one(c, "c", ["poll"], 0); step("client wakes up (key was written to its terminal)", a[1])
    b = one(c, "c", ["send", "write"], a[1]); step("client reads the key and sends it", b[1])
    r = one(c, "d", ["recv", "read", "poll"], b[0], lambda e: e[0] < b[1]); step("daemon's connection thread wakes up", r[1])
    g = one(c, "d", ["write"], r[1])
    core = g[3]
    sem = [e for e in c if e[3] == core and e[4].startswith("dispatch_s") and r[1] < e[1] < g[1]]
    if sem and r[3] != core:
        d = one(c, "d", ["dispatch_s"], r[1], lambda e: e[3] == r[3]); step("connection thread reads the frame, tells the core", d[1])
        step("core wakes up", max(sem[0][1], d[1]))
    step("core decodes the key", one(c, "d", ["poll", "write"], step.at, lambda e: e[3] == core)[0])
    step("core writes the key to the pane's pty", g[1])
    o = one(c, "d", ["read"], g[1] - 1); 
    if o[3] != core:
        step("pane's reader thread wakes up", o[1])
        d = one(c, "d", ["dispatch_s"], o[1], lambda e: e[3] == o[3])
        w = one(c, "d", ["dispatch_s"], d[0], lambda e: e[3] == core)
        step("reader tells the core, core wakes up", max(w[1], d[1]))
    else:
        step("core reads the echo", o[1])
    n = one(c, "d", ["send"], step.at, lambda e: e[6] > 0)
    step("core makes the frame", one(c, "d", ["poll", "send"], step.at, lambda e: e[3] == core and e[5] == n[5])[0])
    step("core sends the frame", n[1])
    k = one(c, "c", ["poll"], n[0]); step("client wakes up", k[1])
    w = one(c, "c", ["write"], k[1]); step("client reads the frame and writes it to its terminal", w[1])
    step("terminal wakes up", total)
    return s

def tmux(total, c):
    s = []
    def step(name, t):
        s.append((name, t - step.at)); step.at = t
    step.at = 0
    a = one(c, "d", ["select_x"], 0); step("server wakes up (key was written to its terminal)", a[1])
    r = one(c, "d", ["readv"], a[1]); step("server reads the key", r[1])
    g = one(c, "d", ["writev"], r[1]); step("server decodes the key, one select", g[0])
    step("server writes the key to the pane's pty", g[1])
    o = one(c, "d", ["readv"], g[1]); step("server reads the echo (one select, does not sleep)", o[1])
    w = one(c, "d", ["writev"], o[1]); step("server makes the drawing, one select", w[0])
    step("server writes it to the terminal", w[1])
    step("terminal wakes up", total)
    return s

if "--one" in sys.argv:
    who = sys.argv[sys.argv.index("--one") + 1]
    r = sorted((x for x in runs if x[0] == who), key=lambda x: x[1])
    x = r[len(r) // 4]
    print(who, x[1])
    for e in sorted(x[2], key=lambda e: e[1]):
        if e[0] < x[1] + 100:
            print("  %8.1f %8.1f %s %s %-10s fd%d =%d" % e)
    sys.exit()

for who in dict.fromkeys(r[0] for r in runs):
    steps, totals, odd = collections.OrderedDict(), [], 0
    for _, total, calls in (r for r in runs if r[0] == who):
        try:
            s = (tmux if who.startswith("tmux") else ph)(total, calls)
        except LookupError:
            odd += 1
            continue
        if min(t for _, t in s) < -1:
            odd += 1
            continue
        totals.append(total)
        for n, t in s:
            steps.setdefault(n, []).append(t)
    q = lambda v, p: sorted(v)[round((len(v) - 1) * p)]
    print(f"\n{who}: {len(totals)} keys, {odd} left out")
    print(f"{'':58} {'p25':>6} {'p50':>6} {'p75':>6}   us")
    for n, v in steps.items():
        print(f"{n:58} {q(v,.25):6.0f} {q(v,.5):6.0f} {q(v,.75):6.0f}")
    print(f"{'the whole trip':58} {q(totals,.25):6.0f} {q(totals,.5):6.0f} {q(totals,.75):6.0f}")
