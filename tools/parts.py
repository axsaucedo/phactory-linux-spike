"""The names of the workflows of one part, with commas, as ONLY and the runner's --only take them: parts.py 2/8, or parts.py alone.
All parts and alone together are every workflow once. What is left out is said on stderr. tests/parts.txt has the seconds."""
import pathlib
import sys

root = pathlib.Path(__file__).resolve().parent.parent
part, linux = sys.argv[1], sys.platform.startswith("linux")
lines = [x.split() for x in (root / "tests/parts.txt").read_text().splitlines() if x and x[0] != "#"]
listed = {x[0]: x for x in lines}
names = sorted(f.stem for f in (root / "tests/workflows").glob("*.wf"))


def seconds(name):
    said = listed[name][2 if linux else 1] if name in listed else "-"
    return 3.0 if said == "-" else float(said)


def word(name):
    return "".join(listed.get(name, [])[3:])


def say(what, those):
    if those:
        print(f"parts: {what}: {' '.join(those)}", file=sys.stderr)


say("not played, only a Mac can check them", [n for n in names if linux and word(n) == "mac"])
say("no line in tests/parts.txt, counted as 3 s", [n for n in names if n not in listed])
say("a line without a workflow", [n for n in listed if n not in names])
names = [n for n in names if not (linux and word(n) == "mac")]
alone = [n for n in names if word(n) == "alone"]
if part == "alone":
    mine = alone
else:
    k, of = map(int, part.split("/"))
    if not 1 <= k <= of:
        sys.exit(f"parts: {part}: the first is 1/{of}")
    say("not in this part, play them with nothing beside: alone", alone)
    parts = [[0.0, []] for _ in range(of)]
    # The longest first, each to the part that has least so far.
    for n in sorted(set(names) - set(alone), key=lambda n: (-seconds(n), n)):
        least = min(parts, key=lambda p: p[0])
        least[0] += seconds(n)
        least[1].append(n)
    mine = parts[k - 1][1]
    if not mine:
        sys.exit(f"parts: {part} is empty")
print(f"parts: {part}: {len(mine)} workflows, {sum(map(seconds, mine)):.0f} s added up", file=sys.stderr)
print(",".join(mine))
