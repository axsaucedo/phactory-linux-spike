#!/usr/bin/env python3
"""Spike: index and find every agent session on this machine (Claude Code, Codex, Copilot).

Read-only on ~/.claude, ~/.codex and ~/.copilot. The index lives in SX_DB (default ./tmp/sx.db)
because it holds private content.

  sx.py build            full or incremental build (skips files whose mtime and size are unchanged)
  sx.py find <query>     ranked search. Words go to full text; filters: p:<project> h:<harness>
                         since:<N>d before:<N>d live:1
  sx.py stats            population numbers used by the pruning rules
  sx.py prune [rule]     DRY RUN: what a rule would remove (never deletes anything)
"""
import calendar, glob, json, os, shlex, sqlite3, sys, time
from concurrent.futures import ProcessPoolExecutor

HOME = os.path.expanduser("~")
DB = os.environ.get("SX_DB", "tmp/sx.db")
BODY_CAP = 200_000  # chars of prompt+reply text kept per session
EDIT_TOOLS = {"Edit", "Write", "MultiEdit", "NotebookEdit"}
SKIP_TYPES = ('"type":"attachment"', '"type":"api-request', '"type":"data-flow', '"type":"file-history',
              '"type":"queue-operation"', '"type":"atis-latch"', '"type":"session-owner"')


def ts(s):
    """ISO timestamp -> epoch seconds."""
    try:
        return calendar.timegm(time.strptime(s[:19], "%Y-%m-%dT%H:%M:%S"))
    except Exception:
        return None


def new_rec(sid, harness, path):
    st = os.stat(path)
    return dict(id=sid, harness=harness, path=path, mtime=st.st_mtime, size=st.st_size, cwd="", branch="",
                start=None, end=None, turns=0, first_prompt="", last_prompt="", title="", title_source="",
                entrypoint="", sittings=0, files_touched=0, prs="", subagents=0, parent="", body="")


def add_time(r, t, times):
    if t:
        times.append(t)


def finish(r, times, body):
    if times:
        times.sort()
        r["start"], r["end"] = times[0], times[-1]
        # a "sitting" starts after a gap of more than an hour: a proxy for "came back to it"
        r["sittings"] = 1 + sum(1 for a, b in zip(times, times[1:]) if b - a > 3600)
    r["body"] = "\n".join(body)[:BODY_CAP]
    return r


def is_real_prompt(text):
    t = text.lstrip()
    return bool(t) and not t.startswith(("<command-", "<local-command", "<system-reminder", "<task-notification",
                                         "Caveat:", "[Request interrupted", "<bash-", "<user-prompt-submit"))


def parse_claude(path):
    sid = os.path.basename(path)[:-6]
    r = new_rec(sid, "claude", path)
    times, body, touched, prs, cwds = [], [], set(), set(), []
    titles = {}
    for line in open(path, errors="replace"):
        head = line[:200]
        if any(s in head for s in SKIP_TYPES):
            continue
        try:
            d = json.loads(line)
        except Exception:
            continue
        t = d.get("type")
        if t in ("ai-title", "custom-title", "agent-name"):
            titles[t] = d.get("aiTitle") or d.get("customTitle") or d.get("agentName") or ""
        elif t == "last-prompt":
            r["last_prompt"] = (d.get("lastPrompt") or "")[:300]
        elif t == "pr-link":
            prs.add(d.get("prUrl") or "")
        elif t in ("user", "assistant"):
            add_time(r, ts(d.get("timestamp", "")), times)
            if d.get("cwd"):
                cwds.append(d["cwd"])
            r["branch"] = d.get("gitBranch") or r["branch"]
            r["entrypoint"] = r["entrypoint"] or d.get("entrypoint", "")
            c = (d.get("message") or {}).get("content")
            if t == "user" and not d.get("isMeta") and not d.get("isCompactSummary"):
                text = c if isinstance(c, str) else " ".join(b.get("text", "") for b in c or [] if isinstance(b, dict) and b.get("type") == "text")
                if is_real_prompt(text):
                    r["turns"] += 1
                    r["first_prompt"] = r["first_prompt"] or text[:500]
                    body.append(text)
            elif t == "assistant" and isinstance(c, list):
                for b in c:
                    if b.get("type") == "text":
                        body.append(b.get("text", ""))
                    elif b.get("type") == "tool_use" and b.get("name") in EDIT_TOOLS:
                        fp = (b.get("input") or {}).get("file_path") or (b.get("input") or {}).get("notebook_path")
                        if fp:
                            touched.add(fp)
    for k in ("custom-title", "agent-name", "ai-title"):  # user's name wins over the generated one
        if titles.get(k):
            r["title"], r["title_source"] = titles[k], k
            break
    # project = the folder Claude files the transcript under (moved by /cd or by moving the file);
    # pick the last cwd that encodes to that folder name, else the last cwd seen
    home = os.path.basename(os.path.dirname(path))
    enc = [c for c in cwds if c.replace("/", "-").replace(".", "-") == home]
    r["cwd"] = (enc or cwds or [""])[-1]
    r["files_touched"] = len(touched)
    r["prs"] = " ".join(sorted(p for p in prs if p))
    sub = os.path.join(path[:-6], "subagents")
    r["subagents"] = len(glob.glob(sub + "/*.jsonl")) if os.path.isdir(sub) else 0
    return finish(r, times, body)


