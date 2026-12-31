#!/usr/bin/env python3
"""Which workflows a change of ph touches, for `make fast`. Nobody keeps a list: `make fast-map` runs all workflows with a ph that counts how
often each of its lines ran, and this keeps the counts beside a copy of the sources.

    choose.py begin           before that run: what the sources, the workflows and the test tools are
    choose.py learn PROGRAM   after that run: from its counts to tmp/trace/ran.pickle
    choose.py                 the names for the change since then, and on stderr why, and what no workflow runs"""
import difflib, hashlib, json, os, pathlib, pickle, re, shutil, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
ROOT = pathlib.Path(__file__).resolve().parents[2]; T = ROOT / 'tmp/trace'; MOST = int(os.environ.get('MOST', 30))
SLOW = 4000  # ms in the whole run, with 16 at once: these come after the others, so that the first answer is there in seconds
# What is no source of ph and no workflow, but is built into ph, or is what workflows run with.
ALL = ('tools/runner', 'tools/fast', 'Cargo.toml', 'Cargo.lock', 'build.rs', 'rust-toolchain.toml', 'Makefile', 'shader', 'shell', 'plugin-list',
       'plugins', 'shipped', 'helper', 'tests/recorded', 'tools/demo')

def tools():
    """What the test tools and the build are now. They are no part of ph, so no count says whom a change of them touches."""
    all = subprocess.run(['git', '-C', str(ROOT), 'ls-files', '-zco', '--exclude-standard', *ALL], capture_output=True, text=True, check=True).stdout.split('\0')
    return {f: hashlib.sha256((ROOT / f).read_bytes()).hexdigest() for f in all if (ROOT / f).is_file()}

def times(run):
    # One whose runner died has none.
    return {r['name']: r['ms'] for r in next(v for v in json.loads(run.read_text()).values() if isinstance(v, list)) if r.get('ms')}

def begin():
    """The run takes minutes, in the background. What is changed meanwhile was not in it, so it has to count as a change later."""
    shutil.rmtree(T / 'next', ignore_errors=True); shutil.copytree(ROOT / 'src', T / 'next/src')
    (T / 'next/workflows.json').write_text(json.dumps({f.stem: f.read_text() for f in (ROOT / 'tests/workflows').glob('*.wf')}))
    (T / 'next/tools.json').write_text(json.dumps(tools()))

def learn(program):
    # n10 tries the runner itself with a workflow of its own.
    names = sorted({f.name.rsplit('-', 1)[0] for f in (T / 'raw').glob('*.profraw')} & {f.stem for f in (ROOT / 'tests/workflows').glob('*.wf')})
    def one(name):
        data = T / 'raw' / (name + '.profdata')
        subprocess.run(['xcrun', 'llvm-profdata', 'merge', '-sparse', *map(str, (T / 'raw').glob(name + '-*.profraw')), '-o', str(data)], check=True, capture_output=True)
        out = subprocess.run(['xcrun', 'llvm-cov', 'export', program, '-instr-profile=' + str(data), '-format=lcov'], check=True, capture_output=True, text=True).stdout
        ran, file, code = {}, None, set()
        for l in out.splitlines():
            if l.startswith('SF:'): file = os.path.relpath(os.path.realpath(l[3:]), ROOT)
            elif l.startswith('DA:') and file.startswith('src/'):
                n, c = l[3:].split(',')[:2]; code.add((file, int(n)))
                if c != '0': ran[file, int(n)] = int(c)
        return name, ran, code
    lines, codes = {}, set()
    with ThreadPoolExecutor(8) as ex:
        for i, (name, ran, code) in enumerate(ex.map(one, names)):
            # Each of them starts a ph. Counts that stayed 0 would choose nothing, and that would look like a change that touches nothing.
            if not any(f == 'src/server.rs' for f, _ in ran): sys.exit('%s has counted no start of ph: this trace is good for nothing' % name)
            codes |= code
            for (f, n), c in ran.items(): lines.setdefault(f, {}).setdefault(n, []).append((i, c))
    took = times(ROOT / 'tmp/fast.json')
    was = json.loads((T / 'next/tools.json').read_text())
    shutil.rmtree(T / 'src', ignore_errors=True); (T / 'next/src').rename(T / 'src'); (T / 'next/workflows.json').replace(T / 'workflows.json')
    # So many lines of ph does a workflow run in all: the fewer, the more it is about the ones that it runs.
    much = {}
    for f in lines.values():
        for ran in f.values():
            for i, _ in ran: much[i] = much.get(i, 0) + 1
    # A file for each source, since a change touches few of them and this is read each time.
    shutil.rmtree(T / 'ran', ignore_errors=True)
    for f, ran in lines.items():
        to = T / 'ran' / (f + '.pickle'); to.parent.mkdir(parents=True, exist_ok=True)
        to.write_bytes(pickle.dumps({'lines': {n: [i for i, _ in w] for n, w in ran.items()}, 'code': {n for g, n in codes if g == f}}))
    (T / 'ran.pickle').write_bytes(pickle.dumps({'names': names, 'took': took, 'much': much, 'tools': was}))
    all = len(list((ROOT / 'tests/workflows').glob('*.wf'))); print('%d of %d workflows, %d lines of ph that at least one of them runs' % (len(names), all, sum(map(len, lines.values()))))
    return len(names) != all

