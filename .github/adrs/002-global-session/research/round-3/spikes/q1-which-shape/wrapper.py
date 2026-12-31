"""Candidate (c): version A, `ph harness`, built with wrapper-with-tools.patch. python3 wrapper.py PASS [REQUEST ...]"""
import json, sys, time
import mind, run, world
from world import HERE, ROOT, World

world.PH = ROOT / 'tmp/bin/ph-wrapper'


def start(w):
    if run.state(w) != 'gone':
        w.ph('close', 'lead')
    w.ph('lead')
    for _ in range(40):
        time.sleep(.5)
        if run.state(w) == 'idle':
            break
    w.ph('focus', 'checkout')
    time.sleep(3)  # its first words


def said(w):
    return ''.join(f.read_text() for f in sorted((w.dir / 'ph/lead/days').glob('*.md')))


def ask(w, n):
    lines = lambda f: f.read_text().splitlines() if f.exists() else []
    calls, m = w.dir / 'ph-calls.txt', w.dir / 'mind.jsonl'
    b_calls, b_mind, b_said = len(lines(calls)), len(lines(m)), len(said(w))
    w.ph('send', 'lead', run.ASK[n])
    time.sleep(.5)
    w.ph('send', 'lead', '--key', 'Enter')
    began, quiet = time.time(), 0
    while time.time() - began < 500 and quiet < 5:
        time.sleep(1)
        quiet = quiet + 1 if len(lines(m)) > b_mind and run.state(w) != 'working' else 0
    last = json.loads(lines(m)[-1])['at'] if len(lines(m)) > b_mind else time.time()
    run.save(w, n, {'answer': said(w)[b_said:], 'seconds': round(last - began, 1), **mind.spent(w, b_mind), 'ph': lines(calls)[b_calls:]})


if __name__ == '__main__':
    pas, ns = sys.argv[1], [int(x) for x in sys.argv[2:]] or [1, 2, 3, 4, 5, 6]
    model, spike = ('opus', 'r3-q1-opus') if pas.startswith('opus') else ('sonnet', 'r3-q1-c')
    w = World('c' + pas)
    w.daemon_env['PH_LEAD_MIND'] = f'{sys.executable} {HERE}/mind.py {w.name} {spike} {model}'
    w.up()
    try:
        lead = w.dir / 'ph/lead'
        (lead / 'days').mkdir(parents=True, exist_ok=True)
        (lead / 'tasks.md').write_text('# Tasks\n\n' + (HERE / 'texts/projects.md').read_text() + '\n## Now\n\n## Next\n\n## Waits for you\n\n## Done\n')
        w.ph('lead', f"cmd={world.PH} harness")
        start(w)
        for n in ns:
            if n == 6:
                start(w)
            ask(w, n)
    finally:
        w.down()
