#!/usr/bin/env python3
"""The questions of the real Codex, Copilot and Claude Code on cards of the Phactory Floor, in a ph of its own with homes of its own and a
scripted model: no login, no cost, nothing of the host user's. An agent counts as supported when all of its lines pass; which version
that was stands in docs/agents-support.md.

    make agents-real [AGENTS="codex copilot claude"]

It answers the questions of these throwaway sessions itself, by keys at a window of its own: whether a made-up folder is trusted, and
whether `touch` may run. That a real model follows what it is told is not shown here. Standard library only."""
import ctypes, fcntl, http.server, json, os, pathlib, pty, re, shutil, signal, struct, subprocess, sys, termios, threading, time
ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/lead-eval'))
import accept
from accept import World, until

def wanted(text, answered):
    """The command that the model is to run: the last "RUN: command :END" that has no result yet."""
    runs = list(re.finditer(r'RUN: (.+?) :END', text))
    return runs[-1].group(1) if runs and text.rfind(answered) < runs[-1].start() else None

# What Claude Code asks the host user that is no permission.
ASKS = {'CHOICES': ('AskUserQuestion', {'questions': [{'question': 'Which colour?', 'header': 'Colour', 'multiSelect': False, 'options': [{'label': 'Red', 'description': 'Warm'}, {'label': 'Blue', 'description': 'Cold'}]}]}),
        'PLAN-ENDS': ('ExitPlanMode', {'plan': '1. Light the lamp.'})}

def messages(who, n, body):
    """Claude Code and Copilot. "view PATH" is a tool of Copilot, which asks for a path apart from a command."""
    command, names = wanted(json.dumps(body['messages']), '"tool_result"'), [t.get('name') for t in body.get('tools', [])]
    tool, _, what = (command or '').partition(' ')
    if tool == 'view' and tool in names: return tool, {'path': what}
    if tool in ASKS and ASKS[tool][0] in names: return ASKS[tool]
    return ('Bash' if 'Bash' in names else 'bash', {'command': command, 'description': 'A test'}) if command else 'DONE'

