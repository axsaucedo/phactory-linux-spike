"""python3 bg-rows.py UNDER OUT: Claude's background sessions under a folder, as the lines that ph's plugin `detached` reads.
The state is from `claude agents --json --all`, the words of a question from jobs/ID/state.json, which is an internal file of Claude Code."""
import json, os, subprocess, sys
under, out = sys.argv[1:]
home = os.path.expanduser("~/.claude")
rows = []
for a in json.loads(subprocess.run(["claude", "agents", "--json", "--all"], capture_output=True, text=True, timeout=20).stdout):
    if a["kind"] != "background" or not a["cwd"].startswith(under): continue
    try: job = json.load(open(f"{home}/jobs/{a['id']}/state.json"))
    except OSError: job = {}
    state = {"working": "working", "blocked": "blocked", "done": "done", "failed": "error"}.get(a.get("state"), "unknown")
    words = job.get("needs") if state == "blocked" else (job.get("output") or {}).get("result") or job.get("detail")
    rows.append({"key": a["id"], "name": a["name"], "project": a["cwd"], "state": state, "kind": "question" if state == "blocked" else "", "words": words or "",
                 "config": home, "open": [os.path.expanduser("~/.local/bin/claude"), "attach", a["id"]]})
with open(out + ".new", "w") as f: f.writelines(json.dumps(r) + "\n" for r in rows)
os.replace(out + ".new", out)
