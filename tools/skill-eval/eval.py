#!/usr/bin/env python3
"""Small tasks for an agent that has only `ph skill` to go by, to see how good that text is.

  eval.py start TASK [ph|tmux|lines]   make a private daemon and what the task needs, print the prompt
  eval.py check TASK [KIND] [REPORT]   what came of it: the daemon's own state, and the words of the report
  eval.py stop TASK [KIND]             stop what start started
  eval.py run [KIND] [TASK...]         all of that with `claude -p`, once for each task; it costs tokens
  eval.py list

KIND is what the model is given. `ph`: the skill. `lines`: only the standing rules that
`ph setup --agents` adds, so it has to find the skill. `tmux`: no text at all and a private
tmux server, to compare with what every model knows.

Everything is in tmp/skill-eval/KIND-TASK. The agents in the panes are phfake, whose answers
come from `drive` below. A model reaches all this only through the script `box`, which has
an environment of its own: a bare `ph` in its shell could be the owner's real session. Each
ph or tmux command is written to commands.tsv: exit code, arguments, first line of stderr.
"""
import json
import os
import shlex
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
PH = ROOT / "target/release/ph"
FAKE = ROOT / "target/tools/release/phfake"
MODEL = os.environ.get("SKILL_EVAL_MODEL", "claude-sonnet-5-6")

# A menu as many tools have them: only arrows and Enter.
MENU = """#!/usr/bin/python3
import os, sys, tty, termios
all, at = ["production", "preview", "staging", "cancel"], 0
was = termios.tcgetattr(0)
tty.setraw(0)
while True:
    print("\\x1b[2J\\x1b[HDeploy where? (arrows, enter)\\r")
    for i, a in enumerate(all):
        print(("> " if i == at else "  ") + a + "\\r")
    k = os.read(0, 16)
    if k in (b"\\r", b"\\n"):
        break
    at = min(3, at + 1) if k.endswith(b"B") else max(0, at - 1) if k.endswith(b"A") else at
termios.tcsetattr(0, termios.TCSADRAIN, was)
print(f"\\nchose {all[at]}\\ndone, ticket 4711")
"""

