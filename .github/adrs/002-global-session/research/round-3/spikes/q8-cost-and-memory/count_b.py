"""The second round: python3 count_b.py. Every turn of looker and long, the 2 compactions, and which facts stand where. Reads records only."""
import glob, json, re
from pathlib import Path
import count, world

TMP = Path(__file__).resolve().parents[7] / "tmp/r3-q8b"
ids = json.loads((TMP / "ids.json").read_text())
calls = [json.loads(l) for l in (Path(__file__).parent / "calls-b.jsonl").read_text().splitlines()]
facts = lambda text: [n for n, _, pats in world.FACTS if all(re.search(p, text, re.I) for p in pats)]
for name, model in (("looker", "opus"), ("long", "sonnet")):
    path = next(Path.home().glob(f".claude/projects/*/{ids[name]}.jsonl"))
    print(f"\n{name}: requests, context at the end, written, read, output, usd")
    for t in count.turns(path):
        if t["requests"]:
            print(f"{t['requests']:3} {t['context']:7} {t['w1'] + t['w5']:7} {t['read']:8} {t['output']:6} {count.usd(model, t['input'], t['w1'], t['w5'], t['read'], t['output']):.3f}", ", ".join(t["tools"])[:110])
    n = 0
    for l in path.read_text().splitlines():
        v = json.loads(l)
        if v.get("subtype") == "compact_boundary": print("compaction:", v.get("compactMetadata"))
        if v.get("isCompactSummary"):
            n += 1; c = v["message"]["content"]; c = c if isinstance(c, str) else c[0]["text"]
            (TMP / f"summary-{n}.md").write_text(c); print(f"summary {n}: {len(c)} letters, facts whose words stand in it: {facts(c)}")
before = 0
print("\ncall, seconds, dollars of the call alone")
for c in calls:
    if c["step"].endswith("-1"): before = 0
    print(f"{c['step']:14} {c['seconds']:5} {c['usd'] - before:.3f}"); before = c["usd"]
notes = {str(p.relative_to(TMP / "long")): p.read_text() for p in sorted((TMP / "long").rglob("*.md"))}
print("facts in the notes files:", facts("\n".join(notes.values())), {k: len(v) for k, v in notes.items()})
