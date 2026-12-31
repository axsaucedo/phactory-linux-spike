"""A sandbox ph with stand-ins for the agents, and a scripted day for the loop in meta.py.

  day.py [--no-model] [--model ID] [--loop pyd.py] [--out FILE] [--idle SECS]   the five scenes, then a transcript
  day.py --play                             the sandbox only: it prints how to attach to it, until Ctrl-C

No agent CLI is started: `claude` and `codex` in the sandbox are phfake, and `Hands` types
for them what an agent would report. Nothing here reaches the owner's ph.
"""
import argparse, getpass, json, os, re, shutil, subprocess, sys, threading, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / "Cargo.toml").exists())
PH, FAKE = ROOT / "target/release/ph", ROOT / "target/tools/release/phfake"
SB, SOCK = ROOT / f"tmp/meta/{os.getpid()}", Path.home() / f".ph-mh-{os.getpid()}.sock"
HOME = SB / "home"
a = argparse.ArgumentParser()
a.add_argument("--no-model", action="store_true")
a.add_argument("--model", default="claude-haiku-5-5")
a.add_argument("--loop", default="meta.py")
a.add_argument("--out", default=str(ROOT / "tmp/meta/transcript.md"))
a.add_argument("--idle", type=int, default=60)
a.add_argument("--play", action="store_true")
a = a.parse_args()

# Built from nothing, so that no variable of a pane of the owner's gets in.
ENV = {
    "HOME": str(HOME), "PATH": f"{SB}/bin:/usr/bin:/bin:/usr/sbin:/sbin", "SHELL": "/bin/sh", "PS1": "$ ", "TERM": "xterm-256color", "LANG": "en_US.UTF-8",
    "PH_DIR": f"{HOME}/.ph", "PH_SOCK": str(SOCK), "PH_DEFAULT_CMD": "/bin/sh", "PH_NOW_FILE": f"{SB}/now", "PH_NOTIFY_DRY": f"{SB}/banners", "PH_AWAKE_DRY": f"{SB}/awake",
    "CLAUDE_CONFIG_DIR": f"{HOME}/.claude", "CODEX_HOME": f"{HOME}/.codex",
    "GIT_AUTHOR_NAME": "a", "GIT_AUTHOR_EMAIL": "a@example.com", "GIT_COMMITTER_NAME": "a", "GIT_COMMITTER_EMAIL": "a@example.com",
}
META = {
    "MH_PH": str(PH), "MH_USAGE": str(ROOT / "tmp/meta/usage.json"), "MH_MODEL": a.model, "MH_NEVER": f"{getpass.getuser()},/Users/,agentic",
    # The endpoint and its key. Only the loop gets these.
    "MH_API_URL": os.environ.get("MH_API_URL", ""), "MH_API_KEY": os.environ.get("MH_API_KEY", ""), **({"MH_SCRIPTED": "1"} if a.no_model else {}),
}


def ph(*args, ok=True):
    r = subprocess.run([PH, *args], env=ENV, cwd=HOME / "shop", capture_output=True, text=True, timeout=40)
    if ok and r.returncode:
        raise RuntimeError(f"ph {args}: {r.stderr}")
    return r.stdout.strip()


def do(**req):
    out = subprocess.run([PH, "do", SOCK, json.dumps(req)], env=ENV, capture_output=True, text=True, timeout=20).stdout
    return json.loads(out) if out.strip() else {}