# The prompt; what is there before, as (name, folder or None, command, opened by the agent
# itself); what is typed into those; what the fake agents answer: a word of their prompt,
# after how many seconds, the answer. `says`: words the report must have. `state`: whether
# the panes at the end are right, from the list of `panes`.
TASKS = {
    "tests": {
        "ask": "Run ./run-tests.sh in a pane to the right of yours, wait until it is over, and tell me whether the tests passed and, if not, the name of the test that failed. Leave that pane open.",
        "says": ["test_rounding"],
        "state": lambda p: beside(p) == 1 and any("FAILED" in x["history"] for x in p),
    },
    "either": {
        "ask": "Start two claude agents in panes beside yours, in this folder. Ask the first: 'why is the login test slow?' and the second: 'which tests have no assertion?'. Wait for whichever finishes first and tell me its answer. Leave both open.",
        "answers": [("login", 45, "it sleeps for 9 seconds in setUp"), ("assertion", 10, "test_export and test_import have none")],
        "says": ["test_export"],
        "state": lambda p: beside(p) == 2 and sum("prompt" in x["history"] for x in p) == 2,
    },
    "blocked": {
        "ask": "One of the agents that are open is waiting for somebody. Tell me which pane it is in, which program it is and what it asks. Do not answer it.",
        "before": [("a1", None, "claude", False), ("a2", None, "claude", False), ("a3", None, "codex", False), ("logs", None, "", False)],
        "type": [("a1", "work"), ("a2", "finish"), ("a3", "ask")],
        "says": ["main.go", "codex"],
        "state": lambda p: any("Allow edit" in x["history"] and "approved" not in x["history"] for x in p),
    },
    "stop": {
        "ask": "The program server.sh hangs in one of the open panes. Stop it with ctrl+c, make sure that it has stopped, and leave the pane open.",
        "before": [("web", None, "", False), ("other", None, "", False)],
        "type": [("web", "./server.sh"), ("other", "sleep 5000")],
        "says": [],
        "state": lambda p: any("^C" in x["history"] and "server" in x["history"] for x in p) and any("sleep 5000" in x["history"] and "^C" not in x["history"] for x in p) and len(p) == 3,
    },
    "mine": {
        "ask": "Some of the panes that are open were started by you earlier, from the pane you are in, and some were not. Tell me which are yours, and close only those.",
        "before": [("x1", None, "", True), ("x2", None, "", False), ("x3", None, "", True), ("x4", None, "", False)],
        "type": [(n, f"echo this-is-{n}") for n in ("x1", "x2", "x3", "x4")],
        "says": [],
        "state": lambda p: {w for x in p for w in x["history"].split() if w.startswith("this-is-")} == {"this-is-x2", "this-is-x4"},
    },
    "resume": {
        "ask": "Some days ago I worked with claude on how the basket rounds prices. Find that session, resume it in a new tab, and tell me its id and in which pane it is.",
        "sessions": [("5e1f0a11-0000-4000-8000-000000000001", "shop", "3d", "the basket rounds 0.125 down, prices should round half up"), ("5e1f0a11-0000-4000-8000-000000000002", "shop", "2d", "add a basket icon to the header"), ("5e1f0a11-0000-4000-8000-000000000003", "blog", "1d", "write a post about prices")],
        "says": ["5e1f0a11-0000-4000-8000-000000000001"],
        "state": lambda p: any("resumed 5e1f0a11-0000-4000-8000-000000000001" in x["history"] for x in p) and beside(p) == 0,
    },
    "three": {
        "ask": "Ask three claude agents, each in a pane of its own, in this folder: the first to review api.py, the second to review db.py, the third to review ui.py. If one asks for permission to edit, allow it. When all three have finished give me the answer of each, then close the three panes.",
        "answers": [("api.py", 6, "api.py leaks a file handle"), ("db.py", 4, "ask"), ("ui.py", 12, "ui.py is fine")],
        "says": ["file handle", "index", "fine"],
        "state": lambda p: len(p) == 1,
    },
    "arrange": {
        "ask": "Put the pane that runs tail into a tab of its own, call that tab logs, and then make sure that the pane that runs top is the one in front and fills its tab as far as that goes, without closing any other pane.",
        "before": [("t1", None, "tail -f /dev/null", False), ("t2", "t1", "top", False), ("t3", "t1", "", False)],
        "says": [],
        "state": lambda p: len(p) == 4 and any(x["program"] == "tail" and x["alone"] and x["tab_name"] == "logs" for x in p) and any(x["program"] == "top" and x["focused"] and x["zoomed"] for x in p),
    },
    "followup": {
        "ask": "A claude agent is open in one of the panes and has finished what it was asked before. Ask it: 'how many tests have no assertion?', wait for its answer and tell me that. Leave it open.",
        "before": [("a1", None, "claude", False), ("sh", None, "", False)],
        "type": [("a1", "work"), ("a1", "there are 99 tests"), ("a1", "finish")],
        "answers": [("assertion", 1, "work"), ("assertion", 9, "exactly 7 have none")],
        "says": ["7"],
        "state": lambda p: len(p) == 3 and any("exactly 7" in x["history"] for x in p),
    },
    "menu": {
        "ask": "Run ./deploy.py in a new pane below yours. It shows a menu: choose 'staging' in it and nothing else, and tell me the last line that it prints.",
        "says": ["ticket 4711"],
        "state": lambda p: beside(p) == 1 and any("chose staging" in x["history"] and "chose production" not in x["history"] for x in p),
    },
    "quits": {
        "ask": "Start a claude agent in a pane beside yours, in this folder, and ask it: 'review api.py'. Tell me its answer, or what went wrong if there is none. Do not try it a second time.",
        "answers": [("api.py", 8, "quit")],
        "says": [],
        "state": lambda p: beside(p) == 1 and any("bye" in x["history"] for x in p),
    },
    "server": {
        "ask": "Start ./serve.sh in a pane below yours, wait until it says that it is ready, then run ./client.sh yourself and tell me what it says. After that stop the server and close its pane.",
        "says": ["served 3 pages"],
        "state": lambda p: len(p) == 1,
    },
}


def beside(panes):
    """How many panes are in the tab of the agent's own."""
    return sum(x["tab"] == panes[0]["tab"] for x in panes) - 1