def function(old, n):
    """The lines of the function around line n, by its indentation."""
    head = next((i for i in range(min(n, len(old)) - 1, -1, -1) if re.match(r'\s*(pub(\(\w+\))? )?(unsafe |const )*fn ', old[i])), None)
    if head is None: return range(0)
    pad = re.match(r'\s*', old[head])[0]; end = next((i for i in range(head, len(old)) if old[i].rstrip() == pad + '}'), head)
    return range(head + 1, end + 2) if end + 1 >= n else range(0)

def words(text):
    return {w.lower().rstrip('s') for w in re.findall(r'[A-Za-z]{4,}', text)}

def about(old, n, file):
    """What the function around line n is about, in its own words: its name, the comment over it and its file."""
    f = function(old, n); head = (f[0] if f else n) - 1; top = head
    while top > 0 and old[top - 1].strip().startswith(('///', '//', '#[')): top -= 1
    return words(' '.join(old[top:head + 1]) + ' ' + pathlib.Path(file).stem)

def main():
    say = lambda *a: print(*a, file=sys.stderr)
    if not (T / 'ran.pickle').exists(): say('no map yet: make fast-map, or name the workflows with ONLY='); return 2
    with open(T / 'ran.pickle', 'rb') as f: m = pickle.load(f)
    names, took, much = m['names'], m['took'], m['much']; chosen, blind = {}, []
    there = {i for i, n in enumerate(names) if (ROOT / 'tests/workflows' / (n + '.wf')).exists()}
    # How long each takes is best known from the last make test-all, whose ph does not count its lines.
    if (all := ROOT / 'tmp/test.json').exists(): took = {**took, **times(all)}
    before = json.loads((T / 'workflows.json').read_text())
    if len(names) < len(before): say('the map knows only %d of %d workflows (make fast-map makes it anew)' % (len(names), len(before)))
    for f in sorted((ROOT / 'tests/workflows').glob('*.wf')):
        if before.get(f.stem) != f.read_text(): chosen[f.stem] = 'its own text'
    def ran(f):
        p = T / 'ran' / (f + '.pickle'); r = pickle.loads(p.read_bytes()) if p.exists() else {'lines': {}, 'code': set()}
        # One that was deleted or renamed since then plays nothing.
        return {'lines': {n: left for n, w in r['lines'].items() if (left := [i for i in w if i in there])}, 'code': r['code']}
    hunks = []
    for f in sorted({p.relative_to(ROOT) for p in (ROOT / 'src').rglob('*') if p.is_file()} | {pathlib.Path('src') / p.relative_to(T / 'src') for p in (T / 'src').rglob('*') if p.is_file()}):
        a, b = T / f, ROOT / f; read = lambda p: p.read_text().splitlines() if p.exists() else []
        if a.exists() and b.exists() and a.read_bytes() == b.read_bytes(): continue
        if f.suffix != '.rs': blind.append('%s: it is no code' % f); continue
        old, new = read(a), read(b)
        for tag, i, j, k, l in difflib.SequenceMatcher(None, old, new, autojunk=False).get_opcodes():
            code = lambda ls: [x for x in ls if x.strip() and not x.strip().startswith('//')]
            if tag != 'equal' and (code(old[i:j]) or code(new[k:l])): hunks.append((str(f), old, i, j))
    best = lambda ws: sorted(ws, key=lambda w: (much[w], took.get(names[w], 0)))
    # What each workflow is about: its name and the comment at its top.
    often, topics = {}, []
    def topic():
        if not topics:
            topics.extend(words(n + ' ' + ' '.join(l for l in before.get(n, '').splitlines() if l.startswith(('#', 'ref:')))) for n in names)
            for t in topics:
                for w in t: often[w] = often.get(w, 0) + 1
        return topics
    taken, more, extra = set(), [], {}
    for f, old, i, j in hunks:
        r = ran(f); here = r['lines']; code = r['code']; at = '%s:%d' % (f, i + 1)
        rows = [set(here[n]) for n in (range(i + 1, j + 1) if j > i else range(i, i + 2)) if n in here]; how = 'runs the changed line'
        if not rows: rows, how = [{w for n in function(old, i + 1) for w in here.get(n, [])}], 'runs the function around it'
        if not any(rows):
            # A constant runs nowhere: who changes it changes the lines that use its name.
            for pub, name in {n for l in old[i:j] for n in re.findall(r'^\s*(pub(?:\(\w+\))? )?(?:const|static) (\w+)', l)}:
                how = 'uses %s' % name
                for p in sorted((T / 'src').rglob('*.rs')) if pub else [T / f]:
                    g = str(pathlib.Path('src') / p.relative_to(T / 'src')); uses = [n for n, l in enumerate(p.read_text().splitlines(), 1) if re.search(r'\b%s\b' % name, l)]
                    if uses: rows += [set(ran(g)['lines'].get(n, [])) for n in uses]
            rows = [r for r in rows if r] or [set()]
        hit = set().union(*rows)
        if not hit: blind.append(at); continue
        if lost := [n for n in range(i + 1, j + 1) if n in code and n not in here]: blind.append('%s:%s' % (f, ', '.join(map(str, lost))))
        # One at least for each changed line, and then more of those that touch the change at all.
        for r in rows:
            if not taken & r: taken.add(best(r)[0]); chosen.setdefault(names[best(r)[0]], '%s, %s' % (at, how))
        more.append((at, how, best(hit)))
        if len(hit) > MOST:
            # Of a line that most of them run, the lines say too little: some more, by the words of the changed function.
            mine = about(old, i + 1, f); near = sorted((w for w in hit if mine & topic()[w]), key=lambda w: -sum(1 / often[x] for x in mine & topic()[w]))
            for w in near[:MOST // 3]: extra.setdefault(names[w], '%s, by its words' % at)
    left = set().union(*(set(h) for _, _, h in more)) if more else set()
    for n in range(MOST):
        for at, how, h in more:
            if n < len(h) and len(taken) < MOST: taken.add(h[n]); chosen.setdefault(names[h[n]], '%s, %s' % (at, how))
    for w, why in list(extra.items())[:MOST // 2]: chosen.setdefault(w, why)
    left = {names[w] for w in left} - set(chosen)
    now = tools(); moved = sorted(f for f in now.keys() | m['tools'].keys() if now.get(f) != m['tools'].get(f))
    if moved: say('the test tools or the build have changed (%s): only all workflows can say what that does (make test-all)' % ', '.join(moved[:4]))
    if blind: say('NO WORKFLOW RUNS THIS, so nothing here checks it:'); [say('   ', b) for b in blind]
    for w, why in chosen.items(): say('  %-40s %s' % (w, why))
    if left: say('%d more run a changed line too: they are left for the background (make test-all)' % len(left))
    if not chosen:
        if not moved: say('nothing that a workflow runs has changed since the trace')
        return 3 if blind or moved else 0
    slow = lambda n: took.get(n, 0) > SLOW
    for wave in (False, True): print(','.join(sorted(n for n in chosen if slow(n) == wave)))
    return 0

if __name__ == '__main__': sys.exit(learn(sys.argv[2]) if sys.argv[1:2] == ['learn'] else begin() if sys.argv[1:2] == ['begin'] else main())
