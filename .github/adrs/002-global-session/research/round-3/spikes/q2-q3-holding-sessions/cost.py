"""python3 cost.py: requests, tokens and list prices of every session of this trial, from the records that Claude Code keeps."""
import glob, json, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "q8-cost-and-memory"))
import count
print("session  folder                     prompts requests   first  context  written     read  output     usd")
for f in sorted(glob.glob(str(Path.home() / ".claude/projects/*r3-q2-tmp-q2-work-*/*.jsonl")), key=lambda f: Path(f).stat().st_birthtime):
    t = [x for x in count.turns(Path(f)) if x["requests"]]
    if not t: continue
    first = next(u["input_tokens"] + u["cache_creation_input_tokens"] + u["cache_read_input_tokens"] for l in open(f) for u in [(json.loads(l).get("message") or {}).get("usage")] if u)
    s = {k: sum(x[k] for x in t) for k in ("requests", "input", "w1", "w5", "read", "output")}
    print(Path(f).stem[:8], f"{Path(f).parent.name.split('-q2-work-')[1][:26]:26} {len(t):7} {s['requests']:8} {first:7} {t[-1]['context']:8} {s['w1'] + s['w5']:8} {s['read']:8} {s['output']:7} {count.usd('sonnet', s['input'], s['w1'], s['w5'], s['read'], s['output']):7.3f}")
