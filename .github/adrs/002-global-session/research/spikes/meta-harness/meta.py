"""A meta-harness: a model that decides, and does all its work through ph's commands.

It runs as an ordinary program in a pane of ph. A line typed there is the owner's. It waits on
that and on `ph wait`, never on a clock, so standing by costs nothing. See REPORT.md.
"""
import base64, json, os, selectors, subprocess, sys, time, urllib.error, urllib.request
from pathlib import Path

HOME, PH, ME = os.environ["HOME"], os.environ["MH_PH"], os.environ["PH_PANE"]
OWN = Path(HOME, ".meta")
NOTES, LOG, USAGE = OWN / "notes.md", OWN / "log.jsonl", Path(os.environ["MH_USAGE"])
MODEL = os.environ.get("MH_MODEL", "claude-haiku-5-5")
MAX_CALLS, MAX_TOKENS, MAX_STEPS = 300, 1_500_000, 12  # the first two for the whole spike

following = {}  # pane -> [its last state, the `ph wait` that ends with the next one]
finished = []  # done, and not told yet since others still work
last_said = ""  # the owner's latest line, and the panes whose question he had just been told: see send()
asked, answers = set(), set()
made = set()  # schedules of this run, which may be replaced


def log(what, **more):
    with LOG.open("a") as f:
        f.write(json.dumps({"t": round(time.time(), 2), "what": what, **more}) + "\n")


def say(text):
    print(text, flush=True)


def mark(state, message=""):
    """How ph sees this program: the same report that Claude Code makes (OSC 7501)."""
    kind = ":kind=question" if state == "blocked" else ""
    text = base64.b64encode(" ".join(message.split())[:500].encode()).decode()
    sys.stdout.write(f"\x1b]7501;state={state}{kind}:msg={text}\x1b\\")
    sys.stdout.flush()
    log("mark", state=state, message=message, running=sum(s != "blocked" for s, _ in following.values()))


# ---- ph ----

def ph(*args):
    r = subprocess.run([PH, *args], capture_output=True, text=True, timeout=30)
    if r.returncode:
        raise RuntimeError(r.stderr.strip() or "ph failed")
    return r.stdout.replace(HOME, "~").strip()


def panes():
    return [p for p in json.loads(ph("ls", "--json")) if p["pane"] != ME]


def picture():
    lines = ["Live picture:"]
    for p in panes():
        asks = f" ({p['kind']}: {p['message']})" if p["kind"] else f" ({p['message']})" if p["message"] else ""
        lines.append(f"{p['pane']} | tab {p['tab']} {p['tab_name']} | {p['program']} | {p['state']}{asks} | {p['folder']}{' | started by you' if p['parent'] == ME else ''}")
    for a in json.loads(ph("auto", "--json")):
        last = (a["last"] or {}).get("outcome", "never run")
        lines.append(f"schedule {a['name']} | {a['says']}{' | paused' if a['paused'] else ''} | skip_if: {a['skip_if'] or '-'} | last: {last}")
    return "\n".join(lines if len(lines) > 1 else ["Live picture: no pane is open but yours."])


