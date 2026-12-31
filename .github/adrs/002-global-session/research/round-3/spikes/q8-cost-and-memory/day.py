"""One real run at a time: python3 day.py STEP. Steps are in PLAN. Each step is one `claude -p`.
Raw answers go to tmp/q8/runs/ of the worktree, one line each to calls.jsonl here. See README.md."""
import json, os, re, subprocess, sys, time, uuid
from pathlib import Path
import world

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[6]
# The second round (looker-*, long-*) has its own folder, its own record and its own limit of 18.
B = sys.argv[1].removeprefix("grade-").startswith(("looker-", "long-"))
TMP = ROOT / ("tmp/r3-q8b" if B else "tmp/q8")
LOCK = Path("tmp/r3/model.lock")
CALLS = HERE / ("calls-b.jsonl" if B else "calls.jsonl")
MOST = 18 if B else 20

BASE = (ROOT / "src/lead.md").read_text().replace("the lead", "the global session").replace("The lead", "The global session").replace("~/.ph/lead", ".")
TRIAL = """

# This trial

There is no ph here and no shell: the state comes with his words, screens are files in screens/. To say something to a session write a line `TELL name: text` in your answer. You may write only in this folder.
"""
MAP = """
# Where your notes are

Nothing of them is loaded. Open the one that a question needs, and write into them as above.

- `rules.md`: what he decided for good. `tasks.md`: what is open. `learned.md`: what went wrong.
- `projects/NAME.md`: what we know of birch, larch, cedar, maple, aspen, rowan: parts, limits, decisions.
"""

LOOKER = """
# Screens

You never open a file in screens/ yourself. You look at a screen through the helper `looker` (the Agent tool): name the sessions, up to 5 in one call, and it says how each stands.
"""
HELPER = """---
name: looker
description: Reads terminal screens of coding agents and says how each stands.
model: haiku
tools: Read
omitClaudeMd: true
---
You read terminal screens of coding agents, files screens/NAME.txt in this folder. For each session you are asked about, one line: name, needs the owner / finished / at work / stalled, and why, with the words on the screen that show it. Only what the screen shows.
"""

def folder(name):
    d = TMP / name
    if not d.exists():
        for sub in ("projects", "screens", "briefs", "days"):
            (d / sub).mkdir(parents=True)
        for f, text in [("rules.md", world.RULES), ("tasks.md", world.TASKS), ("learned.md", world.LEARNED)]:
            (d / f).write_text(text)
        for n, text in world.PROJECTS.items():
            (d / "projects" / f"{n}.md").write_text(text)
        for n, text in world.SCREENS.items():
            (d / "screens" / f"{n}.txt").write_text(text)
    return d

def standing(d, all_in):
    if not all_in:
        return BASE + TRIAL + MAP
    files = [d / "rules.md", d / "tasks.md", d / "learned.md", *sorted((d / "projects").glob("*.md"))]
    return BASE + TRIAL + "\n# Your notes, whole\n\nThey are files in this folder too. Change them there.\n" + "".join(f"\n## File {f.relative_to(d)}\n\n{f.read_text()}" for f in files)

def run(step, d, model, prompt, session=None, new=None, system=None, extra=()):
    done = [json.loads(l) for l in CALLS.read_text().splitlines()] if CALLS.exists() else []
    if len(done) >= MOST:
        sys.exit(f"{MOST} runs are used")
    if any(c["step"] == step for c in done):
        sys.exit(f"{step} has run already")
    settings = {"claudeMdExcludes": ["/**/CLAUDE.md", "/**/AGENTS.md", "/**/copilot-instructions.md"], "autoMemoryEnabled": False, "includeGitInstructions": False}
    cmd = ["claude", "-p", "--output-format", "json", "--model", model, "--setting-sources", "project", "--settings", json.dumps(settings),
           "--strict-mcp-config", *([] if step.startswith(("day-", "long-")) else ["--disable-slash-commands"]), "--permission-mode", "dontAsk", *extra]
    allowed = "Read,Glob,Grep,Edit(**),Write(**)" + (",Agent" if step.startswith("looker-") else "")
    cmd += ["--resume", session] if session else ["--session-id", new]
    if system:
        cmd += ["--append-system-prompt" if "--tools" not in extra else "--system-prompt", system]
    cmd += ["--allowedTools", allowed, "--", prompt] if "--tools" not in extra else ["--", prompt]
    env = {k: v for k, v in os.environ.items() if not k.startswith(("PH_", "CLAUDE_CODE_", "CLAUDECODE"))}
    env["CLAUDE_CODE_DISABLE_AUTO_MEMORY"] = "1"
    end = time.time() + 900
    while True:
        try:
            LOCK.mkdir()
            break
        except FileExistsError:
            if time.time() > end:
                sys.exit("the lock was held for 15 minutes")
            time.sleep(30)
    began = time.time()
    try:
        p = subprocess.run(cmd, cwd=d, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=400)
        out, err = p.stdout, p.stderr
    except subprocess.TimeoutExpired:
        out, err = "", "timeout"
    finally:
        LOCK.rmdir()
    (TMP / "runs").mkdir(exist_ok=True)
    (TMP / "runs" / f"{step}.json").write_text(out or err)
    try:
        v = json.loads(out)
    except ValueError:
        v = {"result": (out + err)[:300], "is_error": True}
    u = v.get("usage", {})
    line = {"step": step, "at": time.strftime("%H:%M:%S", time.gmtime(began)), "seconds": round(time.time() - began, 1), "model": model, "models": v.get("modelUsage"),
            "requests": v.get("num_turns"), "input": u.get("input_tokens"), "cache_write": u.get("cache_creation_input_tokens"), "write_1h": (u.get("cache_creation") or {}).get("ephemeral_1h_input_tokens"),
            "cache_read": u.get("cache_read_input_tokens"), "output": u.get("output_tokens"), "usd": v.get("total_cost_usd"), "error": v.get("is_error"), "system_bytes": len((system or "").encode())}
    with CALLS.open("a") as f:
        f.write(json.dumps(line) + "\n")
    print("\n=====", step)
    print(json.dumps({k: line[k] for k in line if k != "models"}), "\n---\n", v.get("result"), "\n---", v.get("permission_denials"))

    if line["error"] is not False:
        sys.exit("it failed")
    if B:
        time.sleep(10)  # leaves the lock free, for the other workers that ask for it every 30 s

