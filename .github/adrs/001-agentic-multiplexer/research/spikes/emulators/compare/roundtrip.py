"""Round-trip check: an engine's final screen vs the screen a fresh instance shows after eating the serialised bytes.
Usage: roundtrip.py <worktree>/tmp"""
import json, os, sys
sys.path.insert(0, os.path.dirname(__file__))
from compare import diff
T = sys.argv[1]
print("| engine | recording | serial bytes | rows differ | attr cells differ | cursor ok | history before -> after |")
print("|---|---|---|---|---|---|---|")
for e in ["ghostty", "vt100", "avt", "tmux"]:
    for r in ["shell", "nvim", "htop", "claude", "codex"]:
        d = f"{T}/rt/{e}/{r}"
        if not os.path.exists(f"{d}/rt.json"):
            continue
        last = max(int(f[:-5]) for f in os.listdir(f"{T}/out/{e}/{r}") if f[0].isdigit())
        A = json.load(open(f"{T}/out/{e}/{r}/{last}.json")); B = json.load(open(f"{d}/rt.json"))
        rows, chars, at, cur = diff(A, B)
        print(f"| {e} | {r} | {os.path.getsize(d + '/serial.bin')} | {rows} | {at} | {'no' if cur else 'yes'} | {A['history']} -> {B['history']} |")
