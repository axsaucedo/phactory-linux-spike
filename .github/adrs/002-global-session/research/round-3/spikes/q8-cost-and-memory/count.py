"""What each turn cost, from the records that Claude Code itself keeps of the trial sessions, and a day made from it.
python3 count.py. Reads only the sessions of tmp/q8. List prices of 2026-12-26, dollars for a million tokens."""
import json, re
from pathlib import Path
import world

HERE = Path(__file__).resolve().parent
TMP = HERE.parents[6] / "tmp/q8"
# input, written for an hour, written for 5 minutes, read from the cache, output
PRICE = {"sonnet": (2, 4, 2.5, .10, 10), "opus": (4, 8, 5, .20, 20), "haiku": (.10, .20, .125, .01, .50), "fable": (8, 16, 10, .20, 40)}

def usd(model, i, w1, w5, r, o):
    p = PRICE[model]
    return (i * p[0] + w1 * p[1] + w5 * p[2] + r * p[3] + o * p[4]) / 1e6

def record(session):
    return next(Path.home().glob(f".claude/projects/*r3-q8*/{session}.jsonl"))

def turns(path):
    out, seen = [], {}
    for l in path.read_text().splitlines():
        v = json.loads(l)
        m = v.get("message") or {}
        c = m.get("content")
        if v.get("type") == "user" and not v.get("isMeta") and (isinstance(c, str) or any(b.get("type") == "text" for b in c)):
            out.append({"requests": 0, "input": 0, "w1": 0, "w5": 0, "read": 0, "output": 0, "context": 0, "tools": [], "said": (c if isinstance(c, str) else c[0]["text"])[:60].replace("\n", " ")})
        elif v.get("type") == "assistant" and out and m.get("model") != "<synthetic>":
            t = out[-1]
            t["tools"] += [f"{b['name']} {Path(b['input'].get('file_path', '')).name}" for b in c if b.get("type") == "tool_use"]
            if m["id"] in seen:
                continue
            seen[m["id"]] = 1
            u = m["usage"]
            w5 = (u.get("cache_creation") or {}).get("ephemeral_5m_input_tokens", 0)
            t["requests"] += 1
            t["input"] += u["input_tokens"]; t["w5"] += w5; t["w1"] += u["cache_creation_input_tokens"] - w5
            t["read"] += u["cache_read_input_tokens"]; t["output"] += u["output_tokens"]
            t["context"] = u["input_tokens"] + u["cache_creation_input_tokens"] + u["cache_read_input_tokens"]
    return out

if __name__ == "__main__":
    ids = json.loads((TMP / "ids.json").read_text())
    ids["after"] = json.loads((TMP / "runs/day-compact.json").read_text())["session_id"]
    for name, sid in ids.items():
        model = name if name in ("opus", "haiku") else "sonnet"
        print(f"\n{name} ({model})\n turn requests context  written    read  output     usd  tools")
        for n, t in enumerate(turns(record(sid)), 1):
            print(f"{n:5} {t['requests']:8} {t['context']:7} {t['w1'] + t['w5']:8} {t['read']:7} {t['output']:7} {usd(model, t['input'], t['w1'], t['w5'], t['read'], t['output']):7.4f}  {', '.join(t['tools'])}")
    print("\nThe calls, from what each said of itself:")
    before = {}
    for l in (HERE / "calls.jsonl").read_text().splitlines():
        c = json.loads(l)
        print(f"{c['step']:15} written {c['cache_write'] or 0:6} read {c['cache_read'] or 0:7} out {c['output'] or 0:5} total so far {c['usd']:.4f}")
    text = [json.loads(l) for l in record(ids["after"]).read_text().splitlines()]
    summary = next(v["message"]["content"] for v in text if v.get("isCompactSummary"))
    summary = summary if isinstance(summary, str) else summary[0]["text"]
    print(f"\nThe summary: {len(summary)} letters. Facts whose words stand in it:", [n for n, _, pats in world.FACTS if all(re.search(p, summary, re.I) for p in pats)])
    (TMP / "summary.md").write_text(summary)
    notes = "\n".join(p.read_text() for p in sorted((TMP / "notes").rglob("*.md")))
    print("Facts whose words stand in the notes files:", [n for n, _, pats in world.FACTS if all(re.search(p, notes, re.I) for p in pats)])