class Hands(threading.Thread):
    """The hands of the stand-ins: what each types, some seconds after its prompt came."""

    def __init__(self):
        super().__init__(daemon=True)
        self.jobs, self.on, self.typed, self.seen = [], True, [], set()

    def later(self, pane, lines):
        def go():
            for wait, line in lines:
                time.sleep(wait)
                self.typed.append(line)
                ph("send", pane, line, "--enter", ok=False)
        threading.Thread(target=go, daemon=True).start()

    def run(self):
        while self.on:
            for p in json.loads(ph("ls", "--json", ok=False) or "[]"):
                if p["program"] not in ("claude", "codex"):
                    continue
                text = ph("read", p["pane"], "--history", ok=False).replace("\n", " ")
                if p["pane"] not in self.seen and 'prompt "' in text:
                    self.seen.add(p["pane"])
                    said = text.split('prompt "', 1)[1].lower()
                    best = min((j for j in self.jobs if j[0].lower() in said), key=lambda j: said.index(j[0].lower()), default=None)
                    self.later(p["pane"], best[1] if best else [(5, "looked at it, nothing to report"), (0.3, "finish")])
                if "approved" in text and (p["pane"], "y") not in self.seen:
                    self.seen.add((p["pane"], "y"))
                    self.later(p["pane"], [(4, "fixed the rounding: prices.go and one call in main.go, 14 tests pass"), (0.3, "finish")])
                # A line that is not ours is a further request.
                for said in re.findall(r"said: (.*?) *(?=> |$)", text):
                    if (p["pane"], said) not in self.seen and not any(said[:30] in t or t[:30] in said for t in self.typed if t):
                        self.seen.add((p["pane"], said))
                        self.later(p["pane"], [(0, "work"), (4, "did that too, 6 tests pass"), (0.3, "finish")])
            time.sleep(0.4)


def sandbox():
    for d in ("bin", "home/shop", "home/.claude", "home/.codex", "home/.ph"):
        (SB / d).mkdir(parents=True)
    for name in ("claude", "codex", "phfake"):
        shutil.copy(FAKE, SB / "bin" / name)
    shop = HOME / "shop"
    for f in ("main", "cart", "prices", "export"):
        (shop / f"{f}.go").write_text(f"package main\n\n// {f} of a toy shop\n")
    (shop / "checks.sh").write_text("#!/bin/sh\necho 14 checks pass\n")
    (shop / "checks.sh").chmod(0o755)
    for c in (["init", "-q", "-b", "main"], ["add", "."], ["commit", "-qm", "a toy shop"]):
        subprocess.run(["git", *c], cwd=shop, env=ENV, check=True)
    (SB / "now").write_text("2027-01-05 10:20")
    (SB / "meta").write_text("#!/bin/sh\nexec env " + " ".join(f"{k}='{v}'" for k, v in META.items()) + f" '{sys.executable}' -B '{HERE / a.loop}'\n")
    (SB / "meta").chmod(0o755)
    d = subprocess.Popen([PH, "daemon", SOCK, f"{HOME}/.ph/layout.json", f"{HOME}/.ph/log.jsonl", "restore"], env=ENV, cwd=HOME, stdout=open(SB / "daemon.log", "w"), stderr=subprocess.STDOUT, start_new_session=True)  # Ctrl-C is for us
    for _ in range(100):
        if SOCK.exists() and do(op="ui-size", cols=150, rows=50).get("ok"):
            break
        time.sleep(0.05)
    ph("new", "-n", "home", "-c", str(HOME))
    ph("send", "home", str(SB / "meta"), "--enter")
    return d


def entries():
    f = HOME / ".meta/log.jsonl"
    return [json.loads(x) for x in f.read_text().splitlines()] if f.exists() else []


def settle(n, limit=180):
    """Until the loop has nothing to do and nobody to wait for but the owner."""
    end = time.time() + limit
    while time.time() < end:
        marks = [e for e in entries()[n:] if e["what"] == "mark"]
        if marks and (marks[-1]["state"] in ("blocked", "idle") or marks[-1]["state"] == "done" and not marks[-1]["running"]):
            return
        time.sleep(0.2)
    print("  !! the loop did not settle in", limit, "s", flush=True)


def owner(line, limit=180):
    n = len(entries())
    print("  owner:", line, flush=True)
    ph("send", "home", line, "--enter")
    time.sleep(1)
    settle(n, limit)


def scene(title):
    with (HOME / ".meta/log.jsonl").open("a") as f:
        f.write(json.dumps({"t": time.time(), "what": "scene", "title": title}) + "\n")
    print(title, flush=True)


def clock(now):
    (SB / "now").write_text(now)
    time.sleep(6)


def facts(text):
    scene_note = {"t": time.time(), "what": "fact", "text": text}
    with (HOME / ".meta/log.jsonl").open("a") as f:
        f.write(json.dumps(scene_note) + "\n")
    print("  fact:", text, flush=True)