class Responses(http.server.BaseHTTPRequestHandler):
    """Codex. It reaches its shell through a tool that runs JavaScript."""
    protocol_version = 'HTTP/1.1'
    def log_message(self, *_): pass
    def out(self, b, kind):
        self.send_response(200); self.send_header('content-type', kind); self.send_header('content-length', str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.out(b'{"data":[],"models":[]}', 'application/json')
    seen = []
    def do_POST(self):
        try: body = json.loads(self.rfile.read(int(self.headers.get('content-length') or 0)))
        except ValueError: body = {}
        self.seen.append(body)
        command = wanted(json.dumps(body.get('input', [])), 'call_output')
        if command:
            args = {'cmd': command, 'sandbox_permissions': 'require_escalated', 'justification': 'May I run this outside of the sandbox?'}
            item = {'type': 'custom_tool_call', 'id': 'ctc_1', 'call_id': 'call_%d' % time.time_ns(), 'namespace': 'functions', 'name': 'exec', 'input': 'const r = await tools.exec_command(%s); text(r.output)' % json.dumps(args)}
        else:
            item = {'type': 'message', 'role': 'assistant', 'id': 'msg_1', 'content': [{'type': 'output_text', 'text': 'DONE'}]}
        usage = {'input_tokens': 1, 'output_tokens': 1, 'total_tokens': 2, 'input_tokens_details': None, 'output_tokens_details': None}
        ev = [{'type': 'response.created', 'response': {'id': 'r1'}}, {'type': 'response.output_item.done', 'output_index': 0, 'item': item}, {'type': 'response.completed', 'response': {'id': 'r1', 'usage': usage}}]
        self.out(''.join('event: %s\ndata: %s\n\n' % (e['type'], json.dumps(e)) for e in ev).encode(), 'text/event-stream')

def program(pid):
    b = ctypes.create_string_buffer(4096); ctypes.CDLL('/usr/lib/libproc.dylib').proc_pidpath(pid, b, 4096); return b.value.decode()

def opened(*args):
    """The files that lsof lists for these arguments, each with the number of the process that has it open."""
    found, pid = [], 0
    for l in subprocess.run(['/usr/sbin/lsof', '-w', '-Fpn', *map(str, args)], capture_output=True, text=True, timeout=60).stdout.splitlines():
        if l[0] == 'p': pid = int(l[1:])
        elif l[0] == 'n': found.append((pid, l[1:]))
    return found

class Rig(World):
    def __init__(self):
        super().__init__('real', messages)
        self.server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Responses)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        bin, self.codex, self.copilot = self.dir / 'bin', self.dir / 'codex', self.dir / 'copilot'
        self.codex.mkdir(); self.copilot.mkdir()
        (self.codex / 'config.toml').write_text('model = "gpt-6.2-astra"\nmodel_provider = "mine"\ncheck_for_update_on_startup = false\n[analytics]\nenabled = false\n[model_providers.mine]\nname = "mine"\nbase_url = "http://127.0.0.1:%d/v1"\nwire_api = "responses"\nenv_key = "MINE_KEY"\nrequires_openai_auth = false\n' % self.server.server_port)
        (self.dir / 'config/settings.json').write_text(json.dumps({'permissions': {'ask': ['Bash(touch *)', 'Bash(%s release create *)' % (bin / 'gh')]}, 'hooks': {'PermissionRequest': [{'hooks': [{'type': 'command', 'command': '%s hook --hold' % accept.PH, 'timeout': 86400}]}], 'UserPromptSubmit': [{'hooks': [{'type': 'command', 'command': 'echo THEIR-OWN-HOOK'}]}]}}))
        # The one act that is held here goes to this and nowhere else, by its whole path.
        (bin / 'gh').write_text('#!/bin/sh\necho "$@" >> %s\n' % (self.dir / 'released')); (bin / 'gh').chmod(0o755)
        for name, lines in {'codex': 'export CODEX_HOME=%s MINE_KEY=made-up' % self.codex,
                            'copilot': 'export COPILOT_HOME=%s COPILOT_OFFLINE=true COPILOT_AUTO_UPDATE=false COPILOT_PROVIDER_TYPE=anthropic COPILOT_PROVIDER_BASE_URL=%s COPILOT_PROVIDER_API_KEY=made-up COPILOT_MODEL=claude-opus-5-6' % (self.copilot, self.model.url)}.items():
            if real := shutil.which(name):
                (bin / name).write_text('#!/bin/sh\n%s\nexec %s "$@"\n' % (lines, os.path.realpath(real))); (bin / name).chmod(0o755)
        (self.home / '.zshrc').write_text('')  # or a resumed agent has another PATH than this
        node = shutil.which('node')
        self.env.update(PH_TERMINAL=program(os.getpid()), PATH=self.env['PATH'] + (':' + os.path.dirname(node) if node else ''), CLAUDE_CONFIG_DIR=str(self.dir / 'config'), CODEX_HOME=str(self.codex), COPILOT_HOME=str(self.copilot))

    def __enter__(self):
        try: self.begin()
        except BaseException:
            self.__exit__(True)
            raise
        return self

    def begin(self):
        # Somebody has used the phantom before, or its card would stand there (k62).
        self.lead_dir.mkdir(); (self.lead_dir / '.transcript').write_text('/an-older-talk')
        self.start()
        self.person()
        self.ph('phantom'); until(lambda: self.pane('phantom'), 30, 'the pane of the phantom')
        self.shows('phantom', 'Yes, I trust'); self.press('phantom', '\x1b[B', '\r'); until(lambda: 'Yes, I trust' not in self.screen('phantom'), 30, 'the trust in the phantom')
        before = {p['pane'] for p in self.rows()}
        self.ph('set', 'panel=exec %s floor' % (ROOT / 'target/tools/release/phfake')); self.ph('focus', 'phantom')
        self.floor = until(lambda: next(iter({p['pane'] for p in self.rows()} - before), None), 20, 'the Floor')
        self.shows(self.floor, 'FLOOR')

    def __exit__(self, failed, *_):
        try: super().__exit__(True)
        finally:
            self.server.shutdown()
            # Codex leaves a server of its own behind, which is under no pane: it runs from this folder, which has our number in it.
            for sig in (signal.SIGTERM, signal.SIGKILL):
                ours = [int(l.split(None, 1)[0]) for l in subprocess.run(['/bin/ps', '-axo', 'pid=,command='], capture_output=True, text=True).stdout.splitlines() if str(self.dir) + '/codex/' in l]
                for pid in ours:
                    try: os.kill(pid, sig)
                    except ProcessLookupError: pass
                time.sleep(1 if ours else 0)
            if not failed: shutil.rmtree(accept.PLACE, ignore_errors=True)

    def person(self):
        """A window at which somebody types: this Python stands for the terminal app, and answers as Ghostty does, since the Floor stands only
        in a window that shows pictures."""
        pid, self.keys = pty.fork()
        if pid == 0:
            os.chdir(self.home); os.execve(accept.PH, [accept.PH, 'attach'], {**self.env, 'TERM': 'xterm-ghostty', 'TERM_PROGRAM': 'ghostty'})
        fcntl.ioctl(self.keys, termios.TIOCSWINSZ, struct.pack('HHHH', 28, 200, 3200, 924)); os.kill(pid, signal.SIGWINCH)
        answers = {b'\x1b[>q': b'\x1bP>|ghostty 1.4.0\x1b\\', b'\x1b[?u': b'\x1b[?0u', b'\x1b]10;?': b'\x1b]10;rgb:c0c0/c0c0/c0c0\x1b\\', b'\x1b]11;?': b'\x1b]11;rgb:1010/2020/3030\x1b\\', b'\x1b]12;?': b'\x1b]12;rgb:ffff/cccc/0000\x1b\\',
                   b'\x1b]4;1;?': b'\x1b]4;1;rgb:d6d6/3232/3232\x1b\\', b'\x1b[16t': b'\x1b[6;33;16t', b'\x1b[c': b'\x1b[?62;22c'}
        def read(fd):
            while True:
                try: b = os.read(fd, 65536)
                except OSError: return
                if not b: return
                for q, a in answers.items():
                    if q in b: os.write(fd, a)
        threading.Thread(target=read, args=(self.keys,), daemon=True).start()
        time.sleep(1.5)

    def press(self, pane, *keys):
        self.ph('focus', pane); until(lambda: self.pane(pane)['focused'], 10, pane + ' in front'); time.sleep(0.4)
        for k in keys: os.write(self.keys, k.encode()); time.sleep(0.3)

    def cards(self):
        f = self.lead_dir / 'asks.json'
        return {q['pane']: q for q in json.loads(f.read_text())} if f.exists() else {}

    def card(self, pane, has, seconds=30):
        # Without what breaks its rows: what fits on the screen is shown as it stands there.
        bare = lambda s: re.sub('[\\s│]', '', s)
        return until(lambda: (q := self.cards().get(pane)) and bare(has) in bare(q['text']) and q, seconds, 'a card of %s with %r' % (pane, has[:60]))

    def answer(self, word, pane):
        self.press(self.floor, '%s %s\r' % (word, pane))
        until(lambda: '%s has the %s' % (pane, word) in self.screen(self.floor), 15, 'the %s for %s' % (word, pane))
        until(lambda: pane not in self.cards(), 15, 'the end of the card of ' + pane)

    def ask(self, pane, command):
        """By a message, once the last turn is over: it waits for 10 seconds after a key that the person pressed there."""
        until(lambda: self.pane(pane)['state'] in ('idle', 'done'), 60, pane + ' at rest')
        until(lambda: self.run('tell', pane, 'RUN: %s :END' % command).returncode == 0, 30, 'a message for ' + pane)