def grade(text):
    rows = {int(m[1]): m[2] for m in re.finditer(r"^\s*\**(\d+)[.)]\**\s*(.+)$", text, re.M)}
    got = {n: all(re.search(p, rows.get(n, ""), re.I) for p in pats) and "not known" not in rows.get(n, "").lower() for n, _, pats in world.FACTS}
    for how in dict.fromkeys(h for _, h, _ in world.FACTS):
        ns = [n for n, h, _ in world.FACTS if h == how]
        print(f"{how}: {sum(got[n] for n in ns)} of {len(ns)}", "missing:", [n for n in ns if not got[n]])

def ids():
    f = TMP / "ids.json"
    if not f.exists():
        TMP.mkdir(parents=True, exist_ok=True)
        f.write_text(json.dumps({k: str(uuid.uuid4()) for k in ("notes", "whole", "opus", "fresh", "haiku", "looker", "long")}))
    return json.loads(f.read_text())

def main(step):
    i = ids()
    if step == "whole-5":
        return print("left out: its run went to the second try at the compaction")
    kind, _, n = step.partition("-")
    if kind in ("notes", "whole", "opus") and n.isdigit():
        d, t = folder(kind), int(n)
        extra = ("--system-prompt-snapshot", "off") if kind == "whole" and t > 3 else ()
        run(step, d, "opus" if kind == "opus" else "sonnet", world.TURNS[t - 1], i[kind] if t > 1 else None, i[kind], standing(d, kind == "whole"), extra)
    elif step == "notes-compact":
        run(step, folder("notes"), "sonnet", "/compact", i["notes"], None, standing(folder("notes"), False))
    elif step == "notes-ask":
        run(step, folder("notes"), "sonnet", world.ASK, i["notes"], None, standing(folder("notes"), False))
    elif step == "day-compact":
        # The same day without the 15 questions, whose answers would stand in the summary. The first try
        # had --disable-slash-commands, which takes /compact away too, and asked no model.
        old = next(Path.home().glob(f".claude/projects/*/{i['notes']}.jsonl")).read_text().splitlines()
        cut = next(k for k, l in enumerate(old) if "Answer these 15 questions" in l)
        (TMP / "day.jsonl").write_text("\n".join(old[:cut]) + "\n")
        run(step, folder("notes"), "sonnet", "/compact", str(TMP / "day.jsonl"), None, standing(folder("notes"), False), ("--fork-session",))
    elif step == "day-ask":
        run(step, folder("notes"), "sonnet", world.ASK, json.loads((TMP / "runs/day-compact.json").read_text())["session_id"], None, standing(folder("notes"), False), ("--no-chrome",))
    elif step == "fresh-ask":
        run(step, folder("notes"), "sonnet", world.ASK, None, i["fresh"], standing(folder("notes"), False))
    elif step == "haiku-screens":
        text = "\n".join(f"<screen session='{n}'>\n{world.SCREENS[n]}</screen>" for n in ("larch", "birch", "cedar"))
        run(step, folder("haiku"), "haiku", text + "\nFor each session one line: name, needs the owner / finished / at work / stalled, and why, with the words on the screen that show it.",
            None, i["haiku"], "You read terminal screens of coding agents and say how each stands. Only what the screen shows.", ("--tools", ""))
    elif kind == "looker":
        d, t = folder(kind), int(n)
        (d / ".claude/agents").mkdir(parents=True, exist_ok=True)
        (d / ".claude/agents/looker.md").write_text(HELPER)
        run(step, d, "opus", world.TURNS[t - 1], i[kind] if t > 1 else None, i[kind], standing(d, False) + LOOKER)
    elif kind == "long":
        # 12 turns with large screens, a compaction after turns 7 and 12, then the 15 questions. All facts are said by turn 7.
        d = folder(kind)
        if n in ("1", "8"):
            for name, text in world.large(n == "8").items():
                (d / "screens" / f"{name}.txt").write_text(text)
        prompt = "/compact" if n.startswith("compact") else world.ASK if n == "ask" else world.LONG[int(n) - 1]
        run(step, d, "sonnet", prompt, i[kind] if n != "1" else None, i[kind], standing(d, False))
    elif kind == "grade":
        v = json.loads((TMP / "runs" / f"{n}.json").read_text())
        grade(v["result"])

main(sys.argv[1])
