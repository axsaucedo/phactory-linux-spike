# run.py N: gives task N to a fresh agent that has only the page. Stops it after 40 turns or 20 minutes.
import json, os, signal, subprocess, sys, time
n = sys.argv[1]
W = ".github/worktrees/plugins"
T, S = f"{W}/tmp/trial/{n}", f"~/.ph-plug-t/{n}"
cfg = {"sandbox": {"enabled": True, "failIfUnavailable": True, "autoAllowBashIfSandboxed": True, "allowUnsandboxedCommands": False,
  "filesystem": {"allowWrite": [T, "/private/tmp"], "denyRead": ["~/Programming", "~/.ph", "~/.config", "~/.claude"], "allowRead": [T]},
  "network": {"allowedDomains": [], "allowUnixSockets": [f"{S}/ph.sock", f"{T}/ph.sock"]}}}
env = {k: os.environ[k] for k in ("HOME", "USER", "LOGNAME", "TMPDIR") if k in os.environ}
env.update(PATH=f"{T}/bin:/usr/bin:/bin:/usr/sbin:/opt/homebrew/bin", LANG="en_US.UTF-8", TERM="xterm-256color", PH_DIR=f"{S}/ph", PH_SOCK=f"{S}/ph.sock",
  CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1", DISABLE_AUTOUPDATER="1")
task = open(f"{W}/tmp/trial/task-{n}.md").read()
cmd = ["~/.local/bin/claude", "-p", task, "--model", "claude-sonnet-5-6", "--safe-mode", "--restricted", "--strict-mcp-config", "--disable-slash-commands",
  "--tools", "Bash,Read,Write,Edit", "--allowedTools", f"Bash,Read(/{T}/**),Write(/{T}/**),Edit(/{T}/**)", "--permission-mode", "dontAsk", "--settings", json.dumps(cfg),
  "--no-session-persistence", "--output-format", "stream-json", "--verbose"]
p = subprocess.Popen(cmd, cwd=f"{T}/work", env=env, stdout=subprocess.PIPE, stderr=open(f"{T}/err.txt", "w"), stdin=subprocess.DEVNULL, text=True, start_new_session=True)
start, turns, seen, why = time.time(), 0, set(), "ended"
signal.signal(signal.SIGALRM, lambda *_: os.killpg(p.pid, signal.SIGTERM))
signal.alarm(20 * 60)
with open(f"{T}/log.jsonl", "w") as log:
    for line in p.stdout:
        log.write(line); log.flush()
        try: m = json.loads(line)
        except ValueError: continue
        if m.get("type") == "assistant" and m["message"]["id"] not in seen:
            seen.add(m["message"]["id"])
        if m.get("type") == "assistant":
            turns += sum(b.get("type") == "tool_use" for b in m["message"]["content"])
            if turns > 40:
                why = "stopped at 40 turns"; os.killpg(p.pid, signal.SIGTERM); break
        if m.get("type") == "result":
            open(f"{T}/result.json", "w").write(line)
p.wait()
if time.time() - start > 20 * 60 - 1: why = "stopped at 20 minutes"
print(json.dumps({"trial": n, "why": why, "tool_calls": turns, "model_turns": len(seen), "seconds": round(time.time() - start), "exit": p.returncode}))