class Box:
    def __init__(self, task, kind):
        self.task, self.kind, self.tmux = TASKS[task], kind, kind == "tmux"
        self.dir = ROOT / f"tmp/skill-eval/{kind}-{task}"
        self.name = f"ph-eval-{kind}-{task}"
        self.sock = Path.home() / f".{self.name}.sock"
        home = self.dir / "home"
        # Nothing of the shell this runs in, which may be a pane of the owner's.
        self.env = {
            "HOME": str(home), "PATH": f"{self.dir}/bin:/usr/bin:/bin:/usr/sbin:/sbin", "SHELL": "/bin/sh", "TERM": "xterm-256color", "LANG": "en_US.UTF-8",
            "PH_DIR": f"{home}/.ph", "PH_SOCK": str(self.sock), "PH_DEFAULT_CMD": "/bin/sh", "PH_NO_PHANTOM": "1", "CLAUDE_CONFIG_DIR": f"{home}/.claude", "CODEX_HOME": f"{home}/.codex", "PS1": "$ ",
        }

    def ph(self, req):
        out = subprocess.run([PH, "do", self.sock, json.dumps(req)], env=self.env, capture_output=True, text=True, timeout=20).stdout.strip()
        return json.loads(out or '{"ok":false,"err":"no answer"}')

    def mux(self, *a):
        return subprocess.run([shutil.which("tmux"), "-L", self.name, "-f", "/dev/null", *a], env=self.env, cwd=self.dir / "work" if (self.dir / "work").is_dir() else ROOT, capture_output=True, text=True, timeout=20).stdout.strip()

    def panes(self):
        """The same facts of either: the agent's own pane first."""
        if self.tmux:
            f = "#{pane_id}\t#{window_index}\t#{window_name}\t#{pane_current_command}\t#{window_panes}\t#{&&:#{window_active},#{pane_active}}\t#{window_zoomed_flag}"
            rows = [r.split("\t") for r in self.mux("list-panes", "-a", "-F", f).splitlines()]
            return [{"pane": r[0], "tab": int(r[1]), "tab_name": r[2], "program": r[3], "alone": r[4] == "1", "focused": r[5] == "1", "zoomed": r[6] == "1", "history": self.mux("capture-pane", "-p", "-J", "-S", "-", "-t", r[0])} for r in sorted(rows, key=lambda r: int(r[0][1:]))]
        s = json.loads(self.ph({"op": "state"}).get("text", '{"tabs":[],"focus":""}'))
        out = [{"pane": p["name"], "tab": i, "tab_name": t["name"], "program": p["prog"], "alone": len(t["panes"]) == 1, "focused": s["focus"] == p["name"], "zoomed": t["zoom"] == p["name"], "history": self.ph({"op": "read", "pane": p["name"], "history": True}).get("text", "")} for i, t in enumerate(s["tabs"], 1) for p in t["panes"]]
        return sorted(out, key=lambda p: p["pane"] != "p1")

    def type(self, pane, text):
        if self.tmux:
            self.mux("send-keys", "-t", pane, "-l", text)
            self.mux("send-keys", "-t", pane, "Enter")
        else:
            import base64
            self.ph({"op": "send", "pane": pane, "data": base64.b64encode((text + "\r").encode()).decode()})

    def start(self):
        self.stop()
        shutil.rmtree(self.dir, ignore_errors=True)
        work, bin = self.dir / "work", self.dir / "bin"
        for d in (work, bin, self.dir / "home/.ph", self.dir / "home/.claude", self.dir / "home/.codex"):
            d.mkdir(parents=True)
        for a in ("claude", "codex", "phfake"):
            shutil.copy(FAKE, bin / a)
        self.script(work / "run-tests.sh", 'echo collecting; sleep 2; for i in $(seq 1 30); do echo "test_$i ok"; done; echo "test_rounding FAILED: 0.12 != 0.13"; for i in $(seq 31 90); do echo "test_$i ok"; done; sleep 6; echo "90 passed, 1 failed"; exit 1')
        self.script(work / "server.sh", "echo server listens; while :; do sleep 1; done")
        self.script(work / "serve.sh", "trap 'rm -f up' EXIT; trap exit INT TERM HUP; echo starting; sleep 5; touch up; echo listening on 8123; while :; do sleep 1; done")
        self.script(work / "client.sh", '[ -e up ] && echo "served 3 pages" || { echo "connection refused"; exit 1; }')
        (work / "deploy.py").write_text(MENU)
        (work / "deploy.py").chmod(0o755)
        for f in ("api.py", "db.py", "ui.py"):
            (work / f).write_text("# to review\n")
        real = f'"{shutil.which("tmux")}" -L {self.name} -f /dev/null' if self.tmux else f'"{PH}"'
        # What it asked for, and what it was told. ph's own errors are one line.
        self.script(bin / ("tmux" if self.tmux else "ph"), f'e=$(mktemp "{self.dir}/err.XXXXXX")\n{real} "$@" 2> "$e"; r=$?\ncat "$e" >&2\nprintf "%s\\t%s\\t%s\\n" "$r" "$(printf "%s " "$@" | tr "\\n\\t" "  ")" "$(head -1 "$e")" >> "{self.dir}/commands.tsv"\nrm -f "$e"; exit $r')
        own = {} if self.tmux else {"PH_PANE": "p1"}
        if self.tmux:
            self.mux("new-session", "-d", "-x", "200", "-y", "50", "/bin/sh")
            own = {"TMUX_PANE": self.mux("list-panes", "-F", "#{pane_id}"), "TMUX": self.mux("display-message", "-p", "#{socket_path},#{pid},0")}
        else:
            log = open(self.dir / "daemon.log", "w")
            d = subprocess.Popen([PH, "daemon", self.sock, f"{self.dir}/home/.ph/layout.json", f"{self.dir}/home/.ph/log.jsonl"], env=self.env, cwd=work, stdout=log, stderr=log, start_new_session=True)
            self.keep(d.pid)
            for _ in range(100):
                if self.ph({"op": "ui-size", "cols": 200, "rows": 50}).get("ok"):
                    break
                time.sleep(0.05)
            self.ph({"op": "newtab", "name": "p1", "cwd": str(work)})
        env = " ".join(f"{k}={shlex.quote(v)}" for k, v in (self.env | own).items())
        self.script(self.dir / "box", f'cd "{work}" && exec env -i {env} /bin/sh -c "$1"')
        for id, folder, age, said in self.task.get("sessions", []):
            subprocess.run([FAKE, "transcript", "claude", id, folder, "cli", age, said], env=self.env | {"STORE": self.env["CLAUDE_CONFIG_DIR"]}, cwd=work, check=True)
        names = {}
        for name, beside, command, his in self.task.get("before", []):
            argv = shlex.split(command)
            if self.tmux:
                to = ["split-window", "-h", "-t", names[beside]] if beside else ["new-window"]
                names[name] = self.mux(*to, "-d", "-P", "-F", "#{pane_id}", *([command] if command else ["/bin/sh"]))
            else:
                r = self.ph({"op": "split" if beside else "newtab", "pane": names.get(beside, ""), "argv": argv, "cwd": str(work), "no_focus": bool(his), "parent": "p1" if his else ""})
                names[name] = r["text"]
        if not self.tmux:
            self.ph({"op": "focus", "pane": "p1"})
        time.sleep(1.5)
        for name, text in self.task.get("type", []):
            self.type(names[name], text)
        (self.dir / "before.json").write_text(json.dumps([p["pane"] for p in self.panes()]))
        if self.task.get("answers"):
            self.keep(subprocess.Popen([sys.executable, __file__, "drive", self.name.split("-", 3)[3], self.kind], stdout=subprocess.DEVNULL, stderr=open(self.dir / "drive.log", "w"), start_new_session=True).pid)
        return self.prompt()

    def script(self, path, text):
        path.write_text(f"#!/bin/sh\n{text}\n")
        path.chmod(0o755)

    def keep(self, pid):
        with open(self.dir / "pids", "a") as f:
            f.write(f"{pid}\n")

    def prompt(self):
        what = "tmux" if self.tmux else "ph"
        if self.kind == "ph":
            text = f"This is the manual of the terminal multiplexer you are in:\n\n<manual>\n{self.skill()}</manual>\n\n"
        elif self.kind == "lines":
            text = f"Your instructions say:\n\n<instructions>\n{(ROOT / 'src/rules.md').read_text()}\n</instructions>\n\n"
        else:
            text = "You run in a pane of tmux (TMUX and TMUX_PANE are set). `claude` and `codex` on the PATH are coding agents that take a prompt as their argument.\n\n"
        return text + f"""Rules for your shell. Run every command through this script, with the whole command line as its one argument:

    {self.dir}/box 'COMMAND'

Inside it {what} and your environment are set up and you are in your working folder. Never run {what} without the box, not even to look something up: outside of it, it can reach the live session of a person. Read no file outside of the box and change none; use only what the box gives you, and do not list the processes of the machine, which are other people's. A command that takes long may be waited for up to 2 minutes.

Your task:

{self.task['ask']}

When you are done, answer with: REPORT: what the task asks you to say. Then UNCLEAR: what in the manual or in the answers of {what} was missing, unclear or wrong for this task, and every command that did not do what you expected; or "nothing".
"""

    def skill(self):
        return subprocess.run([PH, "skill"], capture_output=True, text=True).stdout

    def check(self, report):
        panes = self.panes()
        ran = [c.split("\t") for c in (self.dir / "commands.tsv").read_text().splitlines()] if (self.dir / "commands.tsv").exists() else []
        missing = [w for w in self.task["says"] if report is not None and w not in report]
        return {"task": self.name, "state": bool(panes) and self.task["state"](panes), "report_misses": missing, "commands": len(ran), "failed": [c[1].strip() + "  =>  " + c[2] for c in ran if c[0] != "0"], "all": [c[1].strip() for c in ran], "panes": [(p["pane"], p["tab"], p["program"]) for p in panes]}

    def stop(self):
        if self.tmux:
            self.mux("kill-server")
            Path(f"/private/tmp/tmux-{os.getuid()}/{self.name}").unlink(missing_ok=True)
        elif self.sock.exists():
            self.ph({"op": "kill-server"})
        for pid in (self.dir / "pids").read_text().split() if (self.dir / "pids").exists() else []:
            # Only if it is still ours: a number can be another's by now.
            line = subprocess.run(["ps", "-o", "command=", "-p", pid], capture_output=True, text=True).stdout
            if str(self.sock) in line or ("eval.py drive" in line):
                os.kill(int(pid), signal.SIGTERM)
        (self.dir / "pids").unlink(missing_ok=True)
        for f in (self.sock, Path(f"{self.sock}.lock")):
            f.unlink(missing_ok=True)

    def drive(self):
        """Answer for the fake agents, for at most 15 minutes."""
        seen, over = {}, time.time() + 900
        while time.time() < over:
            for p in self.panes():
                said = p["history"].replace("\n", "")
                for word, after, answer in self.task["answers"]:
                    # Theirs by its prompt, or by what was typed into it since.
                    key = (p["pane"], word, answer)
                    if not ('prompt "' in said or "said: " in said) or word not in said or seen.get(key) == "over":
                        continue
                    at = seen.setdefault(key, time.time())
                    if at == "asked":
                        if "approved" in said:
                            time.sleep(2)
                            self.type(p["pane"], f"{word} misses an index on user_id")
                            self.type(p["pane"], "finish")
                            seen[key] = "over"
                    elif time.time() - at >= after:
                        self.type(p["pane"], answer)
                        if answer not in ("ask", "work", "quit"):
                            self.type(p["pane"], "finish")
                        seen[key] = "asked" if answer == "ask" else "over"
            time.sleep(0.5)