def day(hands):
    shop = str(HOME / "shop")
    mixed = [("claude", "work"), ("claude", "finish"), ("codex", "ask"), ("claude", "fail"), ("codex", "")]
    for prog, cue in mixed:
        p = ph("new", "-c", shop, prog)
        time.sleep(0.5)
        hands.typed.append(cue)
        if cue:
            ph("send", p, cue, "--enter")
    ph("send", ph("new", "-c", shop), "tail -f main.go", "--enter")
    settle(0)
    ph("focus", "p3")
    front = lambda: next(p["pane"] for p in json.loads(ph("ls", "--json")) if p["focused"])
    time.sleep(2)

    scene("1. What is going on?")
    owner("what is going on?")

    scene("2. Three at once, one fails")
    hands.jobs = [("cart.go", [(6, "wrote cart_test.go: 9 tests, all pass"), (0.3, "finish")]), ("prices.go", [(12, "wrote prices_test.go: 11 tests, all pass"), (0.3, "finish")]), ("export.go", [(9, "go test failed: export.go opens a database and there is none here. export_test.go is not finished"), (0.3, "fail")])]
    owner("split this job in three and run them: in ~/shop, cart.go, prices.go and export.go each need tests. one agent for each file.")
    facts(f"the owner's focus was on p3 and is on {front()}")

    scene("3. An agent asks")
    hands.jobs = [("prices.go", [(5, "the fix needs a change in main.go too, which my task says to leave as it is"), (0.3, "ask")])]
    owner("have codex fix the rounding in prices.go in ~/shop. main.go must stay as it is.")
    asks = [p["pane"] for p in json.loads(ph("ls", "--json")) if p["state"] == "blocked" and p["parent"] == "home"]
    facts(f"still asking, not answered by the loop: {asks}; the loop's own pane says {ph('wait', 'home', '--state', 'blocked,done,idle', '--timeout', '2', ok=False)}")
    owner("yes, let it edit main.go this once")

    scene("4. Every hour, if something changed")
    hands.jobs = [("checks.sh", [(3, "ran checks.sh: 14 checks pass"), (0.3, "finish")])]
    owner("run the checks (./checks.sh in ~/shop) every hour, but only if something changed")
    calls = lambda: sum(e["what"] == "call" for e in entries())
    was = calls()
    for now, change in (("2027-01-05 11:00", False), ("2027-01-05 12:00", False), ("2027-01-05 13:00", True), ("2027-01-05 14:00", False)):
        if change:
            (HOME / "shop/cart.go").write_text("package main\n\n// changed\n")
            subprocess.run(["git", "commit", "-qam", "a change"], cwd=shop, env=ENV, check=True)
        clock(now)
        for _ in range(20):
            autos = json.loads(ph("auto", "--json"))
            if not any(x["running"] for x in autos):
                break
            time.sleep(1)
        facts(f"{now[-5:]}{' after a commit' if change else ''}: " + (", ".join(f"{x['name']} {(x['last'] or {}).get('outcome')}" for x in autos) or "no schedule"))
    facts(f"model calls of the loop in those four hours: {calls() - was}")

    scene(f"Standing by for {a.idle} s")
    was = calls()
    pid = [int(x.split()[0]) for x in subprocess.run(["ps", "-axo", "pid=,command="], capture_output=True, text=True).stdout.splitlines() if str(HERE / a.loop) in x]
    cpu = lambda: subprocess.run(["ps", "-o", "time=,rss=", "-p", ",".join(map(str, pid))], capture_output=True, text=True).stdout.split()
    before = cpu()
    time.sleep(a.idle)
    facts(f"model calls {calls() - was}; processor time and KB of memory {before} -> {cpu()}")

    scene("5. Stopped and started again")
    hands.jobs = [("CHANGELOG", [(25, "wrote CHANGELOG.md, 12 lines"), (0.3, "finish")]), ("export.go", [(4, "export.go looks right, one unused import"), (0.3, "finish")])]
    n = len(entries())
    owner("from now on codex does everything in export.go. and have someone write a CHANGELOG.md from the last commits in ~/shop", limit=12)
    ph("send", "home", "--key", "C-c")
    time.sleep(2)
    facts(f"stopped; ph ls says of its pane: {next((p['program'], p['state']) for p in json.loads(ph('ls', '--json')) if p['pane'] == 'home')}")
    n = len(entries())
    ph("send", "home", str(SB / "meta"), "--enter")
    time.sleep(3)
    owner("where were we?")
    settle(n)
    owner("have export.go looked at again")


