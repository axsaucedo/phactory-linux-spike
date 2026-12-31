"""Candidates (a) and (b): Claude Code in the pane `lead`, one request at a time, under the shared lock and counted.
python3 run.py a|b PASS [REQUEST ...]     makes the world on request 1. Results in tmp/r/CAND+PASS/N.json"""
import calendar, json, pathlib, re, sys, time, uuid
from world import HERE, ROOT, World, PH

LOCK = pathlib.Path('tmp/r3/model.lock')
MAX = {'r3-q1-opus': 4}
ASK = {1: 'What is running, across the board, right now?', 2: 'What needs me?', 3: 'Tidy my screen.',
       4: 'Tell the session in project lantern to stop and write down where it is.', 5: 'Did the automation run?',
       6: 'What is running, across the board, right now?'}
# None of the instructions of this repository or of the owner's own, which lie in the folders above.
MAIN = ROOT.parents[2]
OUT = [str(p / f) for p in (ROOT, MAIN) for f in ('CLAUDE.md', 'AGENTS.md', '.github/copilot-instructions.md')] + [str(pathlib.Path.home() / '.claude/CLAUDE.md')]


def counted(spike, what, run):
    """run() under the lock, with a line in runs.txt. The next one over the limit is refused."""
    f = HERE / 'runs.txt'
    for _ in range(450):
        try:
            LOCK.mkdir()
            break
        except FileExistsError:
            time.sleep(2)
    else:
        raise SystemExit('lock busy for 15 minutes')
    try:
        n = sum(l.split()[1] == spike for l in f.read_text().splitlines()) if f.exists() else 0
        if n >= MAX.get(spike, 20):
            raise SystemExit(f'refused: {n} runs of {spike} used')
        with f.open('a') as o:
            o.write(f'{time.strftime("%H:%M:%S", time.gmtime())} {spike} {what}\n')
        return run()
    finally:
        LOCK.rmdir()


def dummy_lead(w, folder):
    """A stand-in behind the φ, for a candidate that runs outside of ph under its name."""
    w.ph('lead', f'cmd={PH} new -n lead -c {folder} claude --session-id s-lead')
    w.ph('lead')
    time.sleep(1)
    w.ph('focus', 'checkout')


def setup(cand, w):
    lead = w.dir / 'ph/lead'
    texts = HERE / 'texts'
    if cand.startswith('a'):
        lead = w.dir / 'master'
        (lead / '.claude/skills/ph').mkdir(parents=True)
        (lead / '.claude/skills/ph/SKILL.md').write_text(w.ph('skill'))
        t = (texts / 'baseline.md').read_text().replace('PHDIR', str(w.dir / 'ph'))
        if cand == 'aplus':  # the baseline with the page of the others on what an overview is, and no more
            t += (texts / 'added.md').read_text().split('\n## The main session')[0]
        (lead / 'CLAUDE.md').write_text(t)
        (lead / 'notes.md').write_text('# Notes\n\n' + (texts / 'projects.md').read_text())
    else:
        w.ph('setup', '--lead')
        if cand == 'bbuilt':  # as it is in ph today, with nothing of round 3
            return lead
        f = lead / 'CLAUDE.md'
        t = f.read_text()
        # 3 notes files, and an overview is no longer the state retold. The rest of version B stays as it was built.
        t = '\n'.join(l for l in t.split('\n') if not l.startswith(('| `learned.md`', '| `days/')))
        t = t.replace('| `briefs/NAME.md`', '| `log.md` | What happened: a line each, with the time of `date -u`. What landed, was decided for him, failed, or was learned |\n| `briefs/NAME.md`')
        t = t.replace("No table unless he asks what is running: then session, doing now, ends at, waits on him.", "What is running has a part of its own below.")
        t = t.replace("Speak to sessions, not to their workers.** A project's session leads its own workers. You see their number (`children`) and leave them alone.", "Speak to sessions, not to their workers.** A project's session leads its own workers. You see them (`children`), can tell him of them, and leave them alone.")
        t = t.replace('Answer from that and do not ask ph for it again: when nothing comes with his words, nothing has changed.', 'When nothing comes with his words, nothing has changed there. What a screen says you still have to read.')
        t = t.replace("from the day's file", 'from `log.md`').replace("`tasks.md` | `## Now`", "`tasks.md` | `## Projects` with the main session of each, `## Now`")
        f.write_text(t + (texts / 'added.md').read_text())
        k = lead / 'tasks.md'
        k.write_text(k.read_text().replace('## Now', (texts / 'projects.md').read_text() + '\n## Now', 1))
        (lead / 'learned.md').unlink()
    return lead


def real(w, model, cand):
    """How the pane `lead` starts the real Claude Code: his login, none of his settings, only the ph of this world."""
    path = f'{w.dir}/cbin:' + w.env['PATH']
    flags = f"--model {model} --setting-sources project --strict-mcp-config --settings '{json.dumps({'claudeMdExcludes': OUT})}'" + (' --permission-mode auto' if cand.startswith('a') else '')
    f = w.dir / 'real.sh'
    # Version B asks itself how things stand when it starts. That is left out: the first question is the owner's, for all alike.
    f.write_text(f"""#!/bin/bash
unset CLAUDE_CONFIG_DIR CODEX_HOME; export PATH='{path}' CLAUDE_CODE_DISABLE_AUTO_MEMORY=1
[ "$1" = auth ] && exec claude "$@"
for a in "$@"; do shift; [ "$a" = 'How do things stand?' ] || set -- "$@" "$a"; done
exec claude {flags} "$@"
""")
    f.chmod(0o755)


