"""What ph does with a program of ours in a pane. Each line is a claim and what this build did.
Prints a table. A daemon of its own, stand-ins only. About 40 s."""
import json, os, shutil, subprocess, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / "Cargo.toml").exists())
PH, FAKE = str(ROOT / "target/release/ph"), ROOT / "target/tools/release/phfake"
SB, SOCK = ROOT / f"tmp/meta/checks-{os.getpid()}", Path.home() / f".ph-mh-{os.getpid()}.sock"
for d in ("bin", "home/.ph"):
    (SB / d).mkdir(parents=True)
for n in ("claude", "codex"):
    shutil.copy(FAKE, SB / "bin" / n)
ENV = {"HOME": f"{SB}/home", "PATH": f"{SB}/bin:/usr/bin:/bin:/usr/sbin:/sbin", "SHELL": "/bin/sh", "PS1": "$ ", "TERM": "xterm-256color", "LANG": "en_US.UTF-8", "PH_DIR": f"{SB}/home/.ph", "PH_SOCK": str(SOCK), "PH_DEFAULT_CMD": "/bin/sh", "PH_NOTIFY_DRY": f"{SB}/banners", "PH_AWAKE_DRY": f"{SB}/awake", "CLAUDE_CONFIG_DIR": f"{SB}/home/.claude", "CODEX_HOME": f"{SB}/home/.codex"}

# Reports a state, starts a child called claude for 3 s, and lives on.
(SB / "prog.py").write_text('''
import base64, subprocess, sys, time
def mark(s, text="busy"):
    sys.stdout.write("\\x1b]7501;state=" + s + ":msg=" + base64.b64encode(text.encode()).decode() + "\\x1b\\\\"); sys.stdout.flush()
how = sys.argv[1]
if how == "long": mark("working", "x" * int(sys.argv[2]))
elif how == "newline": mark("working", "a\\nb")
else:
    mark("working")
    print("up", flush=True)
    kw = {"same": {}, "own group": {"process_group": 0}, "own session": {"start_new_session": True}}.get(how)
    if kw is not None:
        time.sleep(1.5)
        c = subprocess.Popen(["claude", "hupless"], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, **kw)
        time.sleep(1.5); print("child up", c.poll(), flush=True); time.sleep(1.5); c.kill(); c.wait(); print("child gone", flush=True)
        if len(sys.argv) > 2: time.sleep(2.5); mark("working", "again")
time.sleep(60)
''')
PY = [sys.executable, "-B", str(SB / "prog.py")]


def ph(*a, **env):
    r = subprocess.run([PH, *a], env=ENV | env, capture_output=True, text=True, timeout=30)
    return r.returncode, r.stdout.strip(), r.stderr.strip()


def ls(pane):
    return next((p for p in json.loads(ph("ls", "--json")[1]) if p["pane"] == pane), None)


def front():
    return next(p["pane"] for p in json.loads(ph("ls", "--json")[1]) if p["focused"])


def daemon():
    d = subprocess.Popen([PH, "daemon", SOCK, f"{SB}/home/.ph/layout.json", f"{SB}/home/.ph/log.jsonl", "restore"], env=ENV, stdout=open(SB / "daemon.log", "a"), stderr=subprocess.STDOUT)
    for _ in range(100):
        if ph("do", str(SOCK), '{"op":"ui-size","cols":150,"rows":50}')[0] == 0:
            return d
        time.sleep(0.05)


def out(what, got):
    print(f"| {what} | {got} |", flush=True)


d = daemon()
try:
    print("| Asked | This build |\n|---|---|")
    ph("new", "-n", "home")
    ph("new", "-n", "a"); out("`ph new` without PH_PANE: the focus was on home, is on", front())
    ph("focus", "home"); ph("new", "-n", "b", PH_PANE="home"); out("with PH_PANE=home", front())
    ph("new", "-n", "c", PH_PANE="no-such-pane"); out("with PH_PANE=no-such-pane", front())
    p = ph("quick", "-c", str(SB), "count the words", PH_PANE="home")[1]; out("`ph quick` with PH_PANE=home", f"{front()}; its parent is {ls(p)['parent']}")
    p = ph("quick", "-c", str(SB), "count the words")[1]; out("`ph quick` without PH_PANE", f"{front()} (it opened {p})")
    ph("focus", "home")
    p = ph("new", "--", "sh", "-c", "echo broken; exit 3", PH_PANE="home")[1]; time.sleep(1)
    out("a program that exits with 3, in `ph ls --json`", json.dumps({k: v for k, v in (ls(p) or {}).items() if k in ("program", "state", "kind", "message", "shell")}) + ", and no field for the command. `ph wait`: " + str(ph("wait", p, "--timeout", "3")))
    p = ph("new", "--", "sh", "-c", "echo fine; sleep 1; exit 0", PH_PANE="home")[1]; time.sleep(2)
    out("one that exits with 0", f"in ls: {ls(p)}; `ph read`: {ph('read', p)}")
    for how in ("none", "same", "own group", "own session"):
        n = "k-" + how.replace(" ", "-")
        ph("new", "-n", n, "--", *PY, how, PH_PANE="home"); time.sleep(1); a = ls(n)["state"]
        w = subprocess.Popen([PH, "wait", n, "--timeout", "7"], env=ENV, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        time.sleep(1.5); b = ls(n); time.sleep(3.5); c = ls(n)
        text = ph("read", n)[1].replace("\n", ", ")
        o, e = w.communicate(timeout=10)
        out(f"reports `working`; child `claude`: {how}", f"before {a}; with the child {b['program']} {b['state']}; after it {c['program']} {c['state']}; `ph wait` says {(o + e).strip()!r}; on its screen: {text}")
    ph("new", "-n", "k-again", "--", *PY, "same", "again", PH_PANE="home"); time.sleep(8.5)
    out("the same group, and it reports again 2.5 s after the child left", ls("k-again")["state"])
    for args in (["long", "2048"], ["long", "2049"], ["newline"]):
        n = "m-" + "-".join(args); ph("new", "-n", n, "--", *PY, *args, PH_PANE="home"); time.sleep(0.7)
        out("a message: " + " ".join(args), ls(n)["state"])
    ph("send", "home", " ".join(f"'{x}'" for x in [*PY, "none"]), "--enter"); time.sleep(1.5)
    was = ls("home"), ls("k-none")
    d.terminate(); d.wait(10); d = daemon(); time.sleep(1.5)
    for how, w, n in (("typed into a shell", was[0], "home"), ("opened as `ph new -- PROGRAM`", was[1], "k-none")):
        q = ls(n); out(f"a program of ours after a restart of the daemon, {how}", f"was {w['program']} {w['state']}; is {q and (q['program'], q['state'])}")
finally:
    ph("kill-server")
    try:
        d.wait(10)
    except subprocess.TimeoutExpired:
        d.kill()
    for f in (SOCK, Path(f"{SOCK}.lock")):
        f.unlink(missing_ok=True)