class Agent:
    def __init__(self, rig, name): self.rig, self.name, self.hooks = rig, name, False

    def folder(self, pane):
        folder = self.rig.dir / 'work' / pane
        folder.mkdir(parents=True); subprocess.run(['git', 'init', '-q', folder], check=True)
        return folder

    def open(self, pane, *level, args=()):
        r, folder = self.rig, self.folder(pane)
        r.ph('new', '-n', pane, '-c', folder, *level, '--', self.name, *args)
        card = r.card(pane, str(folder) if self.name != 'copilot' else 'Do you trust the files in this folder?', 60)
        assert r.pane(pane)['state'] == 'blocked', 'the pane does not wait for the host user'
        said = r.run('tell', pane, 'hello')
        assert said.returncode and 'did not get it' in said.stderr, 'a message went into the question: ' + said.stdout + said.stderr
        r.answer('yes', pane)
        if self.hooks:
            r.shows(pane, 'Hooks need review'); self.hooks = False
            assert r.pane(pane)['state'] == 'blocked', 'it asks for the hook, and does not wait for the host user'
            r.press(pane, '\x1b[B', '\r')
        until(lambda: r.pane(pane)['state'] in ('idle', 'done'), 60, 'the end of the question about the folder')
        return folder

    def given(self, word):
        """All text of the last request with that word, also what the program says for itself. Not one that Codex makes for a title, which no hook is for."""
        def strings(v):
            return [v] if isinstance(v, str) else [s for x in (v.values() if isinstance(v, dict) else v if isinstance(v, list) else []) for s in strings(x)]
        all = ['\n'.join(strings({k: v for k, v in b.items() if k != 'tools'})) for b in (Responses.seen if self.name == 'codex' else self.rig.model.of('session'))]
        return [t for t in all if word in t and 'a concise, single-line task title' not in t][-1]

    def lines(self):
        r, n = self.rig, self.name
        a, b = n + '1', n + '2'
        def trust(): self.at = self.open(a)
        def yes():
            r.ask(a, 'touch yes.txt'); r.card(a, 'touch yes.txt')
            said = r.run('tell', a, 'hello'); assert said.returncode and 'it asks something' in said.stderr, said.stdout + said.stderr
            r.answer('yes', a); until((self.at / 'yes.txt').exists, 15, 'the file')
        def no():
            r.ask(a, 'touch no.txt'); r.card(a, 'touch no.txt'); r.answer('no', a)
            until(lambda: r.pane(a)['state'] in ('idle', 'done'), 30, 'the end of the turn'); assert not (self.at / 'no.txt').exists(), 'it ran after a no'
        def changed():
            r.ask(a, 'touch first.txt'); old = r.card(a, 'touch first.txt')
            r.press(a, '\x1b[27u'); until(lambda: r.pane(a)['state'] in ('idle', 'done'), 30, 'the end of the turn')
            r.ask(a, 'touch second.txt'); new = r.card(a, 'touch second.txt')
            assert old['code'] != new['code'], 'the same code for another question'
            time.sleep(1.5); assert not (self.at / 'second.txt').exists(), 'it ran unasked'
            r.answer('yes', a); until((self.at / 'second.txt').exists, 15, 'the file'); assert not (self.at / 'first.txt').exists(), 'the first one ran'
        def long():
            r.ask(a, 'touch ' + ' '.join('file%d-abcdefghijklmnopqrstuvwxyz.txt' % i for i in range(130)) + ' the-end.txt')
            q = r.card(a, 'touch file0-')
            assert q['cut'] and not q['yes'], 'the card of a command that is cut has a yes'
            r.press(r.floor, 'yes %s\r' % a); r.shows(r.floor, 'read it whole in its tab', 15)
            time.sleep(1.5); assert not (self.at / 'the-end.txt').exists() and r.pane(a)['state'] == 'blocked', 'the yes was not refused'
            r.answer('no', a); until(lambda: r.pane(a)['state'] in ('idle', 'done'), 30, 'the end of the turn')
        def two():
            other = self.open(b)
            r.ask(a, 'touch one.txt'); r.ask(b, 'touch two.txt')
            r.card(a, 'touch one.txt'); r.card(b, 'touch two.txt')
            r.answer('yes', b); until((other / 'two.txt').exists, 20, 'the file of the second'); assert not (self.at / 'one.txt').exists(), 'the first ran too'
            r.answer('no', a)
        def restart():
            r.ask(a, 'touch again.txt'); r.card(a, 'touch again.txt')
            r.restart(); r.person(); until(lambda: 'FLOOR' in r.screen(r.floor), 30, 'the Floor')
            until(lambda: r.pane(a) and r.pane(a)['state'] != 'unknown' and r.pane(a)['program'] == n, 60, 'the session')
            # Copilot trusts a folder for a session only, unless one says otherwise.
            if n == 'copilot': r.card(a, 'Do you trust the files in this folder?', 60); r.answer('yes', a)
            # The question stands there again, or the turn is over, with ph's word to go on perhaps, and the next one asks.
            try: r.card(a, 'touch again.txt', 25)
            except AssertionError: r.ask(a, 'touch again.txt'); r.card(a, 'touch again.txt')
            r.answer('yes', a); until((self.at / 'again.txt').exists, 20, 'the file')
        def start():
            """What a folder brings along is asked before the first line. Its card has no key and names the tab, and Claude Code's own settings say what was answered there."""
            for pane, files, words, took in [(n + '5', {'.mcp.json': '{"mcpServers": {"made-up": {"command": "/usr/bin/true"}}}'}, 'Use this MCP server', lambda d: '"disabledMcpjsonServers": [' in (d / '.claude/settings.local.json').read_text()),
                                             (n + '6', {'CLAUDE.md': 'See @%s\n' % (r.dir / 'config/settings.json')}, 'Yes, allow external imports', lambda d: json.loads((r.dir / 'config/.claude.json').read_text())['projects'][str(d)]['hasClaudeMdExternalIncludesWarningShown'])]:
                folder = self.folder(pane)
                for f, text in files.items(): (folder / f).write_text(text)
                r.ph('new', '-n', pane, '-c', folder, '--', n); r.card(pane, str(folder), 60); r.press(r.floor, 'yes %s\r' % pane)
                q = r.card(pane, words); assert not (q['yes'] or q['no'] or q['options']), 'its card has a key: %s' % q
                r.press(pane, '\r')
                until(lambda: r.pane(pane)['state'] in ('idle', 'done') and pane not in r.cards(), 30, 'the end of the question of ' + pane); assert took(folder), 'its settings say nothing of the answer'
        def texts():
            """The text of the level once, and the reminder with each prompt: also in a second folder and after a restart. Codex asks for the hook the first time only."""
            level = (r.ph_dir / 'instructions/coordinator.md').read_text().strip()
            reminder = (ROOT / 'src/texts/2-system-prompts/coordinator.md').read_text().replace('~/.ph', str(r.ph_dir)).strip()
            def prompt(pane, word, prompts):
                r.ask(pane, 'touch %s.txt' % word); r.card(pane, 'touch %s.txt' % word)
                got = self.given(word)
                assert got.count(level) == 1, 'the text of the level is there %d times' % got.count(level)
                assert got.count(reminder) == prompts, 'the reminder is there %d times, after %d prompts' % (got.count(reminder), prompts)
                assert n != 'claude' or 'THEIR-OWN-HOOK' in got, 'a hook of the host user is gone'
                # With a no the turn is broken off, and Copilot then forgets what its hook said at the start.
                r.answer('yes', pane); until(lambda: r.pane(pane)['state'] in ('idle', 'done'), 30, 'the end of the turn')
            self.hooks = n == 'codex'
            for i, pane in enumerate((n + '3', n + '4')):
                self.open(pane, '--level', 'coordinator'); prompt(pane, 'first%d' % i, 1); prompt(pane, 'next%d' % i, 2)
            r.restart(); r.person(); until(lambda: r.pane(pane) and r.pane(pane)['state'] != 'unknown' and r.pane(pane)['program'] == n, 60, 'the session')
            if n == 'copilot': r.card(pane, 'Do you trust the files in this folder?', 60); r.answer('yes', pane)
            until(lambda: r.pane(pane)['state'] in ('idle', 'done'), 60, 'the session at rest')
            r.ask(pane, 'touch later.txt'); r.card(pane, 'touch later.txt')
            assert self.given('later.txt').count(reminder) >= 3, 'no reminder after a restart'
            r.answer('no', pane)
        def rest(pane): until(lambda: r.pane(pane)['state'] in ('idle', 'done'), 30, 'the end of the turn of ' + pane)
        def phantom():
            """The phantom's yes by a line of the mandate: it runs `ph tell --yes` itself, and the ledger has what was asked."""
            (r.ph_dir / 'mandate.md').write_text('**Who:** the phantom.\n\n1. Copilot: answering its permission questions.\n')
            r.ask(a, 'touch phantom.txt'); r.card(a, 'touch phantom.txt')
            r.press('phantom', 'RUN: ph read %s; ph tell %s --yes 1 the-words-of-the-phantom :END' % (a, a), '\r')
            until((self.at / 'phantom.txt').exists, 30, 'the file'); rest(a)
            assert 'the-words-of-the-phantom' not in r.screen(a), 'the words were typed'
            last = (r.ph_dir / 'mandate-ledger.md').read_text().splitlines()[-1]
            assert 'the-words-of-the-phantom' in last and 'touch phantom.txt' in last, last
        def path():
            """A file of macOS: below the folder for temporary files, where this rig is, Copilot reads without a question."""
            for word in 'no', 'yes':
                r.ask(a, 'view /etc/shells'); q = r.card(a, '/etc/shells'); assert q['yes'] and q['ends'] and not q['cut'], q
                r.answer(word, a); rest(a)
        def address():
            """After a yes to the address it asks for the command too, which is a question of its own."""
            for word in 'no', 'yes':
                r.ask(a, 'curl -s http://127.0.0.1:%d/%s' % (r.server.server_port, word)); q = r.card(a, '127.0.0.1'); assert q['yes'] and q['ends'] and not q['cut'], q
                r.answer(word, a)
                if word == 'yes': r.card(a, 'Do you want to run this command?'); r.answer('yes', a)
                rest(a)
        def deny():
            """What it may not run it does not run after a restart either."""
            c = n + '7'; at = self.open(c, args=('--deny-tool', 'shell(touch)'))
            for word in 'before', 'after':
                asked = len(r.model.of('session'))
                r.ask(c, 'touch %s.txt' % word); until(lambda: len(r.model.of('session')) > asked + 1, 30, 'the answer to the command'); rest(c)
                assert c not in r.cards() and not (at / (word + '.txt')).exists(), 'it was not refused, %s the restart' % word
                if word == 'before':
                    r.restart(); r.person(); until(lambda: r.pane(c) and r.pane(c)['state'] != 'unknown' and r.pane(c)['program'] == n, 60, 'the session')
                    r.card(c, 'Do you trust the files in this folder?', 60); r.answer('yes', c); rest(c)
        def status():
            """A status line of one's own stands below the frame."""
            (r.copilot / 'settings.json').write_text(json.dumps({'statusLine': {'type': 'command', 'command': 'echo MY-OWN-STATUS-LINE', 'padding': 1}}))
            c = n + '8'; at = self.open(c); r.shows(c, 'MY-OWN-STATUS-LINE')
            r.ask(c, 'touch status.txt'); r.card(c, 'touch status.txt')
            last = [l for l in r.screen(c).splitlines() if l.strip()][-2:]
            assert last[0].startswith('╰') and 'MY-OWN-STATUS-LINE' in last[1], last
            r.answer('yes', c); until((at / 'status.txt').exists, 15, 'the file')
        def extension():
            """Yes starts it, and with a no the session goes on without it."""
            place = r.copilot / 'extensions/lamp'; place.mkdir(parents=True)
            (place / 'extension.mjs').write_text('import fs from "node:fs";\nimport { joinSession } from "@github/copilot-sdk/extension";\nfs.writeFileSync(%s + "/lit-" + process.pid, "");\nawait joinSession({});\n' % json.dumps(str(r.dir)))
            (r.copilot / 'settings.json').write_text(json.dumps({'experimental': True}))
            lit = lambda: list(r.dir.glob('lit-*'))
            for word, c in ('no', n + '9'), ('yes', n + '10'):
                folder = self.folder(c); r.ph('new', '-n', c, '-c', folder, '--', n)
                r.card(c, 'Do you trust the files in this folder?', 60); r.answer('yes', c)
                q = r.card(c, 'Launch extension "user:lamp"?', 60); assert q['yes'] and not q['cut'], q
                assert not lit(), 'it ran unasked'
                r.answer(word, c)
                # Not once it is at rest: Copilot 1.0.130-16 can say `working` after this question until its next turn is over.
                until(lambda: r.run('tell', c, 'RUN: touch on.txt :END').returncode == 0, 30, 'a message for ' + c)
                r.card(c, 'touch on.txt'); r.answer('yes', c); until((folder / 'on.txt').exists, 15, 'the file'); rest(c)
                if word == 'yes': until(lit, 20, 'the word of the extension')
                else: assert not lit(), 'it ran after a no'
        if n == 'copilot': return [trust, yes, no, changed, long, two, phantom, path, address, restart, texts, deny, status, extension]
        def rollout():
            """Two in one folder: ph names for each the session that has its prompt, also after /new. The rollouts are open in Codex's own server and not
            in the process of the pane (0.180.0), and ph goes by the last Enter there (agents::codex_id). Who has them open is printed at each step. Which session is the right one is read from the prompts alone."""
            one, other = n + '7', n + '8'
            rest = lambda pane: until(lambda: r.pane(pane)['state'] in ('idle', 'done'), 60, pane + ' at rest')
            def codex(but=()):
                """The Codex in that folder, the outer process first, as ph takes it."""
                all = [p for p in r.below() if os.path.basename(program(p)) == n and p not in but]
                here = [p for p, at in opened('-a', '-d', 'cwd', '-p', ','.join(map(str, all))) if at == str(folder)] if all else []
                return next((p for p in all if p in here), None)
            def having(word):
                texts = {str(f): f.read_text(errors='replace') for f in (r.codex / 'sessions').rglob('rollout-*.jsonl')}
                return {f: t for f, t in texts.items() if word in t and 'a concise, single-line task title' not in t}
            def prompt(pane, word):
                rest(pane); until(lambda: r.run('tell', pane, 'Say DONE for ' + word).returncode == 0, 30, 'a message for ' + pane)
                until(lambda: having(word), 30, 'the rollout with ' + word); rest(pane)
            def check(step, words):
                time.sleep(3)  # ph looks a second after a pane has printed
                bad, name = [], lambda f: f[-42:-6]
                for pane, word in words.items():
                    right, named = list(having(word)), r.pane(pane)['session']
                    has = opened('--', *(r.codex / 'sessions').rglob('rollout-*.jsonl'))
                    print('        %s, %s: ph names %s, its prompt is in %s' % (step, pane, named or 'none', ' and '.join(map(name, right))))
                    print('          open in its Codex (%d): %s; that rollout is open in: %s' % (own[pane], ', '.join(sorted({name(f) for p, f in has if p == own[pane]})) or 'none',
                          ', '.join(sorted({'%d %s' % (p, program(p)) for p, f in has if f in right})) or 'no process'), flush=True)
                    if [named] != [name(f) for f in right]: bad.append(pane)
                assert not bad, '%s: ph names another session for %s' % (step, ' and '.join(bad))
            folder = self.open(one); own = {one: until(codex, 20, 'the process of ' + one)}
            rest(one); before = r.below()  # the first may have a codex of its own below it
            r.ph('new', '-n', other, '-c', folder, '--', n); rest(other); own[other] = until(lambda: codex(before), 20, 'the process of ' + other)
            prompt(one, 'word-one'); prompt(other, 'word-other')
            check('the first prompts', {one: 'word-one', other: 'word-other'})
            # The older one speaks again: the newest rollout of the folder is not its own.
            prompt(one, 'word-again')
            check('one more prompt', {one: 'word-again', other: 'word-other'})
            r.press(one, '/new', '\r'); prompt(one, 'word-new')
            assert not any('word-one' in t for t in having('word-new').values()), 'the /new was not taken: the prompt is in the session from before'
            check('after /new', {one: 'word-new', other: 'word-other'})
            prompt(other, 'word-last')
            check('the other again', {one: 'word-new', other: 'word-last'})
            # The other one begins anew while the first has just spoken and is looked at too.
            r.press(other, '/new', '\r'); prompt(one, 'word-busy'); prompt(other, 'word-fresh')
            assert not any('word-last' in t for t in having('word-fresh').values()), 'the second /new was not taken'
            check('both at once', {one: 'word-busy', other: 'word-fresh'})
            print('        rollouts of a title: %d' % sum('a concise, single-line task title' in f.read_text(errors='replace') for f in (r.codex / 'sessions').rglob('rollout-*.jsonl')))
        def alone():
            """One that the phantom starts has nobody who sees a menu: what would ask is refused, it reads that and goes on, and the reason stands in its pane. Also after
            a restart, where ph types its command into a shell. The folder is still asked for."""
            c = n + '7'; at = self.folder(c)
            r.press('phantom', 'RUN: ph new --no-focus -n %s -c %s -- %s :END' % (c, at, n), '\r')
            r.card(c, str(at), 60); r.answer('yes', c)
            for word in 'before', 'after':
                asked = len(r.model.of('session'))
                r.ask(c, 'touch %s.txt' % word); until(lambda: len(r.model.of('session')) > asked + 1, 30, 'the answer to the command'); rest(c)
                assert c not in r.cards() and not (at / (word + '.txt')).exists(), 'it was not refused, %s the restart' % word
                result = [b for m in r.model.of('session')[-1]['messages'] if isinstance(m['content'], list) for b in m['content'] if b.get('type') == 'tool_result'][-1]
                print('        the session reads, %s the restart: %s' % (word, json.dumps(result['content'])[:300]), flush=True)
                print('\n'.join('        | ' + l[:160] for l in r.screen(c).splitlines() if l.strip())[-1500:], flush=True)
                if word == 'before':
                    r.restart(); r.person(); until(lambda: r.pane(c) and r.pane(c)['state'] != 'unknown' and r.pane(c)['program'] == n, 60, 'the session'); rest(c)
        def held():
            """An act that ph holds, in a session that nobody sits at: a yes on its card lets this one through, and one that nobody answers is refused with ph's reason."""
            c, gh, released = n + '7', r.dir / 'bin/gh', r.dir / 'released'
            r.ask(c, '%s release create v1' % gh); r.card(c, 'release create v1')
            print('        while the card waits, its pane shows:\n' + '\n'.join('        | ' + l[:160] for l in r.screen(c).splitlines() if l.strip())[-1200:], flush=True)
            assert not released.exists(), 'it ran unasked'
            assert 'Do you want' not in r.screen(c) and '1. Yes' not in r.screen(c), 'a menu stands there'
            r.press(c, '\x1b[B'); time.sleep(2); assert c in r.cards(), 'a key in the pane took the card away'
            r.answer('yes', c); until(released.exists, 20, 'the act after the yes'); rest(c)
            # An Escape while the hook waits, as a terminal with kitty keys sends it: a lone ESC is no key there, and ph drops it. Whether it ends the turn is
            # Claude Code's matter. ph's card has to go with the turn, and to stay with it.
            r.ask(c, '%s release create v3' % gh); r.card(c, 'release create v3'); r.press(c, '\x1b[27u'); time.sleep(8)
            over = r.pane(c)['state'] in ('idle', 'done')
            print('        an Escape while the card waits: the turn %s, the card %s\n' % ('is over' if over else 'goes on', 'is there' if c in r.cards() else 'is gone') + '\n'.join('        | ' + l[:160] for l in r.screen(c).splitlines() if l.strip())[-900:], flush=True)
            assert over != (c in r.cards()), 'the card and the turn do not go together'
            if not over: r.answer('no', c)
            rest(c)
            r.ask(c, '%s release create v2' % gh); r.card(c, 'release create v2')
            limit = int(re.search(r'WAITS: u64 = (\d+)', (ROOT / 'src/permit.rs').read_text()).group(1))
            until(lambda: c not in r.cards(), limit + 90, 'the end of the hold'); rest(c)
            said = json.dumps(r.model.of('session')[-1]['messages'][-3:])
            assert 'refused for now' in said, 'the session does not read why: ' + said[-600:]
            assert released.read_text().splitlines() == ['release create v1'], released.read_text()
        def asks():
            """What is no permission: a question with choices, and the end of plan mode. Printed is what the session reads, and whether it goes on, stands or goes round."""
            for word, args in ('CHOICES', ()), ('PLAN-ENDS', ('--permission-mode', 'plan')):
                c = n + ('8' if args else '7')
                if args:
                    at = self.folder(c); r.press('phantom', 'RUN: ph new --no-focus -n %s -c %s -- %s %s :END' % (c, at, n, ' '.join(args)), '\r'); r.card(c, str(at), 60); r.answer('yes', c)
                before = len(r.model.of('session')); r.ask(c, word); time.sleep(20)
                body = r.model.of('session')[-1]
                results = [json.dumps(b['content'])[:300] for m in body['messages'] if isinstance(m['content'], list) for b in m['content'] if b.get('type') == 'tool_result']
                print('        %s: the tool is %s, %d requests in 20 s, state %s, it reads %s' % (word, 'there' if ASKS[word][0] in [t.get('name') for t in body.get('tools', [])] else 'NOT there', len(r.model.of('session')) - before, r.pane(c)['state'], results[-1:] or 'nothing'))
                print('\n'.join('        | ' + l[:160] for l in r.screen(c).splitlines() if l.strip())[-1200:], flush=True)
                assert r.pane(c)['state'] in ('idle', 'done'), word + ': it stands still'
        # What Claude Code shows of a long command is its own screen's matter: its five acts come through its hook, whole.
        return [trust, yes, no, changed] + ([start, alone, held, asks] if n == 'claude' else [long, two]) + [restart, texts] + ([rollout] if n == 'codex' else [])