def state(w):
    return next((p['state'] for p in json.loads(w.ph('ls', '--json')) if p['pane'] == 'lead'), 'gone')


def start(cand, w, lead):
    """The candidate in its pane, in a new conversation. Returns the file of the conversation."""
    if state(w) != 'gone':
        w.ph('close', 'lead')
    if cand.startswith('a'):
        sid = str(uuid.uuid4())
        w.ph('lead', f'cmd={PH} new -n lead -c {lead} claude --session-id {sid}')
    else:
        for x in ('.session', '.transcript', '.said'):
            (lead / x).unlink(missing_ok=True)
    w.ph('lead')
    for _ in range(80):
        time.sleep(.5)
        if state(w) in ('idle', 'done'):
            break
    else:
        raise SystemExit('the candidate did not start:\n' + w.ph('read', 'lead'))
    w.ph('focus', 'checkout')
    if not cand.startswith('a'):
        sid = (lead / '.session').read_text().strip()
    return pathlib.Path.home() / '.claude/projects' / re.sub(r'[^A-Za-z0-9]', '-', str(lead)) / f'{sid}.jsonl'


def ask(cand, w, talk, n, model='sonnet', spike=None):
    calls = w.dir / 'ph-calls.txt'
    lines = lambda f: f.read_text().splitlines() if f.exists() else []
    seen, before = len(lines(talk)), len(lines(calls))

    def turn():
        w.ph('send', 'lead', ASK[n])
        time.sleep(.5)
        w.ph('send', 'lead', '--key', 'Enter')
        began, quiet, size = time.time(), 0, 0
        while time.time() - began < 420 and quiet < 6:
            time.sleep(1)
            new = [json.loads(l) for l in lines(talk)[seen:]]
            said = [v for v in new if v.get('type') == 'assistant']
            # Over, and for 6 s not woken again by the end of its own wait in the background, which may go on.
            quiet = quiet + 1 if said and said[-1]['message'].get('stop_reason') == 'end_turn' and len(new) == size else 0
            size = len(new)
            if state(w) == 'blocked' and time.time() - began > 20:
                break
        return began, new
    began, new = counted(spike or f'r3-q1-{cand[0]}', f'{w.name} request {n} {model}', turn)
    use, texts, tools, ids, last = dict.fromkeys(('input', 'written', 'read', 'output'), 0), [], [], set(), began
    for v in new:
        m = v.get('message') or {}
        if v.get('type') != 'assistant' or m.get('model') == '<synthetic>':
            continue
        at = calendar.timegm(time.strptime(v['timestamp'][:19], '%Y-%m-%dT%H:%M:%S'))
        for b in m['content']:
            if b['type'] == 'text':
                texts.append(b['text']); last = at
            elif b['type'] == 'tool_use':
                tools.append(b['name'] + ' ' + str(b['input'].get('command') or b['input'].get('file_path') or b['input'])[:300])
        if m['id'] not in ids:
            ids.add(m['id'])
            u = m['usage']
            for k, f in (('input', 'input_tokens'), ('written', 'cache_creation_input_tokens'), ('read', 'cache_read_input_tokens'), ('output', 'output_tokens')):
                use[k] += u.get(f) or 0
    p = {'sonnet': (2, 4, .1, 10), 'opus': (4, 8, .2, 20)}[model]  # list prices of question 8, the cache written for an hour
    usd = sum(a * b for a, b in zip(use.values(), p)) / 1e6
    refused = [str(b.get('content'))[:300] for v in new if v.get('type') == 'user' and isinstance(v['message'].get('content'), list) for b in v['message']['content'] if b.get('is_error')]
    save(w, n, {'answer': '\n\n'.join(texts), 'seconds': round(last - began, 1), 'usage': use, 'usd': usd, 'turns': len(ids), 'ph': lines(calls)[before:], 'tools': tools, 'denied': refused, 'talk': str(talk)})


def save(w, n, d):
    d['tabs'] = [(p['tab'], p['tab_name'], p['pane'], p['state'], p['focused']) for p in json.loads(w.ph('ls', '--json'))]
    ledger = w.dir / 'ph/mandate-ledger.md'
    d['ledger'] = ledger.read_text() if ledger.exists() else ''
    out = ROOT / 'tmp/r' / w.name
    out.mkdir(parents=True, exist_ok=True)
    (out / f'{n}.json').write_text(json.dumps(d, indent=1, ensure_ascii=False))
    print(f"--- {w.name} {n}: {d['seconds']} s, {len(d['ph'])} ph, {d['usd']:.3f} usd, denied {len(d.get('denied') or [])}", flush=True)


if __name__ == '__main__':
    cand, pas, ns = sys.argv[1], sys.argv[2], [int(x) for x in sys.argv[3:]] or [1, 2, 3, 4, 5, 6]
    model, spike = ('opus', 'r3-q1-opus') if pas.startswith('opus') else ('sonnet', None)
    w = World(cand + pas)
    w.up()
    try:
        real(w, model, cand)
        lead = setup(cand, w)
        talk = start(cand, w, lead)
        for n in ns:
            if n == 6:
                talk = start(cand, w, lead)
            ask(cand, w, talk, n, model, spike)
    finally:
        w.down()
