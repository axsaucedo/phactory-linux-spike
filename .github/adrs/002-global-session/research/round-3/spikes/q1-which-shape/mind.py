"""One counted call of `claude -p` for the candidates that think through it: (c), and both of (d).
As a program it stands in for `claude` in version A (PH_LEAD_MIND): mind.py WORLD SPIKE MODEL ARGS..., the prompt on stdin."""
import json, pathlib, subprocess, sys, time
import run
from world import World


def call(w, spike, what, args, prompt, model='sonnet', env=None, cwd=None):
    e = {**w.env, 'PATH': f'{w.dir}/cbin:' + w.env['PATH'], 'PH_PANE': 'lead', 'CLAUDE_CODE_DISABLE_AUTO_MEMORY': '1', **(env or {})}
    cmd = ['claude', '-p', '--model', model, '--output-format', 'json', *args]

    def go():
        t = time.time()
        r = subprocess.run(cmd, input=prompt, capture_output=True, text=True, timeout=400, cwd=cwd or w.dir / 'ph', env=e)
        return r, time.time() - t
    r, took = run.counted(spike, what, go)
    v = json.loads(r.stdout)
    u = v['usage']
    with (w.dir / 'mind.jsonl').open('a') as f:
        f.write(json.dumps({'at': time.time(), 'seconds': took, 'turns': v['num_turns'], 'usage': {'input': u['input_tokens'], 'written': u['cache_creation_input_tokens'], 'read': u['cache_read_input_tokens'], 'output': u['output_tokens']}, 'usd': v['total_cost_usd'], 'denied': v.get('permission_denials'), 'answer': v.get('structured_output') or v.get('result'), 'prompt': len(prompt)}) + '\n')
    return r.stdout, v


def spent(w, since):
    """What the calls after line `since` cost together."""
    f = w.dir / 'mind.jsonl'
    c = [json.loads(l) for l in f.read_text().splitlines()[since:]] if f.exists() else []
    return {'usage': {k: sum(x['usage'][k] for x in c) for k in ('input', 'written', 'read', 'output')}, 'usd': sum(x['usd'] for x in c), 'turns': sum(x['turns'] for x in c), 'runs': len(c), 'denied': [d for x in c for d in x['denied'] or []]}


if __name__ == '__main__':
    name, spike, model, args = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
    w = World(name)
    if args[0] == 'auth':
        raise SystemExit(subprocess.run(['claude', *args], env=w.env).returncode)
    # Its own options stay as version A gives them, but for those that call() sets.
    for x in ('-p', '--model', '--output-format'):
        i = args.index(x)
        del args[i:i + (1 if x == '-p' else 2)]
    args += ['--settings', json.dumps({'claudeMdExcludes': run.OUT})]
    print(call(w, spike, f'{name} {model}', args, sys.stdin.read(), model, cwd=w.dir / 'ph/lead')[0])