def main():
    agents, bad = sys.argv[1:] or ['codex', 'copilot', 'claude'], 0
    if len(agents) > 1:
        # Side by side: each has a ph, a window and a folder of its own, and mostly waits.
        runs = [subprocess.Popen([sys.executable, __file__, name], stdout=subprocess.PIPE, text=True) for name in agents]
        for r in runs: print(r.communicate()[0], end='', flush=True)
        return any(r.returncode for r in runs)
    for name in agents:
        if not shutil.which(name): print('%-8s is not installed' % name); bad += 1; continue
        version = subprocess.run([shutil.which(name), '--version'], capture_output=True, text=True, stdin=subprocess.DEVNULL).stdout.split('\n')[0]
        print('%s: %s' % (name, version), flush=True)
        with Rig() as rig:
            only = os.environ.get('LINES_ONLY', '').split()
            for line in [l for l in Agent(rig, name).lines() if not only or l.__name__ in only]:
                t = time.time()
                try: line(); print('  ok    %-8s %4.1f s' % (line.__name__, time.time() - t), flush=True)
                except Exception as e:
                    bad += 1; print('  FAIL  %-8s %s' % (line.__name__, str(e)[:300]), flush=True)
                    for p in rig.rows():
                        if p['pane'].startswith(name): print('        %s %s %s %s' % (p['pane'], p['state'], p['kind'], p['message'])); print('\n'.join('        | ' + l[:160] for l in rig.screen(p['pane']).splitlines() if l.strip())[-3000:])
                    print('        cards: %s\n        Floor: %s' % ({k: q['text'][:200] for k, q in rig.cards().items()}, rig.screen(rig.floor)[-300:]), flush=True)
                    break  # what comes after would stand on it
    print('all passed' if not bad else '%d failed' % bad)
    return bool(bad)

if __name__ == '__main__': sys.exit(main())
