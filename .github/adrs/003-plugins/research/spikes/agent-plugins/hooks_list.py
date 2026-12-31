#!/usr/bin/env python3
"""Ask 'codex app-server' for its hooks and their trust, with no model call.
usage: hooks_list.py CODEX CWD [trust]   ('trust' accepts every hook as it is now, as /hooks does)"""
import json, subprocess, sys
p = subprocess.Popen([sys.argv[1], "app-server"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
n = 0
def call(method, params):
    global n
    n += 1
    p.stdin.write(json.dumps({"id": n, "method": method, "params": params}) + "\n"); p.stdin.flush()
    for line in p.stdout:
        m = json.loads(line)
        if m.get("id") == n: return m.get("result", m)
call("initialize", {"clientInfo": {"name": "spike", "version": "0"}})
p.stdin.write('{"method":"initialized"}\n')
def show():
    e = call("hooks/list", {"cwds": [sys.argv[2]]})["data"][0]
    for h in e["hooks"]: print(h["trustStatus"], h["currentHash"], h["key"], h.get("command"), sep="\n  ")
    for k in ("warnings", "errors"):
        if e[k]: print(k, e[k])
    return e["hooks"]
hooks = show()
if sys.argv[3:] == ["trust"]:
    r = call("config/batchWrite", {"edits": [{"keyPath": "hooks.state", "mergeStrategy": "upsert", "value": {h["key"]: {"trusted_hash": h["currentHash"]} for h in hooks}}], "reloadUserConfig": True})
    print("write:", json.dumps(r)[:300]); show()
p.stdin.close(); p.terminate(); p.wait(10)