def parse_codex(path, meta):
    sid = meta["id"]
    r = new_rec(sid, "codex", path)
    times, body = [], []
    r.update(cwd=meta["cwd"], branch=meta["git_branch"] or "", title=meta["name"] or meta["title"] or "",
             title_source="codex-name" if meta["name"] else "codex-title", entrypoint=meta["source"],
             parent=meta["parent"] or "")
    for line in open(path, errors="replace"):
        if '"type":"message"' not in line[:300] and '"type":"session_meta"' not in line[:100]:
            continue
        try:
            d = json.loads(line)
        except Exception:
            continue
        add_time(r, ts(d.get("timestamp", "")), times)
        p = d.get("payload") or {}
        if p.get("type") != "message":
            continue
        text = " ".join(b.get("text", "") for b in p.get("content") or [] if isinstance(b, dict))
        if p.get("role") == "user" and is_real_prompt(text) and not text.lstrip().startswith(("<environment_context", "# AGENTS.md", "<user_instructions", "<permissions")):
            r["turns"] += 1
            r["first_prompt"] = r["first_prompt"] or text[:500]
            r["last_prompt"] = text[:300]
            body.append(text)
        elif p.get("role") == "assistant":
            body.append(text)
    return finish(r, times, body)


def parse_copilot(d):
    path = os.path.join(d, "events.jsonl")
    r = new_rec(os.path.basename(d), "copilot", path)
    ws = {}
    try:
        for line in open(os.path.join(d, "workspace.yaml"), errors="replace"):
            if ": " in line and not line.startswith(" "):
                k, v = line.rstrip("\n").split(": ", 1)
                ws[k] = v
    except OSError:
        pass
    r.update(cwd=ws.get("cwd", ""), branch=ws.get("branch", ""), title=ws.get("name", ""), title_source="copilot-name",
             entrypoint=ws.get("client_name", ""))
    times, body = [], []
    for line in open(path, errors="replace"):
        if '"type":"user.message"' not in line[:60] and '"type":"assistant.message"' not in line[:60]:
            continue
        try:
            e = json.loads(line)
        except Exception:
            continue
        add_time(r, ts(e.get("timestamp", "")), times)
        text = (e.get("data") or {}).get("content") or ""
        if e["type"] == "user.message":
            r["turns"] += 1
            r["first_prompt"] = r["first_prompt"] or text[:500]
            r["last_prompt"] = text[:300]
        body.append(text)
    if not times:
        times = [t for t in (ts(ws.get("created_at", "")), ts(ws.get("updated_at", ""))) if t]
    return finish(r, times, body)


def codex_meta():
    db = os.path.join(HOME, ".codex/state_5.sqlite")
    con = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    con.row_factory = sqlite3.Row
    rows = con.execute("select id, rollout_path, cwd, title, name, git_branch, source, attached_thread_parent_id as parent, "
                       "thread_source from threads").fetchall()
    out = {}
    for r in rows:
        m = dict(r)
        if '"parent_thread_id"' in (m["source"] or ""):  # subagent threads keep their spawn info as JSON in source
            m["parent"] = json.loads(m["source"])["subagent"]["thread_spawn"]["parent_thread_id"]
            m["source"] = "subagent"
        out[m["rollout_path"]] = m
    return out


def discover():
    """(key, parser-arg) for every session file. Key is the file whose mtime/size decides freshness."""
    jobs = [("claude", p, None) for p in glob.glob(os.path.join(HOME, ".claude/projects/*/*.jsonl"))]
    for path, m in codex_meta().items():
        if os.path.exists(path):
            jobs.append(("codex", path, m))
    for d in glob.glob(os.path.join(HOME, ".copilot/session-state/*/")):
        if os.path.exists(os.path.join(d, "events.jsonl")):
            jobs.append(("copilot", os.path.join(d.rstrip("/"), "events.jsonl"), None))
    return jobs


def parse(job):
    h, path, m = job
    try:
        if h == "claude":
            return parse_claude(path)
        if h == "codex":
            return parse_codex(path, m)
        return parse_copilot(os.path.dirname(path))
    except Exception as e:  # one bad file must not stop the build
        return {"error": f"{path}: {e}"}