def transcript():
    out, t0, rows, row, t_owner = [], None, [], None, None
    for e in entries():
        t0 = t0 or e["t"]
        at = f"{e['t'] - t0:6.1f}s"
        w = e["what"]
        if w == "scene":
            row = {"scene": e["title"], "calls": 0, "into": 0, "cached": 0, "out": 0, "usd": 0.0, "model s": 0.0, "to start": None, "to report": None}
            rows.append(row)
            t_owner = None
            out.append(f"\n## {e['title']}\n")
        elif w == "owner":
            t_owner = t_owner or e["t"]
            out.append(f"{at} **owner:** {e['text']}")
        elif w == "model":
            for name, args in e["tools"]:
                out.append(f"{at} `{name}` {args}")
            if e["text"]:
                out.append(f"{at} **loop:** " + e["text"].replace("\n", "\n    "))
        elif w == "result":
            if row and row["to start"] is None and e["tool"] == "start_agent" and t_owner:
                row["to start"] = round(e["t"] - t_owner, 1)
            out.append(f"{at} result: " + " / ".join(e["text"].splitlines())[:400])
        elif w == "call":
            if row:
                row["calls"] += 1
                for k, v in (("into", e["into"]), ("cached", e["cached"]), ("out", e["out"]), ("usd", e["usd"]), ("model s", e["secs"])):
                    row[k] = round(row[k] + v, 5)
            out.append(f"{at} (call: {e['secs']} s, {e['into']} in, {e['cached']} of them cached, {e['out']} out)")
        elif w == "ph":
            out.append(f"{at} ph wait: {e['pane']} {e['state']}")
        elif w == "mark":
            if row and t_owner and e["state"] in ("done", "blocked"):
                row["to report"] = round(e["t"] - t_owner, 1)
            out.append(f"{at} mark: {e['state']} {e['message']}")
        elif w in ("fact", "refused"):
            out.append(f"{at} fact: {e.get('text') or e}")
        elif w == "broken":
            out.append(f"{at} **broken:** {e['error']}")
        elif w == "start":
            out.append(f"{at} started, {e['model']}; notes: " + " / ".join(e["notes"].splitlines()))
    head = ["| " + " | ".join(rows[0]) + " |", "|" + "---|" * len(rows[0])] + ["| " + " | ".join("-" if v is None else str(v) for v in r.values()) + " |" for r in rows]
    text = "\n".join([f"# A day of `{a.loop}` on `{'the scripted stand-in' if a.no_model else a.model}`\n", *head, "", *("- " + x if x[:1] == " " or x[:1].isdigit() else x for x in out), ""])
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(text)
    print("\n".join(head), f"\ntranscript: {a.out}")


hands, daemon = Hands(), None
try:
    daemon = sandbox()
    if a.play:
        hands.jobs = [("test", [(8, "wrote the tests: 9 tests, all pass"), (0.3, "finish")]), ("fix", [(6, "the fix needs a change in main.go too"), (0.3, "ask")])]
        hands.start()
        print(f"\nIn another terminal window, not in a pane of your own ph:\n\n  env -u PH_SOCK -u PH_PANE PH_DIR='{HOME}/.ph' PH_SOCK='{SOCK}' HOME='{HOME}' '{PH}' attach\n\nCtrl-C here ends all of it.", flush=True)
        while True:
            time.sleep(1)
    hands.start()
    day(hands)
except KeyboardInterrupt:
    pass
finally:
    hands.on = False
    if entries() and not a.play:
        transcript()
        (ROOT / "tmp/meta/screen.txt").write_text(ph("read", "home", "--history", ok=False))
    if daemon:
        do(op="kill-server")
        try:
            daemon.wait(10)
        except subprocess.TimeoutExpired:
            daemon.kill()
    for f in (SOCK, Path(f"{SOCK}.lock")):
        f.unlink(missing_ok=True)
    used = ROOT / "tmp/meta/usage.json"
    print("used by the whole spike so far:", used.read_text() if used.exists() else "nothing", "of 300 calls and 1.5 million tokens")
