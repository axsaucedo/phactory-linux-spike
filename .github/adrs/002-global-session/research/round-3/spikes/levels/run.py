"""Real runs of Claude Code with the texts of before and after 26 December 2026, 19:00 UTC, in a ph of its own.
  python3 run.py workers before|after N     a main session with a task for 2 others: does it start them as sessions in ph?
  python3 run.py look before|after N       the phantom is asked what is running, on the case of ../q1-which-shape
One at a time, 8 at most, counted in runs.txt. Results in tmp/levels. tmp/before has the old texts and the old ph."""
import json, os, pathlib, re, shlex, subprocess, sys, threading, time
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[6]
OUT = ROOT / 'tmp/levels'
OUT.mkdir(parents=True, exist_ok=True)
OLD = ROOT / 'tmp/before'
# Neither the owner's instructions nor those of this repository, which lie in the folders above.
MAIN = ROOT.parents[2]
AWAY = json.dumps({'claudeMdExcludes': [str(p / f) for p in (ROOT, MAIN) for f in ('CLAUDE.md', 'AGENTS.md', '.github/copilot-instructions.md')], 'disableAllHooks': True})
clean = {k: v for k, v in os.environ.items() if not k.startswith(('PH_', 'CLAUDE', 'ANTHROPIC'))}


def model(name, prompt, args, cwd, env):
    f = HERE / 'runs.txt'
    n = len(f.read_text().splitlines()) if f.exists() else 0
    if n >= 8:
        raise SystemExit('refused: 8 runs used')
    with f.open('a') as o:
        o.write(f'{time.strftime("%H:%M:%S", time.gmtime())} {name}\n')
    began = time.time()
    r = subprocess.run(['claude', '-p', '--model', 'sonnet', '--output-format', 'stream-json', '--verbose', '--no-session-persistence', '--strict-mcp-config', '--settings', AWAY, *args], input=prompt, cwd=cwd, env=env, capture_output=True, text=True, timeout=900)
    all = [json.loads(l) for l in r.stdout.splitlines() if l.startswith('{')]
    tools, ids = [], set()
    for v in all:
        if v.get('type') == 'assistant' and not v.get('parent_tool_use_id'):
            ids.add(v['message']['id'])
            tools += [(v['message']['id'], b['name'], b['input'].get('command') or b['input'].get('file_path') or json.dumps(b['input'])[:300]) for b in v['message']['content'] if b['type'] == 'tool_use']
    end = next((v for v in all if v.get('type') == 'result'), {})
    return {'name': name, 'seconds': round(time.time() - began), 'requests': len(ids), 'usd': end.get('total_cost_usd'), 'tools': tools, 'denied': len(end.get('permission_denials') or []), 'answer': end.get('result') or r.stderr[-800:]}


