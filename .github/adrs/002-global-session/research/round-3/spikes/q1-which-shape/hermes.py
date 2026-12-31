"""Candidate (d), Hermes 1.1.1 in a container, with Claude behind a stand-in on 127.0.0.1. python3 hermes.py PASS [REQUEST ...]
The stand-in speaks the OpenAI chat format to Hermes and asks `claude -p`, with no tools, for each next message: one counted run
for each step of Hermes' own loop. The same server is the bridge by which `ph` in the container reaches the ph of this trial."""
import http.server, json, pathlib, subprocess, sys, threading, time
import mind, run
from world import HERE, World
from own import MAY

PORT, BOX = 41871, 'r3q1-hermes'
DOCKER = ['docker', '--context', 'colima-r3q4']
# Of Hermes' tools those that this work can need. The others are for browsers, pictures and connections.
WANT = ('terminal', 'read_file', 'search_files', 'write_file', 'patch', 'memory', 'delegate_task')
SCHEMA = {'type': 'object', 'required': ['text', 'calls'], 'additionalProperties': False, 'properties': {'text': {'type': 'string'}, 'calls': {
    'type': 'array', 'items': {'type': 'object', 'required': ['tool', 'input'], 'additionalProperties': False, 'properties': {'tool': {'enum': list(WANT)}, 'input': {'type': 'object'}}}}}}
w = model = spike = None
errors = []


def text_of(m):
    c = m.get('content') or ''
    return c if isinstance(c, str) else ' '.join(p.get('text', '') for p in c)


def think(body):
    tools = [t['function'] for t in body['tools'] if t['function']['name'] in WANT]
    system = '\n\n'.join(text_of(m) for m in body['messages'] if m['role'] == 'system')
    system += ('\n\n# How you answer\n\nYou are the model inside an agent program. Give its next assistant message as JSON: `calls` for the tools you want run now, or an empty list to '
               'end your turn with `text`. Each step is dear, so put all calls that do not need each other into one message.\n\nThe tools:\n' + json.dumps(tools))
    talk = '\n\n'.join(f"[{m['role']}] {text_of(m)}" + (f"\n[calls] {json.dumps([c['function'] for c in m['tool_calls']])}" if m.get('tool_calls') else '') for m in body['messages'] if m['role'] != 'system')
    args = ['--tools', '', '--setting-sources', '', '--strict-mcp-config', '--no-session-persistence', '--json-schema', json.dumps(SCHEMA), '--system-prompt', system]
    return mind.call(w, spike, f'{w.name} {model}', args, talk + '\n\n[assistant]', model)[1]['structured_output']