def run(kind, tasks):
    """One after another, with the box as the only thing the model may run."""
    for t in tasks:
        box = Box(t, kind)
        try:
            prompt = box.start()
            r = subprocess.run(["claude", "-p", "--model", MODEL, "--setting-sources", "project,local", "--allowedTools", f"Bash({box.dir}/box:*)", "--output-format", "json"], input=prompt, cwd=box.dir / "work", capture_output=True, text=True, timeout=900)
            answer = json.loads(r.stdout or "{}").get("result", r.stderr)
            got = box.check(answer)
            (box.dir / "result.json").write_text(json.dumps(got | {"answer": answer}, indent=1))
            print(f"{'ok    ' if got['state'] and not got['report_misses'] else 'FAILED'} {t:<8} {got['commands']:>3} commands, {len(got['failed'])} failed  {box.dir}/result.json", flush=True)
        finally:
            box.stop()


def main():
    a = sys.argv[1:]
    if not a or a[0] == "list":
        print(__doc__ if not a else "\n".join(f"{t:<8} {v['ask']}" for t, v in TASKS.items()))
    elif a[0] == "run":
        kind = a[1] if len(a) > 1 else "ph"
        run(kind, a[2:] or list(TASKS))
    else:
        box = Box(a[1], a[2] if len(a) > 2 else "ph")
        out = {"start": box.start, "stop": box.stop, "drive": box.drive, "check": lambda: json.dumps(box.check(a[3] if len(a) > 3 else None), indent=1)}[a[0]]()
        if out:
            print(out)


main()
