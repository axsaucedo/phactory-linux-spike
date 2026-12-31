"""Try both readings of the document (apply.py) on a recovery of many sessions, in a ph of its own with fake agents.

    python3 try.py        from the top of the repository, after make build tools
"""
import json
import os
import signal
import subprocess
import sys
import time

HERE, TOP = os.path.dirname(os.path.abspath(__file__)), os.getcwd()
DIR, SOCKS = f"{TOP}/tmp/drive-spike-{os.getpid()}", os.path.expanduser(f"~/.ph-drive-{os.getpid()}")
os.makedirs(DIR)
os.makedirs(SOCKS)
FAKE, PH, SOCK = f"{TOP}/target/tools/release/phfake", f"{TOP}/target/release/ph", f"{SOCKS}/s"
env = {k: v for k, v in os.environ.items() if not k.startswith(("PH_", "TMUX", "CLAUDE"))}
env |= {"PH_DIR": DIR, "PH_SOCK": SOCK, "PH_BIN": PH, "PH_STORES": DIR, "CLAUDE_CONFIG_DIR": f"{DIR}/claude", "PH_NOTIFY_DRY": f"{DIR}/banners", "HISTFILE": "/dev/null"}
env |= {"PH_DEFAULT_CMD": f"{FAKE} sh", "PH_CAFFEINATE": f"{DIR}/bin/caffeinate", "PATH": f"{DIR}/bin:{env['PATH']}"}
os.makedirs(f"{DIR}/bin")
for n in ["claude-real/claude", "caffeinate"]:
    os.makedirs(os.path.dirname(f"{DIR}/bin/{n}"), exist_ok=True)
    os.link(FAKE, f"{DIR}/bin/{n}")
with open(f"{DIR}/bin/claude", "w") as f:
    f.write(f"#!/bin/sh\nsleep 0.3\nexec '{DIR}/bin/claude-real/claude' \"$@\"\n")
os.chmod(f"{DIR}/bin/claude", 0o755)

started = []


def daemon():
    log = open(f"{DIR}/daemon.log", "a")
    started.append(subprocess.Popen([PH, "daemon", SOCK, f"{DIR}/layout.json", f"{DIR}/log.jsonl", "restore"], env=env, cwd=DIR, stdin=subprocess.DEVNULL, stdout=log, stderr=log))
    for _ in range(500):
        if subprocess.run([PH, "ls"], env=env, capture_output=True).returncode == 0:
            return
        time.sleep(0.01)
    raise SystemExit("no daemon")


def stop():
    started[-1].send_signal(signal.SIGTERM)
    started[-1].wait(timeout=10)


def ph(*a):
    r = subprocess.run([PH, *a], env=env, capture_output=True, text=True, timeout=60)
    return r.stdout.strip() + r.stderr.strip()


def apply(*a):
    t = time.time()
    r = subprocess.run([sys.executable, f"{HERE}/apply.py", *a], env=env | {"PH_PANE": "home"}, capture_output=True, text=True, timeout=60)
    return (time.time() - t) * 1000, (r.stdout + r.stderr).strip().splitlines()


def tabs():
    seen = {}
    for p in json.loads(ph("ls", "--json")):
        seen.setdefault(p["tab"], [p["tab_name"]]).append(p["pane"])
    return " | ".join(f"{t[0]}: {' '.join(t[1:])}" for _, t in sorted(seen.items()))


def say(what, r=None):
    print(f"\n## {what}")
    if r:
        lines = r[1]
        print(f"{r[0]:.0f} ms, {len(lines)} lines: " + "; ".join(lines[:4]) + (" ..." if len(lines) > 4 else ""))
    print("   ", tabs())


def ids():
    s = [p["session"] for p in json.loads(ph("ls", "--json")) if p["session"]]
    return f"{len(s)} sessions, {len(s) - len(set(s))} open twice"


try:
    daemon()
    ph("new", "-n", "home")
    names = [f"s{i}" for i in range(1, 16)]
    for n in names:
        subprocess.run([FAKE, "transcript", "claude", f"id-{n}", f"{DIR}/work/{n}", "cli", "5m", "before"], env=env | {"STORE": f"{DIR}/claude"}, cwd=DIR, check=True)
    doc = {"tabs": [{"name": f"tab-{n}", "panes": [{"name": n, "folder": f"{DIR}/work/{n}", "about": f"about {n}", "session": f"id-{n}"}]} for n in names]}
    doc["tabs"][0]["panes"] += doc["tabs"].pop()["panes"]  # one tab has two
    file = f"{DIR}/window.json"
    json.dump(doc, open(file, "w"))

    say("A. dry run on an empty window", apply(file, "--dry-run"))
    say("A. the recovery of many sessions", apply(file))
    say("A. again at once, before the agents have started", apply(file))
    print("   ", ph("wait", *names, "--all", "--state", "idle", "--timeout", "20").count("idle"), "idle;", ids())
    say("A. again when all run", apply(file))
    ph("close", *names[5:])
    say("only some are left, and it is applied", apply(file))
    ph("wait", *names, "--all", "--state", "idle", "--timeout", "20")
    print("   ", ids())

    print("\n# The owner's hand, under A: he moves tab 3 to 9, names tab 5 'mine' and closes s8")
    hand = lambda: (ph("move-tab", "3", "9"), ph("rename-tab", "5", "mine"), ph("close", "s8"))
    hand()
    say("three seconds later")
    say("what a new apply would do", apply(file, "--dry-run"))
    say("and does", apply(file))

    print("\n# The same under B")
    keep = subprocess.Popen([sys.executable, "-u", f"{HERE}/apply.py", file, "--keep"], env=env | {"PH_PANE": "home"}, stdout=open(f"{DIR}/keep.out", "w"), stderr=subprocess.STDOUT)
    time.sleep(1.5)
    hand()
    say("right after")
    time.sleep(3)
    say("three seconds later")
    print("    it did:", "; ".join(open(f"{DIR}/keep.out").read().strip().splitlines()))
    keep.send_signal(signal.SIGTERM)
    keep.wait(timeout=10)

    hand()
    before = tabs()
    stop()
    daemon()
    print("\n# ph is stopped and started again, after the owner changed those three things")
    say("what ph itself brought back; as he had left it: " + str(tabs() == before))
    keep = subprocess.Popen([sys.executable, "-u", f"{HERE}/apply.py", file, "--dry-run"], env=env | {"PH_PANE": "home"}, stdout=subprocess.PIPE, text=True)
    print("    B would now do:", "; ".join(keep.communicate(timeout=20)[0].strip().splitlines()))
    ph("wait", *[n for n in names if n != "s8"], "--all", "--state", "idle", "--timeout", "20")
    print("   ", ids())
    # The document of what is open now is one that changes nothing.
    r = subprocess.run([sys.executable, f"{HERE}/apply.py", "--now"], env=env, capture_output=True, text=True, timeout=20)
    open(f"{DIR}/now.json", "w").write(r.stdout)
    say(f"the document of what is open, {len(r.stdout.splitlines())} lines, applied", apply(f"{DIR}/now.json"))
finally:
    if started and started[-1].poll() is None:
        stop()
    for f in os.listdir(SOCKS):
        os.unlink(f"{SOCKS}/{f}")
    os.rmdir(SOCKS)
