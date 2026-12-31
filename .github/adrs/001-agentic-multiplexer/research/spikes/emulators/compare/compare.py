"""Compare every engine's dumps with tmux's (and the live pane), per recording and checkpoint.

Usage: compare.py <outbase> [--detail rec engine]
Counts: rows whose text differs, characters that differ within those rows (position by position),
attribute cells that differ, cursor mismatches. Prints a markdown table.
"""
import json, os, sys

ENGINES = ["ghostty", "alacritty", "wezterm", "vterm", "avt", "vt100"]
RECS = ["shell", "nvim", "htop", "claude", "codex"]


def load(base, e, r):
    d = os.path.join(base, e, r)
    ks = sorted(int(f[:-5]) for f in os.listdir(d) if f[0].isdigit())
    return [json.load(open(os.path.join(d, f"{k}.json"))) for k in ks]


def diff(A, B):
    rows = chars = attrs = 0
    for x, y in zip(A["lines"], B["lines"]):
        if x != y:
            rows += 1
            n = max(len(x), len(y))
            chars += sum(1 for a, b in zip(x.ljust(n), y.ljust(n)) if a != b)
    for ra, rb in zip(A.get("attrs") or [], B.get("attrs") or []):
        attrs += sum(1 for a, b in zip(ra, rb) if a != b)
    return rows, chars, attrs, A["cursor"] != B["cursor"]


def main():
    base = sys.argv[1]
    if len(sys.argv) > 2 and sys.argv[2] == "--detail":
        r, e = sys.argv[3], sys.argv[4]
        T, E = load(base, "tmux", r), load(base, e, r)
        for k, (a, b) in enumerate(zip(T, E)):
            for i, (x, y) in enumerate(zip(a["lines"], b["lines"])):
                if x != y:
                    print(f"cp{k} row{i}\n  tmux: {x!r}\n  {e}: {y!r}")
            if a["cursor"] != b["cursor"]:
                print(f"cp{k} cursor tmux {a['cursor']} {e} {b['cursor']}")
        return
    print("| recording (checkpoints) | " + " | ".join(ENGINES) + " |")
    print("|---|" + "---|" * len(ENGINES))
    for r in RECS:
        try:
            T = load(base, "tmux", r)
        except FileNotFoundError:
            continue
        cells = []
        for e in ENGINES:
            E = load(base, e, r)
            tot = [0, 0, 0, 0]
            for a, b in zip(T, E):
                for i, v in enumerate(diff(a, b)):
                    tot[i] += int(v)
            cells.append(f"{tot[0]} rows / {tot[1]} chars / {tot[2]} attr / {tot[3]} cur")
        print(f"| {r} ({len(T)}) | " + " | ".join(cells) + " |")


if __name__ == "__main__":
    main()
