"""python3 table.py [PASS ...]: what each request cost, from tmp/r. With -v also each answer."""
import json, sys
from world import ROOT
R = ROOT / 'tmp/r'
v = '-v' in sys.argv
for d in sorted(p for p in R.iterdir() if p.is_dir() and (len(sys.argv) - v < 2 or p.name in sys.argv)):
    tot = {}
    for f in sorted(d.glob('?.json')):
        x = json.loads(f.read_text()); u = x['usage']
        new = u.get('input', 0) + u.get('written', 0)
        row = {'s': x['seconds'], 'asks': x['turns'], 'runs': x.get('runs', 1), 'ph': len(x['ph']), 'new': new, 'cached': u.get('read', 0), 'out': u.get('output', 0), 'usd': x['usd'], 'refused': len(x.get('denied') or [])}
        for k, n in row.items():
            tot[k] = tot.get(k, 0) + n
        print(f'{d.name:12} {f.stem}', ' '.join(f'{k} {n:.3f}' if k == 'usd' else f'{k} {n:.0f}' for k, n in row.items()))
        if v:
            print(x['answer'], '\nLEDGER', x['ledger'][-300:], '\nREFUSED', x.get('denied'), '\nPH', [c[9:80] for c in x['ph']], '\n')
            if f.stem == '3':
                print('TABS', x['tabs'])
    print(f'{d.name:12} all', ' '.join(f'{k} {n:.3f}' if k == 'usd' else f'{k} {n:.0f}' for k, n in tot.items()))
