#!/usr/bin/env python3
"""Plant each seeded bug in a copy of the module and run the suites.

Usage: seed/run.py [bug-name ...]   (from the verification folder)
Writes one line per bug and suite to stdout and full output to
<worktree>/tmp/seed/<bug>.<suite>.out.
"""
import os, re, shutil, subprocess, sys, time

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WT = os.path.abspath(os.path.join(HERE, *[".."] * 6))
OUT = os.path.join(WT, "tmp", "seed")
SUITES = {"B": "^TestWorkflowsB$", "A": "^TestWorkflowsA$", "unit": "^TestUnit"}

def bugs():
    cur = None
    for line in open(os.path.join(HERE, "seed", "bugs.txt")).read().split("\n"):
        if line.startswith("#"):
            continue
        if line.startswith("== "):
            name, what = line[3:].split(": ", 1)
            cur = {"name": name, "what": what, "subs": []}
            yield cur
        elif "|||" in line or (cur and cur["subs"] and cur["subs"][-1][-1] is None):
            pass
    # second pass handled below

def parse():
    text = open(os.path.join(HERE, "seed", "bugs.txt")).read()
    out = []
    for block in text.split("\n== ")[1:]:
        head, body = block.split("\n", 1)
        name, what = head.split(": ", 1)
        subs = [s.split("|||") for s in re.split(r"\n(?=\w+\.go\|\|\|)", body.strip("\n"))]
        out.append({"name": name, "what": what, "subs": subs})
    return out

def plant(bug):
    d = os.path.join(OUT, bug["name"], "m")
    shutil.rmtree(os.path.dirname(d), ignore_errors=True)
    shutil.copytree(HERE, d, ignore=shutil.ignore_patterns("bin", "seed"))
    gm = os.path.join(d, "go.mod")
    s = open(gm).read().replace("../../../../../../tmp/clones/go-libghostty", os.path.join(WT, "tmp/clones/go-libghostty"))
    open(gm, "w").write(s)
    for f, old, new in bug["subs"]:
        p = os.path.join(d, f)
        src = open(p).read()
        n = src.count(old)
        if n != 1:
            sys.exit(f"{bug['name']}: {f}: pattern found {n} times")
        open(p, "w").write(src.replace(old, new))
    return d

def run(d, bug, suite):
    env = dict(os.environ, PKG_CONFIG_PATH=os.path.join(WT, "tmp/pkgconfig"))
    t = time.time()
    p = subprocess.run(["go", "test", "-count=1", "-timeout", "120s", "-run", SUITES[suite], "-v", "."], cwd=d, env=env,
                       capture_output=True, text=True)
    wall = time.time() - t
    out = p.stdout + p.stderr
    open(os.path.join(OUT, f"{bug['name']}.{suite}.out"), "w").write(out)
    if suite == "unit":
        failed = re.findall(r"--- FAIL: (TestUnit\w+)", out)
        total = len(re.findall(r"--- (?:PASS|FAIL): TestUnit", out))
        return failed, total, wall, None
    failed = re.findall(r"RESULT \S+ (\S+) .* ok=false", out) + re.findall(r'workflow "(\S+)" hung', out)
    total = len(re.findall(r"RESULT ", out))
    m = re.search(r"TOTAL \S+ .* ms=([\d.]+)", out)
    return sorted(set(failed)), total, wall, float(m.group(1)) if m else None

def main():
    want = sys.argv[1:]
    os.makedirs(OUT, exist_ok=True)
    for bug in parse():
        if want and bug["name"] not in want:
            continue
        d = plant(bug)
        for suite in SUITES:
            failed, total, wall, ms = run(d, bug, suite)
            print(f"{bug['name']:22} {suite:5} caught={'yes' if failed else 'NO ':3} by={','.join(failed) or '-'} "
                  f"of={total} wall_s={wall:.1f} run_ms={ms}", flush=True)

main()