def follow(pane, state="working"):
    """Learn the next change of a pane from ph. One that asked is over when it is answered, by whomever."""
    unfollow(pane)
    until = "working,done,idle,error" if state == "blocked" else "done,blocked,error"
    following[pane] = [state, subprocess.Popen([PH, "wait", pane, "--state", until, "--json"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)]


def unfollow(pane):
    if pane in following:
        p = following.pop(pane)[1]
        p.kill()
        p.wait()


# ---- the tools ----

def start_agent(task, folder, agent="claude"):
    pane = json.loads(ph("quick", "--json", "--agent", agent, "-c", os.path.expanduser(folder), "--", task))["pane"]
    follow(pane)
    say(f"  + {pane} {agent}: {task.splitlines()[0][:90]}")
    return f"{pane} has started. You will be told when it asks, fails or finishes."


def read_pane(pane, lines=40):
    return "\n".join(ph("read", pane, "--history").splitlines()[-lines:])


def send(pane, text, owner_words=""):
    if any(p["pane"] == pane and p["state"] == "blocked" for p in panes()):
        # In code and not only in the prompt: a model quoted what he had said about one job to
        # answer the question of another (transcripts/haiku-1-prompt-rules-only.md, scene 3).
        flat = lambda s: " ".join(s.lower().split())
        if not owner_words.strip() or flat(owner_words) not in flat(last_said) or not (pane in flat(last_said).replace(",", " ").replace(":", " ").split() or answers == {pane}):
            raise RuntimeError(f"not sent: {pane} asks the owner, and his last line is not the answer to it. Tell him what it asks, let him answer with its name, and stop.")
    ph("send", pane, text, "--enter")
    follow(pane)
    say(f"  > {pane}: {text[:90]}")
    return f"sent to {pane}. You will be told what comes of it."


def schedule(name, when, folder, prompt="", command="", skip_if="", agent="claude"):
    if name in made:
        ph("auto", "rm", name)
    what = ["--cmd", command] if command else ["--agent", agent]
    out = ph("auto", "add", name, "--when", when, *what, "-c", os.path.expanduser(folder), *(["--skip-if", skip_if] if skip_if else []), *([] if command else [prompt]))
    made.add(name)
    say(f"  @ {out}")
    if not skip_if:
        return out
    # Tried at once, since a check that is wrong would skip in silence for ever.
    ph("auto", "run", name)
    for _ in range(20):
        time.sleep(0.5)
        run = json.loads(ph("auto", "log", name, "--json"))[-1]
        if run["outcome"]:
            break
    printed = ph("auto", "log", name, run["run_id"])[-600:]
    return f"{out}\nTried once now. {'skip_if said there is nothing to do, so it was NOT started' if run['outcome'] == 'nothing-to-do' else 'skip_if let it start, and it is ' + (run['outcome'] or 'still running')}. What was printed:\n{printed}\nIf the check is wrong, call schedule again with the same name."


def note(text):
    with NOTES.open("a") as f:
        f.write(f"- {time.strftime('%Y-%m-%d')} {text}\n")
    say(f"  = noted: {text}")
    return "noted"


def tool(f, about, **params):
    need = [k for k in params if k not in (f.__kwdefaults__ or {}) and k in f.__code__.co_varnames[:f.__code__.co_argcount - len(f.__defaults__ or ())]]
    props = {k: {"type": "integer" if k == "lines" else "string", "description": v} for k, v in params.items()}
    return {"type": "function", "function": {"name": f.__name__, "description": about, "parameters": {"type": "object", "properties": props, "required": need}}}


AGENT = "claude (default) or codex"
TOOLS = [
    tool(start_agent, "Start a coding agent in a new pane, on a task.", task="All that it needs to know: it sees nothing else.", folder="Where it works, like ~/project.", agent=AGENT),
    tool(read_pane, "The last lines of what a pane shows.", pane="Like p7.", lines="How many, 40 if not said."),
    tool(send, "Type a line into a pane and press Enter: a further request to an agent, or the owner's answer to one that is blocked.", pane="Like p7.", text="The line. For a question with [y/n]: y or n.", owner_words="Only for a blocked pane: the owner's own words that give this answer, quoted."),
    tool(schedule, "Have ph start an agent (prompt) or a shell command (command) at set times, by itself.", name="Short, with dashes.", when='hourly, "daily 07:00", "weekly sat 09:00" or five fields of cron.', folder="Where it runs.", prompt="For an agent: the whole task.", command="In place of prompt: a shell command. Prefer it when no judgement is needed.", skip_if="A cheap command for sh on macOS, run first in the folder: exit 0 means there is nothing to do, and nothing is started. It has to remember by itself what it saw last, for example in a file. It is tried once at once, and you see what came of it.", agent=AGENT),
    tool(note, "Keep one line for good. You get all notes when you are started again.", text="The line."),
]
DO = {f.__name__: f for f in (start_agent, read_pane, send, schedule, note)}


# ---- the model ----

token = ""


def model(messages):
    """One answer of the model. The token is made here and lives only in this process."""
    global token
    if os.environ.get("MH_SCRIPTED"):
        import scripted
        return scripted.answer(messages)
    used = json.loads(USAGE.read_text()) if USAGE.exists() else {"calls": 0, "tokens": 0, "usd": 0}
    if used["calls"] >= MAX_CALLS or used["tokens"] >= MAX_TOKENS:
        sys.exit(f"the cap of the spike is reached: {used}")
    body = json.dumps({"model": MODEL, "messages": messages, "tools": TOOLS, "max_tokens": 2000})
    for word in os.environ["MH_NEVER"].split(","):  # nothing about him leaves the machine
        if word.lower() in body.lower():
            sys.exit("a word that must not leave this machine is in the request; stopped")
    for wait in (2, 5, 10, 20, 40, None):
        if not token:
            token = os.environ["MH_API_KEY"]
        began = time.time()
        used["calls"] += 1
        try:
            req = urllib.request.Request(os.environ["MH_API_URL"] + "/chat/completions", body.encode(), {"Authorization": f"Bearer {token}", "Content-Type": "application/json"})
            with urllib.request.urlopen(req, timeout=120) as r:
                usd, answer = float(r.headers.get(os.environ.get("MH_COST_HEADER", "x-response-cost")) or 0), json.load(r)
            break
        except urllib.error.HTTPError as e:
            log("refused", code=e.code, body=e.read().decode(errors="replace")[:300])
            USAGE.write_text(json.dumps(used))
            if e.code == 401:
                token = ""
            elif e.code not in (429, 500, 502, 503, 529) or wait is None:
                raise
            time.sleep(wait or 0)
    u = answer["usage"]
    used["tokens"] += u["total_tokens"]
    used["usd"] = round(used["usd"] + usd, 6)
    USAGE.write_text(json.dumps(used))
    log("call", secs=round(time.time() - began, 2), into=u["prompt_tokens"], out=u["completion_tokens"], cached=(u.get("prompt_tokens_details") or {}).get("cached_tokens") or 0, usd=usd)
    return answer["choices"][0]["message"]


def turn(talk, text):
    """What he or ph said, then the model and its tools until it calls none."""
    mark("working")
    talk.append({"role": "user", "content": text})
    now = {"role": "user", "content": f"{picture()}\n\n{text}"}  # only the newest message has a picture
    at = len(talk) - 1
    for _ in range(MAX_STEPS):
        m = model(talk[:at] + [now] + talk[at + 1:])
        talk.append(m)
        if m.get("content"):
            say(m["content"])
        log("model", text=m.get("content") or "", tools=[[c["function"]["name"], c["function"]["arguments"]] for c in m.get("tool_calls") or []])
        if not m.get("tool_calls"):
            return
        for c in m["tool_calls"]:
            try:
                out = str(DO[c["function"]["name"]](**json.loads(c["function"]["arguments"] or "{}")))
            except Exception as e:  # the model's to read and put right
                out = f"error: {e}".replace(HOME, "~")
            log("result", tool=c["function"]["name"], text=out)
            talk.append({"role": "tool", "tool_call_id": c["id"], "content": out})
    say(f"(stopped after {MAX_STEPS} steps)")


# ---- waiting ----

def news(pane, state):
    p = next((p for p in panes() if p["pane"] == pane), {})
    asks = f", {p['kind']}: {p['message']}" if state == "blocked" and p else ""
    return f"{pane} is {state}{asks}. Its last lines:\n<<<\n{read_pane(pane, 25)}\n>>>"


def next_event():
    """Sleep until he writes or something happened that is worth a call of the model."""
    global last_said
    while True:
        with selectors.DefaultSelector() as s:
            s.register(sys.stdin, selectors.EVENT_READ)
            for pane, (_, p) in following.items():
                s.register(p.stdout, selectors.EVENT_READ, pane)
            pane = s.select()[0][0].data
        if pane is None:
            line = sys.stdin.readline()
            if not line:
                sys.exit()
            if line.strip():
                last_said = line.strip()
                answers.clear()
                answers.update(asked)
                asked.clear()
                log("owner", text=line.strip())
                return line.strip()
            continue
        got = json.loads(following[pane][1].stdout.read() or b"[{}]")[0].get("state", "closed")
        unfollow(pane)
        log("ph", pane=pane, state=got)
        if got in ("working", "idle"):  # he answered it himself
            asked.discard(pane)
            if got == "working":
                follow(pane)
            rest()
        elif got == "closed":  # he closed it himself: no news to him
            say(f"  - {pane} was closed")
        elif got == "blocked":
            text = news(pane, got)
            follow(pane, "blocked")
            asked.add(pane)
            return tell(text)
        elif got == "done":
            finished.append(news(pane, got))
        else:
            return tell(news(pane, got))
        if finished and all(s == "blocked" for s, _ in following.values()):
            return tell()


def rest():
    """The mark while nothing is asked of the model."""
    asks = [p for p, (s, _) in following.items() if s == "blocked"]
    mark(*(("blocked", f"{', '.join(asks)} waits for your answer") if asks else ("done", f"{len(following)} still running" if following else "")))


def tell(*texts):
    all, finished[:] = [*finished, *texts], []
    return "[ph] " + "\n".join(all)


def main():
    OWN.mkdir(exist_ok=True)
    notes = NOTES.read_text() if NOTES.exists() else "(none yet)"
    talk = [{"role": "system", "content": f"{Path(__file__).with_name('prompt.md').read_text()}\nYour notes:\n{notes}"}]
    log("start", model=MODEL, notes=notes)
    for p in panes():  # what an earlier one of us had started
        if p["parent"] == ME and p["state"] in ("working", "blocked"):
            follow(p["pane"], p["state"])
    say("global session. Ask or tell me something.")
    mark("idle")
    try:
        while True:
            print("\n> ", end="", flush=True)
            text = next_event()
            print(flush=True)
            try:
                turn(talk, text)
            except Exception as e:
                log("broken", error=str(e))
                say(f"I could not go on: {e}")
                mark("error", str(e))
                continue
            rest()
    except KeyboardInterrupt:
        pass
    finally:
        for p in list(following):
            unfollow(p)
        mark("clear")


if __name__ == "__main__":
    main()