COLS = ["id", "harness", "path", "mtime", "size", "cwd", "branch", "start", "end", "turns", "first_prompt", "last_prompt",
        "title", "title_source", "entrypoint", "sittings", "files_touched", "prs", "subagents", "parent"]


def connect():
    os.makedirs(os.path.dirname(DB) or ".", exist_ok=True)
    con = sqlite3.connect(DB)
    con.execute(f"create table if not exists s ({', '.join(c + (' primary key' if c == 'path' else '') for c in COLS)})")
    con.execute("create virtual table if not exists f using fts5(path unindexed, title, project, first_prompt, body, "
                "tokenize='unicode61 remove_diacritics 2')")
    return con


def build(workers=8):
    t0 = time.time()
    con = connect()
    known = {p: (m, s) for p, m, s in con.execute("select path, mtime, size from s")}
    jobs = discover()
    todo = []
    for j in jobs:
        st = os.stat(j[1])
        if known.get(j[1]) != (st.st_mtime, st.st_size):
            todo.append(j)
    gone = set(known) - {j[1] for j in jobs}
    t1 = time.time()
    errors = 0
    # a pool costs ~1-2 s to start, so small incremental updates parse inline
    ex = ProcessPoolExecutor(workers) if len(todo) > 50 else None
    # the fts row shares its rowid with the session row, so updates and deletes never scan the fts table
    drop = lambda path: con.execute("delete from f where rowid = (select rowid from s where path = ?)", (path,))
    for r in (ex.map(parse, todo, chunksize=8) if ex else map(parse, todo)):
        if "error" in r:
            errors += 1
            continue
        if r["path"] in known:
            drop(r["path"])
            con.execute("delete from s where path = ?", (r["path"],))
        cur = con.execute(f"insert into s values ({','.join('?' * len(COLS))})", [r[c] for c in COLS])
        con.execute("insert into f (rowid, path, title, project, first_prompt, body) values (?,?,?,?,?,?)",
                    (cur.lastrowid, r["path"], r["title"], r["cwd"], r["first_prompt"], r["body"]))
    if ex:
        ex.shutdown()
    for p in gone:
        drop(p)
        con.execute("delete from s where path = ?", (p,))
    con.commit()
    print(f"files {len(jobs)}  changed {len(todo)}  removed {len(gone)}  errors {errors}  "
          f"scan {t1 - t0:.2f}s  parse+write {time.time() - t1:.2f}s  total {time.time() - t0:.2f}s  "
          f"db {os.path.getsize(DB) / 1e6:.0f} MB")


def live_ids():
    """Claude Code writes ~/.claude/sessions/<pid>.json for each running session."""
    out = {}
    for f in glob.glob(os.path.join(HOME, ".claude/sessions/*.json")):
        try:
            d = json.load(open(f))
            os.kill(int(d["pid"]), 0)
            out[d["sessionId"]] = d.get("status", "live")
        except Exception:
            pass
    return out


def age(t):
    if not t:
        return "?"
    s = time.time() - t
    for unit, n in (("d", 86400), ("h", 3600), ("m", 60)):
        if s >= n:
            return f"{int(s // n)}{unit}"
    return "now"


def resume_cmd(r):
    if r["harness"] == "claude":
        return f"cd {r['cwd']} && claude --resume {r['id']}"
    if r["harness"] == "codex":
        return f"cd {r['cwd']} && codex resume {r['id']}"
    return f"cd {r['cwd']} && copilot --resume {r['id']}"


def find(q, limit=10, show=True):
    con = connect()
    con.row_factory = sqlite3.Row
    words, where, args = [], [], []
    for tok in shlex.split(q):
        k, _, v = tok.partition(":")
        if v and k == "p":
            where.append("s.cwd like ?"); args.append(f"%{v}%")
        elif v and k == "h":
            where.append("s.harness = ?"); args.append(v)
        elif v and k == "since":
            where.append("s.end >= ?"); args.append(time.time() - int(v.rstrip("d")) * 86400)
        elif v and k == "before":
            where.append("s.end < ?"); args.append(time.time() - int(v.rstrip("d")) * 86400)
        else:
            words.append(tok)
    where.append("s.turns > 0")
    if words:
        match = " ".join('"' + w.replace('"', "") + '"' for w in words)
        sql = (f"select s.*, bm25(f, 0, 10.0, 3.0, 5.0, 1.0) as rank from f join s on s.rowid = f.rowid "
               f"where f match ? and {' and '.join(where)} order by rank limit ?")
        rows = con.execute(sql, [match] + args + [limit]).fetchall()
    else:
        rows = con.execute(f"select s.* from s where {' and '.join(where)} order by s.end desc limit ?", args + [limit]).fetchall()
    if show:
        live = live_ids()
        for r in rows:
            title = r["title"] or (r["first_prompt"] or "").replace("\n", " ")[:70]
            flag = f" [{live[r['id']]}]" if r["id"] in live else ""
            print(f"{age(r['end']):>5}  {r['harness']:<7} {os.path.basename(r['cwd'] or '?')[:28]:<28} {title[:70]}{flag}")
            print(f"       {resume_cmd(r)}")
    return rows