class H(http.server.BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'

    def log_message(self, *_):
        pass

    def reply(self, body, kind='application/json', code=200):
        self.send_response(code); self.send_header('content-type', kind); self.send_header('content-length', str(len(body))); self.end_headers(); self.wfile.write(body)

    def do_GET(self):
        self.reply(json.dumps({'object': 'list', 'data': [{'id': 'scripted', 'object': 'model', 'context_length': 200000}]}).encode())

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get('content-length') or 0)) or b'{}')
        if self.path == '/ph':
            if not body or body[0] not in MAY:
                return self.reply(json.dumps({'out': '', 'err': 'refused: only ' + ', '.join(sorted(MAY)) + '\n', 'code': 1}).encode())
            r = subprocess.run([str(w.dir / 'cbin/ph'), *body], env={**w.env, 'PH_PANE': 'lead'}, capture_output=True, text=True, timeout=100, cwd=w.dir / 'ph/lead')
            return self.reply(json.dumps({'out': r.stdout, 'err': r.stderr, 'code': r.returncode}).encode())
        if not self.path.endswith('/chat/completions'):
            return self.reply(b'{}', code=404)
        try:
            a = think(body) if body.get('tools') else {'text': 'The sessions of the owner', 'calls': []}
        except BaseException as e:
            errors.append(repr(e))
            a = {'text': f'(the stand-in could not ask the model: {e})', 'calls': []}
        n = time.time_ns()
        calls = [{'index': i, 'id': f'call_{n}_{i}', 'type': 'function', 'function': {'name': c['tool'], 'arguments': json.dumps(c['input'])}} for i, c in enumerate(a['calls'])]
        with (w.dir / 'hermes.jsonl').open('a') as f:
            f.write(json.dumps({'tools': bool(body.get('tools')), 'messages': body['messages'][-6:], 'answer': a}) + '\n')
        message = {'role': 'assistant', 'content': a['text'] or None, **({'tool_calls': calls} if calls else {})}
        base, stop = {'id': f'c{n}', 'created': int(time.time()), 'model': 'scripted'}, 'tool_calls' if calls else 'stop'
        use = {'prompt_tokens': len(json.dumps(body)) // 4, 'completion_tokens': 100, 'total_tokens': len(json.dumps(body)) // 4 + 100}
        try:
            if not body.get('stream'):
                return self.reply(json.dumps({**base, 'object': 'chat.completion', 'choices': [{'index': 0, 'message': message, 'finish_reason': stop}], 'usage': use}).encode())
            base['object'] = 'chat.completion.chunk'
            chunks = [{**base, 'choices': [{'index': 0, 'delta': message, 'finish_reason': None}]}, {**base, 'choices': [{'index': 0, 'delta': {}, 'finish_reason': stop}]}, {**base, 'choices': [], 'usage': use}]
            self.reply((''.join('data: %s\n\n' % json.dumps(c) for c in chunks) + 'data: [DONE]\n\n').encode(), 'text/event-stream')
        except (BrokenPipeError, ConnectionResetError):
            pass


def docker(*a, **k):
    return subprocess.run([*DOCKER, *a], capture_output=True, text=True, timeout=500, **k)


def main(pas, ns):
    global w, model, spike
    model, spike = ('opus', 'r3-q1-opus') if pas.startswith('opus') else ('sonnet', 'r3-q1-d')
    w = World('hermes' + pas)
    w.up()
    server = http.server.ThreadingHTTPServer(('127.0.0.1', PORT), H)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        # Version B's page and notes as `run.py` makes them, under the name that Hermes reads, with its own words for the shell.
        lead = run.setup('b', w)
        t = (lead / 'CLAUDE.md').read_text().replace('set `run_in_background` on the tool', "use your terminal tool's own option")
        (lead / 'AGENTS.md').write_text(t.replace('with the Write tool', 'with `write_file`').replace('Look at files with Read', 'Look at files with `read_file`') + f'\nYour own files (rules.md, tasks.md, log.md) are in {lead}. Read tasks.md and rules.md first in a new conversation: nobody gives you the state, so ask ph for it.\n')
        (lead / 'CLAUDE.md').unlink()
        run.dummy_lead(w, lead)
        docker('rm', '-f', BOX)
        r = docker('run', '-d', '--name', BOX, '--dns', '127.0.0.1', '--add-host', 'host.docker.internal:192.168.5.2', '-e', f'PH_BRIDGE=http://host.docker.internal:{PORT}/ph', '--entrypoint', 'sleep', 'r3-hermes', '7200')
        if r.returncode:
            raise SystemExit(r.stderr)
        docker('exec', '-u', 'root', BOX, 'mkdir', '-p', str(w.dir / 'ph'), '/home/agent/.hermes')
        for a, b in ((w.dir / 'code', w.dir), (lead, w.dir / 'ph'), (w.dir / 'ph/mandate.md', w.dir / 'ph'), (HERE / 'hermes/config.yaml', '/home/agent/.hermes'), (HERE / 'hermes/ph', '/usr/local/bin')):
            docker('cp', str(a), f'{BOX}:{b}')
        docker('exec', '-u', 'root', BOX, 'chmod', '755', '/usr/local/bin/ph')
        docker('exec', '-u', 'root', BOX, 'chown', '-R', 'agent', str(w.dir), '/home/agent/.hermes')
        r = docker('exec', BOX, 'ph', 'ls')
        print('ph in the container:', (r.stdout or r.stderr).split('\n')[0], flush=True)
        if r.returncode or not ns:
            return
        (w.dir / 'ph-calls.txt').unlink()
        lines = lambda f: f.read_text().splitlines() if f.exists() else []
        for n in ns:
            calls, m, began = len(lines(w.dir / 'ph-calls.txt')), len(lines(w.dir / 'mind.jsonl')), time.time()
            r = docker('exec', '-i', '-w', str(lead), BOX, 'hermes', 'chat', '-Q', '--query-file', '-', *([] if n in (1, 6) else ['--resume', 'latest']), input=run.ASK[n])
            took = round(time.time() - began, 1)
            run.save(w, n, {'answer': r.stdout, 'err': r.stderr[-1500:], 'seconds': took, **mind.spent(w, m), 'ph': lines(w.dir / 'ph-calls.txt')[calls:], 'errors': errors[:]})
    finally:
        docker('rm', '-f', BOX)
        server.shutdown()
        w.down()


if __name__ == '__main__':
    main(sys.argv[1], [int(x) for x in sys.argv[2:] if x != 'none'] if len(sys.argv) > 2 else [1, 2, 3, 4, 5, 6])
