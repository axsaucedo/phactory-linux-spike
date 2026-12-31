"""The wrapper as it is in ph, with its tools, on request 1 of the comparison in ../q1-which-shape: python3 run.py PASS
The world is that of ../b-as-built, so nothing is added to its page of text but the main session of each project in tasks.md.
Each call of the real `claude -p` is a line in runs.txt here, 6 at most. The answer and what it did go to tmp/r/wrapperPASS.json."""
import json, pathlib, runpy, shutil, sys, time
HERE = pathlib.Path(__file__).resolve().parent
built = runpy.run_path(str(HERE.parent / 'b-as-built/run.py'))
world, run, ROOT, OLD = built['world'], built['run'], built['ROOT'], built['OLD']
(ROOT / 'tmp/bin').mkdir(parents=True, exist_ok=True)
shutil.copy(ROOT / 'target/release/ph', ROOT / 'tmp/bin/ph')
w = world.World('wrapper' + sys.argv[1])
mind = w.dir.parent / f'mind-{w.name}.sh'
mind.parent.mkdir(parents=True, exist_ok=True)
mind.write_text(f'''#!/bin/bash
unset CLAUDE_CONFIG_DIR CODEX_HOME; export PATH='{w.dir}/cbin:{w.env['PATH']}'
[ "$1" = auth ] && exec claude "$@"
[ $(cat {HERE}/runs.txt 2>/dev/null | wc -l) -lt 6 ] || exit 1
echo "$(date -u +%H:%M:%S) {w.name} sonnet" >> {HERE}/runs.txt
claude "$@" | tee -a {w.dir}/mind.jsonl
''')
mind.chmod(0o755)
w.daemon_env['PH_LEAD_MIND'] = str(mind)
w.up()
try:
    lead = w.dir / 'ph/phantom'
    w.ph('phantom', 'wrapper')
    w.ph('phantom')
    for _ in range(40):
        time.sleep(.5)
        if run['state'](w) == 'idle':
            break
    k = lead / 'tasks.md'
    k.write_text(k.read_text().replace('## Projects\n', (OLD / 'texts/projects.md').read_text(), 1))
    w.ph('focus', 'checkout')
    time.sleep(4)
    w.ph('send', 'phantom', run['ASK'][1])
    time.sleep(.5)
    w.ph('send', 'phantom', '--key', 'Enter')
    began, quiet = time.time(), 0
    while time.time() - began < 420 and quiet < 6:
        time.sleep(1)
        quiet = quiet + 1 if time.time() - began > 5 and run['state'](w) != 'working' else 0
    calls = [v for v in map(json.loads, (w.dir / 'mind.jsonl').read_text().splitlines()) if v.get('type') == 'result']
    ledger = w.dir / 'ph/mandate-ledger.md'
    d = {'seconds': round(time.time() - began - 6), 'runs': len(calls), 'turns': sum(c['num_turns'] for c in calls), 'usd': sum(c['total_cost_usd'] for c in calls), 'denied': [c.get('permission_denials') for c in calls],
         'log': w.ph('phantom', 'log'), 'screen': w.ph('read', 'phantom', '--history'), 'ledger': ledger.read_text() if ledger.exists() else '', 'ls': json.loads(w.ph('ls', '--json'))}
    (ROOT / 'tmp/r').mkdir(parents=True, exist_ok=True)
    (ROOT / f'tmp/r/{w.name}.json').write_text(json.dumps(d, indent=1, ensure_ascii=False))
    print({x: d[x] for x in ('seconds', 'runs', 'turns', 'usd', 'denied')})
    print(d['log'], '\nLEDGER', d['ledger'])
finally:
    w.down()