HEADLESS = {"sdk-cli", "sdk-py", "sdk-ts", "sdk", "exec"}  # claude -p / Agent SDK children, codex exec


def facts(r, now):
    """Plain facts about one session that a pruning rule can read."""
    cwd = r["cwd"] or ""
    return dict(
        turns=r["turns"],
        empty=r["turns"] == 0,
        one_turn=r["turns"] <= 1,
        short=(r["end"] or 0) - (r["start"] or 0) < 60,
        headless=r["entrypoint"] in HEADLESS,
        child=bool(r["parent"]),
        tmp=cwd.startswith(("/private/tmp", "/tmp", "/var/folders")),
        gone=bool(cwd) and not os.path.isdir(cwd),
        once=r["sittings"] <= 1,
        named=r["title_source"] in ("custom-title", "agent-name", "codex-name"),
        pr=bool(r["prs"]),
        edits=r["files_touched"] > 0,
        age_days=(now - (r["end"] or r["mtime"])) / 86400,
    )


RULES = {
    # never had a real prompt: nothing to resume
    "empty": lambda f: f["empty"],
    # a quick throwaway nobody came back to: headless, temp or vanished folder, at most 2 prompts, one sitting,
    # never named, no PR, older than 30 days
    "throwaway": lambda f: (f["headless"] or f["tmp"] or f["gone"] or f["child"]) and f["once"] and not f["named"]
                           and not f["pr"] and f["age_days"] > 30 and not f["edits"]
                           and f["turns"] <= 2,
    # a short exchange (at most 3 prompts) older than 90 days that was never named, never returned to,
    # opened no PR and edited no file
    "stale": lambda f: f["age_days"] > 90 and f["turns"] <= 3 and f["once"] and not f["named"] and not f["pr"]
                       and not f["edits"],
}


def extra_bytes(r):
    """Claude keeps subagent transcripts and tool results in a folder next to the session file."""
    d = r["path"][:-6] if r["harness"] == "claude" else None
    if not d or not os.path.isdir(d):
        return 0
    return sum(os.path.getsize(os.path.join(a, f)) for a, _, fs in os.walk(d) for f in fs)


def stats_and_prune(rule=None, sample=0):
    con = connect()
    con.row_factory = sqlite3.Row
    rows = con.execute("select * from s").fetchall()
    now = time.time()
    live = live_ids()
    fs = [(r, facts(r, now)) for r in rows]
    if not rule:
        for h in ("claude", "codex", "copilot", None):
            sub = [f for r, f in fs if h is None or r["harness"] == h]
            line = "  ".join(f"{k} {sum(1 for f in sub if f[k])}" for k in
                             ("empty", "one_turn", "short", "headless", "child", "tmp", "gone", "once", "named", "pr", "edits"))
            print(f"{h or 'all':8} n {len(sub)}  {line}")
        return
    pick = [(r, f) for r, f in fs if RULES[rule](f) and r["id"] not in live]
    size = sum(r["size"] for r, _ in pick)
    extra = sum(extra_bytes(r) for r, _ in pick)
    total = sum(r["size"] for r, _ in fs)
    by = {}
    for r, _ in pick:
        by[r["harness"]] = by.get(r["harness"], 0) + 1
    print(f"DRY RUN rule={rule}: would remove {len(pick)} of {len(fs)} sessions {by}, "
          f"{size / 1e9:.2f} GB of {total / 1e9:.2f} GB transcripts + {extra / 1e9:.2f} GB side folders")
    import random
    random.seed(0)
    for r, f in random.sample(pick, min(sample, len(pick))):
        print(f"  {r['harness']:7} {age(r['end']):>5} turns {r['turns']:3} {r['entrypoint']:10} "
              f"{os.path.basename(r['cwd'] or '?')[:20]:20} {(r['title'] or r['first_prompt'] or '')[:80]!r}")


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else "help"
    if cmd == "build":
        build()
    elif cmd == "find":
        t = time.time()
        find(" ".join(sys.argv[2:]))
        print(f"({(time.time() - t) * 1000:.0f} ms)")
    elif cmd == "stats":
        stats_and_prune()
    elif cmd == "prune":
        stats_and_prune(sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 0)
    else:
        print(__doc__)
