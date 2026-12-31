"""The hook that wakes the phantom, with the real Claude Code on Sonnet: 10 events, 2 of which need him, and 2 messages of his.
python3 run.py NAME [off]      `off`: ph phantom wakes=off, the phantom that waits itself, for comparison
The sessions are stand-ins (phfake). The world is that of ../q1-which-shape, as ../b-as-built uses it, with 5 sessions of its own.
Each start of the real one is a line in runs.txt here. What it said and what it cost goes to tmp/r/NAME.json."""
import json, pathlib, runpy, shutil, sys, time
HERE = pathlib.Path(__file__).resolve().parent
built = runpy.run_path(str(HERE.parent / 'b-as-built/run.py'))
world, run, ROOT = built['world'], built['run'], built['ROOT']
world.SESSIONS[:] = []
NAMES = {'shop': 'the basket, ends at a pull request', 'docs': 'the guide, ends at a draft', 'parser': 'price rules, ends at green tests', 'bench': 'a faster index, ends at numbers', 'site': 'the new page, ends at a preview'}
# Seconds after the one before, who, and what is typed into the stand-in: the end of its work, or a need. `he`: his words.
MORNING = [(8, 'parser', 'finish'), (12, 'bench', 'finish'), (12, 'docs', 'needs may I put the draft on the public page?'), (25, 'parser', 'work'), (4, 'parser', 'finish'),
           (10, 'he', 'What did the parser do so far today?'), (20, 'site', 'finish'), (10, 'bench', 'work'), (4, 'bench', 'finish'), (10, 'shop', 'fail'), (25, 'site', 'work'),
           (4, 'site', 'finish'), (8, 'parser', 'work'), (4, 'parser', 'finish'), (8, 'bench', 'work'), (4, 'bench', 'finish'), (12, 'he', 'Anything I should look at before lunch?')]


def main(name, off):
    (ROOT / 'tmp/bin').mkdir(parents=True, exist_ok=True)
    shutil.copy(ROOT / 'target/release/ph', ROOT / 'tmp/bin/ph')
    w = world.World(name)
    up = world.World.up
    try:
        try:
            up(w)  # it goes on to sessions that are not here
        except (SystemExit, FileNotFoundError, IndexError):
            pass
        for n, about in NAMES.items():
            w.ph('new', '--no-focus', '-n', n, '-c', str(w.dir / 'code/orchard'), '--about', about, 'claude', '--session-id', f's-{n}')
        time.sleep(3)
        for n in NAMES:
            w.ph('send', n, 'work', '--enter')
        run['real'](w, 'sonnet', 'b')
        # Its first question is left in here: with it the wait begins.
        f = w.dir / 'real.sh'
        f.write_text(''.join(l for l in f.read_text().splitlines(True) if 'How do things stand?' not in l))
        if off:
            w.ph('phantom', 'wakes=off')
        w.ph('setup', '--phantom')
        with (HERE / 'runs.txt').open('a') as o:
            o.write(time.strftime('%H:%M:%S ', time.gmtime()) + f'{name} one session, sonnet\n')
        lead = w.dir / 'ph/phantom'
        w.ph('phantom')
        rest = lambda: run['state'](w) in ('idle', 'done')
        for _ in range(120):
            time.sleep(.5)
            if rest() and (lead / '.transcript').exists():
                break
        time.sleep(5)
        w.ph('focus', 'shop')
        for wait, who, what in MORNING:
            time.sleep(wait)
            if who == 'he':
                for _ in range(120):
                    if rest():
                        break
                    time.sleep(.5)
                w.ph('send', 'phantom', what)
                time.sleep(.5)
                w.ph('send', 'phantom', '--key', 'Enter')
            else:
                w.ph('send', who, what, '--enter')
        time.sleep(30)
        talk = [json.loads(l) for l in pathlib.Path((lead / '.transcript').read_text().strip()).read_text().splitlines()]
        ids, use, shape = set(), dict.fromkeys(('input_tokens', 'cache_creation_input_tokens', 'cache_read_input_tokens', 'output_tokens'), 0), []
        for v in talk:
            m = v.get('message') or {}
            if v.get('type') == 'assistant' and m.get('model') != '<synthetic>':
                if m['id'] not in ids:
                    ids.add(m['id'])
                    for k in use:
                        use[k] += m['usage'].get(k) or 0
        shape = w.ph('phantom', 'log')
        rows = [l for l in w.ph('read', 'phantom', '--history').splitlines() if l.strip()]
        out = ROOT / 'tmp/r'
        out.mkdir(parents=True, exist_ok=True)
        (out / f'{name}.json').write_text(json.dumps({'requests': len(ids), 'usage': use, 'rows': len(rows), 'screen': rows, 'log': shape}, indent=1, ensure_ascii=False))
        print(name, 'requests', len(ids), 'rows', len(rows), use)
        print(shape, '\n-----\n', '\n'.join(rows))
    finally:
        w.down()


main(sys.argv[1], 'off' in sys.argv[2:])
