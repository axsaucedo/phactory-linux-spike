"""python3 said.py SESSION [LETTERS]: what a session was told, said and called, from the record that Claude Code keeps."""
import glob, json, sys
from pathlib import Path
n = int(sys.argv[2]) if len(sys.argv) > 2 else 300
for f in glob.glob(str(Path.home() / f".claude/projects/*r3-q2*/{sys.argv[1]}*.jsonl")):
    for l in open(f):
        v = json.loads(l); c = (v.get("message") or {}).get("content"); at = v.get("timestamp", "")[11:19]
        if v.get("isMeta") or v.get("isSidechain") or not c: continue
        for b in [{"type": "text", "text": c}] if isinstance(c, str) else c:
            if b["type"] == "text": print(at, "TOLD" if v["type"] == "user" else "SAYS", b["text"][:n].replace("\n", " / "))
            elif b["type"] == "tool_use": print(at, "  CALL", b["name"], json.dumps(b["input"])[:n])