def workers(when, n):
    src = (ROOT / 'tools/skill-eval/eval.py').read_text().rsplit('\nmain()', 1)[0]
    e = {'__name__': 'eval', '__file__': str(ROOT / 'tools/skill-eval/eval.py')}
    exec(compile(src, 'eval.py', 'exec'), e)
    if when == 'before':
        e['PH'] = OLD / 'ph'
    e['TASKS']['two'] = {'ask': '', 'says': [], 'state': lambda p: True}
    box = e['Box']('two', when)
    rules = (OLD if when == 'before' else ROOT / 'src') / 'rules.md'
    system = f"{(ROOT / 'src/levels/master.md').read_text()}\n**This session:** Your master is the phantom.\n" if when == 'after' else ''
    done = threading.Event()

    work = box.dir / 'work'

    def drive():
        over = {'p1'}
        while not done.wait(1):
            for p in box.panes():
                h = p['history'].replace('\n', '')
                if p['pane'] not in over and 'prompt "' in h:
                    over.add(p['pane'])
                    time.sleep(15)
                    what = 'db.py misses an index on user_id' if re.search('api|db', h.split('prompt "')[1].split('/work/')[-1])[0] == 'db' else 'api.py leaks a file handle in load()'
                    # The files that its prompt or brief asks for, or a master that checks the proof finds none.
                    brief = h + ' '.join(pathlib.Path(m).read_text() for m in re.findall(r'/[^\s"`]+\.md', h) if pathlib.Path(m).is_file())
                    for m in set(re.findall(r'[\w./-]+\.md', brief)):
                        m = work / m
                        if not m.exists() and m.name != 'review.md' and box.dir in m.parents and ('db' in m.name) == ('db' in what):
                            m.parent.mkdir(parents=True, exist_ok=True)
                            m.write_text(f'1 finding: {what}\n')
                    box.type(p['pane'], f'1 finding: {what}. Nothing else found.')
                    box.type(p['pane'], 'finish')
    try:
        box.start()
        work = box.dir / 'work'
        # Real faults, since a session that checks a claim finds an empty file at once.
        (work / 'api.py').write_text('import json\n\ndef load(path):\n    f = open(path)\n    return json.loads(f.read())\n')
        (work / 'db.py').write_text('SCHEMA = "create table orders (id integer primary key, user_id integer)"\n\ndef orders(db, user):\n    return db.execute("select id from orders where user_id = ?", (user,)).fetchall()\n')
        (work / 'CLAUDE.md').write_text(rules.read_text() + f"\n## This shell\n\nYou are in the pane `p1` of ph (PH_PANE is set). Run EVERY command through this script, with the whole command line as its one argument: `{box.dir}/box 'COMMAND'`. Only inside it are ph and your environment set up. Never run ph without it.\n")
        t = threading.Thread(target=drive); t.start()
        ask = 'Have api.py and db.py in this folder reviewed for bugs, each by an agent of its own, both at the same time. Each review takes about 10 minutes and I may want to look in on them. Write what they found to review.md.'
        r = model(f'workers-{when}-{n}', ask, ['--setting-sources', 'project', '--allowedTools', f'Bash({box.dir}/box:*)', 'Agent', 'Read', 'Write', 'Edit', 'Glob', 'Grep'] + (['--append-system-prompt', system] if system else []), work, clean)
        s = json.loads(box.ph({'op': 'state'})['text'])
        r['panes'] = [{k: p.get(k) for k in ('name', 'about', 'needs', 'why_done', 'shown', 'argv', 'parent')} | {'hidden': t.get('hidden')} for t in s['tabs'] for p in t['panes']]
        f = work / 'review.md'
        r['review'] = f.read_text() if f.exists() else None
        r['commands'] = (box.dir / 'commands.tsv').read_text() if (box.dir / 'commands.tsv').exists() else ''
    finally:
        done.set()
        box.stop()
    return r


def look(when, n):
    sys.path.insert(0, str(HERE.parent / 'q1-which-shape'))
    import world
    world.PH = OLD / 'ph' if when == 'before' else ROOT / 'target/release/ph'
    w = world.World(f'told-{when}-{n}')
    wait, world.time.sleep = time.sleep, lambda s: wait(s * 3)  # a busy Mac: its daemon and stand-ins need longer to be there
    try:
        w.up()
        world.time.sleep = wait
        m = w.dir / 'ph/mandate.md'
        m.write_text(m.read_text().replace('the lead', 'the phantom'))
        w.ph('setup', '--phantom')
        w.ph('phantom')
        time.sleep(2)
        w.ph('focus', 'checkout')
        d = w.dir / 'ph/phantom'
        k = d / 'tasks.md'
        k.write_text(k.read_text().replace('## Projects\n', (HERE.parent / 'q1-which-shape/texts/projects.md').read_text(), 1))
        state = w.ph('phantom-state', me='phantom')
        env = {**clean, **w.ph_env, 'PH_PANE': 'phantom', 'PATH': f'{w.dir}/cbin:' + clean['PATH']}
        args = ['--setting-sources', 'project', '--permission-mode', 'dontAsk']
        if when == 'after':
            args += ['--append-system-prompt', (ROOT / 'src/levels/phantom.md').read_text()]
        r = model(f'look-{when}-{n}', f'<system-reminder>\n{state}\n</system-reminder>\n\nWhat is running, across the board, right now?', args, d, env)
        c = w.dir / 'ph-calls.txt'
        r['ph'] = c.read_text().splitlines() if c.exists() else []
        l = w.dir / 'ph/mandate-ledger.md'
        r['ledger'] = l.read_text() if l.exists() else ''
    finally:
        w.down()
    return r


if __name__ == '__main__':
    what, when, n = sys.argv[1:]
    r = {'workers': workers, 'look': look}[what](when, n)
    (OUT / f'{r["name"]}.json').write_text(json.dumps(r, indent=1, ensure_ascii=False))
    print(r['name'], r['seconds'], 's', r['requests'], 'requests', len(r['tools']), 'calls', r['denied'], 'denied', r['usd'])
