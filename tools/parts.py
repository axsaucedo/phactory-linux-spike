"""The names of the workflows of one part, with commas, as ONLY and the runner's --only take them. What is left out is said on stderr.
parts.py 2/8         one of 8 parts of equal length, the same on every system. All 8 and alone together are every workflow once
parts.py alone       those that judge a time
parts.py rest FOLDER every workflow that a run elsewhere has not shown green, so what still has to be played here. FOLDER is of that one
                     run and no other: run.json with the branch_commit that was played, and the results of each part in */test-quick.json"""
import json
import pathlib
import subprocess
import sys

root = pathlib.Path(__file__).resolve().parent.parent
linux = sys.platform.startswith("linux")
if len(sys.argv) != (3 if sys.argv[1:2] == ["rest"] else 2):
    sys.exit(__doc__)
part = sys.argv[1]
lines = [x.split() for x in (root / "tests/parts.txt").read_text().splitlines() if x and x[0] != "#"]
listed = {x[0]: x for x in lines}
names = sorted(f.stem for f in (root / "tests/workflows").glob("*.wf"))


def seconds(name):
    return float(listed[name][1]) if name in listed else 3.0


def word(name):
    return "".join(listed.get(name, [])[2:])


def say(what, those):
    if those:
        print(f"parts: {what}: {' '.join(those)}", file=sys.stderr)


say("no line in tests/parts.txt, counted as 3 s", [n for n in names if n not in listed])
say("a line without a workflow", [n for n in listed if n not in names])
alone = [n for n in names if word(n) == "alone"]
if part == "alone":
    mine = alone
elif part == "rest":
    run = pathlib.Path(sys.argv[2])

    def git(*words):
        return subprocess.run(["git", "-C", root, *words], capture_output=True, text=True, check=True).stdout.strip()

    # Green there says something about these files only if they are the same.
    played = json.loads((run / "run.json").read_text())["branch_commit"]
    if played != git("rev-parse", "HEAD"):
        sys.exit(f"parts: that run played {played}, and this folder is at another commit")
    if git("status", "--porcelain"):
        sys.exit("parts: this folder has changes that no commit has, so that run says nothing about it")
    files = sorted(run.glob("*/test-quick.json"))
    results = [r for f in files for r in json.loads(f.read_text())["results"]]
    # Only what says that it passed is green. The runner also names what it did not play this time, without ok.
    green = {r["name"] for r in results if r.get("ok") is True} - {r["name"] for r in results if r.get("ok") is False}
    print(f"parts: {len(files)} results read, {len(green)} workflows green there", file=sys.stderr)
    mine = [n for n in names if n not in green]
else:
    k, of = map(int, part.split("/"))
    if not 1 <= k <= of:
        sys.exit(f"parts: {part}: the first is 1/{of}")
    say("not in this part, they go by themselves: alone", alone)
    parts = [[0.0, []] for _ in range(of)]
    # The longest first, each to the part that has least so far. Those for a Mac come last, so the parts are as long without them,
    # and they are taken out only after the split, or two systems would not share the same parts.
    for n in sorted(set(names) - set(alone), key=lambda n: (word(n) == "mac", -seconds(n), n)):
        least = min(parts, key=lambda p: p[0])
        least[0] += seconds(n)
        least[1].append(n)
    mine = parts[k - 1][1]
if linux:
    say("not played here, only a Mac can check them", [n for n in mine if word(n) == "mac"])
    mine = [n for n in mine if word(n) != "mac"]
print(f"parts: {part}: {len(mine)} workflows, {sum(map(seconds, mine)):.0f} s added up", file=sys.stderr)
print(",".join(mine))
