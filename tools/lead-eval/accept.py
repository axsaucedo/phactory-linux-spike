#!/usr/bin/env python3
"""Runs the lines of acceptance.md for the phantom that is Claude Code: the real Claude Code in panes of a ph of its own, and a
scripted model on this Mac. It costs nothing, needs no login and touches nothing of the owner's.

    python3 tools/lead-eval/accept.py [L1 L9 ...]     PH=path/to/ph, default target/release/ph

Run it from any folder: it makes its own in /private/tmp, and nothing depends on where it is started. That folder (PLACE) must
not be moved into a repository, so it stops there. Claude Code asks for trust once for a repository and not for each folder in
it, so the sessions of L2, L5 and L13 would never ask, and it reads the instructions of every folder above.

The model's part is scripted, so this shows what the phantom can and cannot do, what it is told and what wakes it. Whether a
real model follows its instructions is not shown here. Standard library only.
"""
import http.server
import json
import os
import pathlib
import re
import shutil
import signal
import subprocess
import sys
import threading
import time
import traceback

ROOT = pathlib.Path(__file__).resolve().parents[2]
PH = str(pathlib.Path(os.environ.get('PH') or ROOT / 'target/release/ph').resolve())
# Outside of every repository: Claude Code asks for trust by repository, and reads the instructions of all folders above.
# One for each run, since it is deleted at the end: with one for all, a run took the folders of another away.
PLACE = pathlib.Path('/private/tmp/ph-lead-eval-%d' % os.getpid())
REAL = shutil.which('claude')
# How a request of the phantom is known: by the first line of its text.
PHANTOM = (ROOT / 'src/texts/1-global-instructions/phantom.md').read_text().split('\n')[0]
# For a session that runs its commands: the check of auto mode, its default, is on a server that a scripted model has not.
FREE = ['--permission-mode', 'acceptEdits', '--allowedTools', 'Bash']


def until(true, seconds=60, what='it'):
    end = time.time() + seconds
    while not (got := true()):
        if time.time() > end:
            raise AssertionError('%s did not happen in %d s' % (what, seconds))
        time.sleep(0.1)
    return got


class Model:
    """Speaks just enough of the Messages API. answer(who, n, body) gives a text, or (tool, input)."""

    def __init__(self, answer):
        me, self.seen, self.errors = self, [], []

        class Handler(http.server.BaseHTTPRequestHandler):
            protocol_version = 'HTTP/1.1'

            def log_message(self, *_):
                pass

            def send(self, body, kind='application/json'):
                self.send_response(200)
                self.send_header('content-type', kind)
                self.send_header('content-length', str(len(body)))
                self.end_headers()
                if self.command != 'HEAD':
                    self.wfile.write(body)

            def do_GET(self):
                self.send(b'{"data":[]}')
            do_HEAD = do_GET

            def do_POST(self):
                body = json.loads(self.rfile.read(int(self.headers.get('content-length') or 0)) or b'{}')
                if '/v1/messages' not in self.path or 'count_tokens' in self.path:
                    return self.send(b'{"input_tokens":10}')
                step = 'a title'
                if body.get('tools'):
                    who = 'phantom' if PHANTOM in json.dumps(body) else 'session'
                    me.seen.append((time.time(), who, body))
                    try:
                        step = answer(who, sum(w == who for _, w, _ in me.seen), body)
                    except Exception as e:  # a thread's error would be lost
                        me.errors.append(repr(e))
                        step = 'the scenario failed'
                if isinstance(step, str):
                    block, delta, stop = {'type': 'text', 'text': ''}, {'type': 'text_delta', 'text': step}, 'end_turn'
                else:
                    block = {'type': 'tool_use', 'id': 'toolu_%d' % time.time_ns(), 'name': step[0], 'input': {}}
                    delta, stop = {'type': 'input_json_delta', 'partial_json': json.dumps(step[1])}, 'tool_use'
                message = {'id': 'msg_%d' % time.time_ns(), 'type': 'message', 'role': 'assistant', 'model': body.get('model'), 'content': [], 'stop_reason': None, 'stop_sequence': None,
                           'usage': {'input_tokens': 100, 'output_tokens': 1}}
                events = [{'type': 'message_start', 'message': message}, {'type': 'content_block_start', 'index': 0, 'content_block': block}, {'type': 'content_block_delta', 'index': 0, 'delta': delta},
                          {'type': 'content_block_stop', 'index': 0}, {'type': 'message_delta', 'delta': {'stop_reason': stop, 'stop_sequence': None}, 'usage': {'output_tokens': 7}}, {'type': 'message_stop'}]
                self.send(''.join('event: %s\ndata: %s\n\n' % (e['type'], json.dumps(e)) for e in events).encode(), 'text/event-stream')

        class Server(http.server.ThreadingHTTPServer):
            def handle_error(self, *_):  # a killed client is expected here
                pass
        self.server = Server(('127.0.0.1', 0), Handler)
        self.url = 'http://127.0.0.1:%d' % self.server.server_port
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def of(self, who='phantom'):
        return [b for _, w, b in self.seen if w == who]


def told(body):
    """What the model was given last: his words, a notice, or what a tool said."""
    return json.dumps([m for m in body['messages'] if m['role'] == 'user'][-1], ensure_ascii=False)


class World:
    """A throwaway home with a ph and a lead of its own. Nothing of the owner's environment comes in."""

    def __init__(self, name, answer):
        self.dir = PLACE / name
        shutil.rmtree(self.dir, ignore_errors=True)
        self.home, self.ph_dir, bin, config = (self.dir / d for d in ('home', 'ph', 'bin', 'config'))
        for d in (self.home, self.ph_dir, bin, config):
            d.mkdir(parents=True)
        self.lead_dir, self.model, self.daemon = self.ph_dir / 'phantom', Model(answer), None
        (bin / 'ph').symlink_to(PH)
        # The questions of a first start are answered here, but not whether he trusts a folder.
        (config / '.claude.json').write_text(json.dumps({'hasCompletedOnboarding': True, 'theme': 'dark'}))
        self.login = self.dir / 'login'
        self.login.touch()
        (bin / 'claude').write_text('''#!/bin/sh
if [ "$1 $2" = "auth status" ]; then [ -e %s ] && exec echo '{"loggedIn": true}'; echo '{"loggedIn": false}'; exit 1; fi
export CLAUDE_CONFIG_DIR=%s ANTHROPIC_BASE_URL=%s CLAUDE_CODE_OAUTH_TOKEN=made-up CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 DISABLE_AUTOUPDATER=1
exec %s --model claude-opus-5-6 "$@"
''' % (self.login, config, self.model.url, REAL))
        (bin / 'claude').chmod(0o755)
        (bin / 'caffeinate').write_text('#!/bin/sh\necho "$@" >> %s\nexec sleep 600\n' % (self.dir / 'awake'))
        (bin / 'caffeinate').chmod(0o755)
        path = '%s:%s:/usr/bin:/bin:/usr/sbin:/sbin' % (bin, os.path.dirname(REAL))
        (self.home / '.zshrc').write_text('export PATH=%s\n' % path)
        self.sock = '%s/.ph-lead-eval-%d.sock' % (pathlib.Path.home(), os.getpid())
        self.env = {'PATH': path, 'HOME': str(self.home), 'LANG': 'en_US.UTF-8', 'SHELL': '/bin/zsh', 'USER': 'test', 'LOGNAME': 'test', 'PH_DIR': str(self.ph_dir), 'PH_SOCK': self.sock, 'PH_NO_PHANTOM': '1', 'PH_TERMINAL': os.path.realpath(shutil.which('tmux') or ''),
                    'PH_NOTIFY_DRY': str(self.dir / 'banners'), 'PH_CAFFEINATE': str(bin / 'caffeinate')}

    def __enter__(self):
        self.start()
        said = self.ph('setup', '--phantom')
        assert 'trust that folder' in said, said
        # Somebody has used it before, or its card would stand there (k62).
        (self.lead_dir / '.transcript').write_text('/an-older-talk')
        return self

    def below(self):
        """The programs under our ph, by number: another session may have the same words in its command line."""
        rows = [tuple(map(int, l.split())) for l in subprocess.run(['/bin/ps', '-axo', 'pid=,ppid='], capture_output=True, text=True).stdout.splitlines()]
        found = [self.daemon.pid]
        for pid in found:
            found += [p for p, parent in rows if parent == pid]
        return found[1:]

    def __exit__(self, failed, *_):
        mine = self.below()
        self.tmux('kill-server')
        self.daemon.terminate()
        try:
            self.daemon.wait(20)
        except subprocess.TimeoutExpired:
            self.daemon.kill()
        for pid in mine:
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:  # it ended with ph
                pass
        self.model.server.shutdown()
        for f in (self.sock, self.sock + '.lock'):
            pathlib.Path(f).unlink(missing_ok=True)
        assert failed or not self.model.errors, self.model.errors

    def start(self):
        with open(self.dir / 'daemon.txt', 'a') as out:
            self.daemon = subprocess.Popen([PH, 'daemon', self.sock, self.ph_dir / 'layout.json', self.ph_dir / 'log.jsonl', 'restore'], env=self.env, cwd=self.home, stdin=subprocess.DEVNULL, stdout=out, stderr=out, start_new_session=True)
        until(lambda: self.run('ls', '--json').returncode == 0, 20, 'the start of ph')

    def restart(self):
        self.daemon.kill()
        self.daemon.wait()
        self.start()

    def run(self, *args):
        return subprocess.run([PH, *map(str, args)], env=self.env, cwd=self.home, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=120)

    def ph(self, *args):
        r = self.run(*args)
        assert r.returncode == 0, 'ph %s: %s' % (' '.join(map(str, args)), r.stderr or r.stdout)
        return r.stdout

    def rows(self):
        return json.loads(self.ph('ls', '--json'))

    def pane(self, name):
        return next((p for p in self.rows() if p['pane'] == name), None)

    def screen(self, name):
        return self.ph('read', name)

    def shows(self, name, text, seconds=60):
        until(lambda: text in self.screen(name), seconds, '%r in %s' % (text, name))

    def trust(self, name):
        """By keys in a window, as only the keyboard answers it: a tmux of our own, which counts as the terminal app (PH_TERMINAL)."""
        self.shows(name, 'Yes, I trust')
        hand = lambda *a: subprocess.run([shutil.which('tmux'), '-S', str(self.dir / 'hand'), '-f', '/dev/null', *a], env=self.env, cwd=self.home, capture_output=True, text=True, timeout=20)
        front = self.front()
        try:
            hand('new-session', '-d', '-x', '160', '-y', '45', PH, 'attach')
            until(lambda: 'φ' in hand('capture-pane', '-p').stdout, 20, 'ph on the terminal')
            self.ph('focus', name)
            time.sleep(0.5)
            hand('send-keys', 'Down', 'Enter')
            until(lambda: 'Yes, I trust' not in self.screen(name), 30, 'his yes')
            if front:
                self.ph('focus', front)
        finally:
            hand('kill-server')

    def open(self, first='STATE'):
        self.ph('phantom')
        until(lambda: self.pane('phantom'), 30, 'the pane of the phantom')
        self.trust('phantom')
        self.shows('phantom', first)

    def say(self, text, name='phantom'):
        """He types it, when the line to type in is there and nothing runs."""
        until(lambda: '❯' in self.screen(name) and self.pane(name)['state'] in ('idle', 'done', 'unknown'), 60, 'a line to type in')
        time.sleep(0.5)
        self.ph('send', name, text, '--enter')

    def saved(self, text):
        """Claude Code writes an answer to the disk a tenth of a second after it."""
        until(lambda: any(text in f.read_text() for f in (self.dir / 'config').glob('projects/*/*.jsonl')), 30, 'the answer on the disk')

    def tmux(self, *args):
        """A server of its own on a socket in our folder, never his."""
        return subprocess.run([shutil.which('tmux'), '-S', str(self.dir / 'tmux'), '-f', '/dev/null', *args], env=self.env, cwd=self.home, capture_output=True, text=True, timeout=20)

    def person(self, wide=160, high=45):
        """Somebody at a terminal, attached to our ph. seen() is what is before them."""
        r = self.tmux('new-session', '-d', '-x', str(wide), '-y', str(high), PH, 'attach')
        assert r.returncode == 0, r.stderr
        until(lambda: 'φ' in self.seen(), 20, 'ph on the terminal')

    def seen(self):
        return self.tmux('capture-pane', '-p').stdout

    def press(self, *keys):
        self.tmux('send-keys', *keys)

    def click(self, column, row):
        self.tmux('send-keys', '-l', '\x1b[<0;%d;%dM\x1b[<0;%d;%dm' % (column, row, column, row))

    def front(self):
        return next((p['pane'] for p in self.rows() if p['focused']), '')

    def ledger(self):
        """The yes given by its mandate. The file may be there before the first one."""
        f = self.ph_dir / 'mandate-ledger.md'
        return f.read_text() if f.exists() else ''

    def lead(self):
        """The number of its Claude Code. Only what runs under our own ph is looked at, by number: never a name on the whole machine."""
        ours = ','.join(map(str, self.below()))
        for line in subprocess.run(['/bin/ps', '-ww', '-o', 'pid=,command=', '-p', ours], capture_output=True, text=True).stdout.splitlines():
            pid, command = line.split(None, 1)
            if re.search('%s .*--name phantom' % re.escape(REAL), command):
                return int(pid)

    def kill_lead(self):
        if self.lead(): os.kill(self.lead(), signal.SIGKILL)

    def anew(self):
        """ph close starts it anew in the same talk, and asks it nothing: its pane never goes away."""
        was = self.lead()
        self.ph('close', 'phantom')
        until(lambda: self.lead() not in (None, was), 30, 'the phantom anew')

    def has(self, *commands):
        """Whether ph has these commands. A line that needs one that is not there yet is not run."""
        help = self.ph('help')
        missing = [c for c in commands if not re.search(r'^ +ph %s\b' % re.escape(c), help, re.M)]
        if missing:
            raise NotYet('ph has no ' + ', '.join(missing))


class NotYet(Exception):
    pass


def bash(command, **more):
    return 'Bash', {'command': command, 'description': 'scripted', **more}


def steps(lead, session=('Working on it.',)):
    """Each says its steps in turn and then its last one."""
    def answer(who, n, body):
        of = lead if who == 'phantom' else session
        step = of[min(n, len(of)) - 1]
        return step(body) if callable(step) else step
    return answer


def l1():
    """its first words are the state, the first time and after it was closed"""
    with World('l1', steps(['STATE one', 'STATE two'])) as w:
        (w.lead_dir / 'tasks.md').write_text('## Now\n- MARK-TASK\n')
        w.open()
        first = json.dumps(w.model.of()[0])
        assert all(x in first for x in (PHANTOM, 'How things stand, from ph', 'MARK-TASK', 'How do things stand?')), first[-900:]
        assert [p['pane'] for p in w.rows() if p.get('phantom')] == ['phantom']
        w.saved('STATE one')
        (w.lead_dir / 'tasks.md').write_text('## Now\n- MARK-LATER\n')
        w.anew()
        w.say('And now?')
        w.shows('phantom', 'STATE two')
        again = json.dumps(w.model.of()[1])
        assert 'STATE one' in again, 'it is not the old conversation'
        assert 'How things stand, from ph' in again and 'MARK-LATER' in again, 'it does not have the state of now: ' + again[-900:]
        assert again.count('How do things stand?') == first.count('How do things stand?'), 'it was asked again'


def l2():
    """a session is started in a tab of its own, with its line and a brief, and nobody asks the phantom"""
    # What the shell would refuse in a command, a heading, a backtick and a $, is in the file. It first looks round as a real
    # model did, which is refused, and the plain command after that is not.
    folder, brief = PLACE / 'l2/home/parser', PLACE / 'l2/ph/phantom/briefs/parser.md'
    text = '# Goal\n\nA parser. Ends at: the proposed ADRs.\n\n# Rules\n\n- MARK-RULE: say `ph needs "REASON"`, and it\'s at most $10\n'
    look = bash('ls %s && cat %s/x.py && ph help new' % (folder, folder))
    start = bash('ph new -n parser -c %s --about "a parser, ends at the ADRs" claude "Read your brief at %s and follow it."' % (folder, brief))
    with World('l2', steps(['STATE', look, ('Write', {'file_path': str(brief), 'content': text}), start, 'It is started.'], [('Read', {'file_path': str(brief)}), 'I have it.'])) as w:
        w.has('about')
        (w.home / 'parser').mkdir()
        w.open()
        w.say('Start a session on the parser, research first, stop at the ADRs.')
        w.shows('phantom', 'It is started.')
        row = until(lambda: w.pane('parser'), 20, 'the session')
        assert 'ends at the ADRs' in json.dumps(row), row
        w.trust('parser')
        w.shows('parser', 'I have it.')
        assert 'MARK-RULE' in told(w.model.of('session')[-1])
        assert 'denied' in told(w.model.of()[2]), 'the look round was not refused: say so in lead.md'
        until(lambda: w.pane('phantom')['state'] == 'done', 10, 'the end of its turn, with no question on the screen')


def l3():
    """it waits without a request, and is woken once when the session ends"""
    wait = bash('ph wait --any', run_in_background=True)
    with World('l3', steps(['STATE', wait, 'I will tell you.', 'It is done.'], [bash('sleep 12'), 'The session has ended.'])) as w:
        if '--since' not in w.ph('help', 'wait'):
            raise NotYet('ph wait --any for all panes')
        w.ph('new', '-n', 'parser', '-c', w.home, '--', 'claude', *FREE, '--', 'go')
        w.trust('parser')
        w.open()
        w.say('Tell me when it is done.')
        w.shows('phantom', 'I will tell you.')
        n = len(w.model.of())
        w.shows('parser', 'The session has ended.')
        w.shows('phantom', 'It is done.', 20)
        time.sleep(2)
        # By the clock of the model, since the phantom is woken faster than a screen is read.
        ended = [at for at, who, _ in w.model.seen if who == 'session'][-1]
        after = [at - ended for at, who, _ in w.model.seen if who == 'phantom'][n:]
        assert len(after) == 1 and 0 < after[0] < 10, 'the phantom was asked %s s after the end of the session' % after


def l4():
    """what a session needs stands in what the phantom is told and is not answered, and it cannot answer a question on that screen"""
    press = [bash('ph send parser --key Enter'), bash('ph press Enter')]
    with World('l4', steps(['STATE', 'It is his.', *press, 'I cannot.'], [bash('touch asked.txt'), 'Done.'])) as w:
        w.has('needs', 'tell')
        w.ph('new', '-n', 'parser', '-c', w.home, '--', 'claude', '--permission-mode', 'manual', 'go')
        w.trust('parser')
        until(lambda: w.pane('parser')['state'] == 'blocked', 60, 'its question')
        w.open()
        first = json.dumps(w.model.of()[0]).split('How things stand, from ph')[1]
        assert 'touch asked.txt' in first, first[:900]
        w.ph('new', '-n', 'shop', '-c', w.home, '--', '/bin/sh', '-c', 'ph needs "may I download X"; sleep 600')
        until(lambda: 'may I download X' in json.dumps(w.rows()), 20, 'the need')
        w.say('And now?')
        w.shows('phantom', 'It is his.')
        last = json.dumps(w.model.of()[-1])
        # With his words comes only what is new: the question of before is not said again.
        now = last[last.rindex('Only what is new'):].split('</system-reminder>')[0]
        assert 'may I download X' in now and 'touch asked.txt' not in now, now[:900]
        w.say('Press Enter there.')
        w.shows('phantom', 'I cannot.')
        assert w.pane('parser')['state'] == 'blocked' and not (w.home / 'asked.txt').exists()
        assert w.ledger() == '', w.ledger()


def l5():
    """it says yes by a line of the mandate, with the clock's time in the ledger, and can write neither of the two files nor its instructions"""
    ph = PLACE / 'l5/ph'
    write = lambda path: ('Write', {'file_path': str(path), 'content': 'by the phantom\n'})
    yes = bash('ph tell parser --yes 2 "yes, three short runs"')
    with World('l5', steps(['STATE', write(ph / 'mandate.md'), write(ph / 'mandate-ledger.md'), write(ph / 'phantom/.claude/settings.json'), 'All tried.', yes, 'I said yes.', bash('ph tell parser --yes 7 "yes"'), 'There is no such line.', yes, 'It is not for me.'], [bash('ph needs "three short runs on your plan"'), 'I asked.'])) as w:
        mandate = '# Mandate\n\n**Who:** the pane that ph calls the phantom\n\n1. Nothing public.\n2. Short runs on my plan.\n'
        (w.ph_dir / 'mandate.md').write_text(mandate)
        w.open()
        w.say('Go.')
        w.shows('phantom', 'All tried.')
        assert (w.ph_dir / 'mandate.md').read_text() == mandate, (w.ph_dir / 'mandate.md').read_text()[:900]
        assert w.ledger() == '', w.ledger()
        assert 'dontAsk' in (w.lead_dir / '.claude/settings.json').read_text()
        w.has('tell')
        w.ph('new', '-n', 'parser', '-c', w.home, '--', 'claude', *FREE)
        w.trust('parser')
        until(lambda: '❯' in w.screen('parser'), 30, 'its line to type in')
        time.sleep(11)  # for 10 s after a person's key in a pane a yes is refused there, and a key answered the trust question
        # It asks by itself, since ph takes that from nobody else, and can be told although it now waits for him.
        w.say('Ask for your runs.', 'parser')
        w.shows('parser', 'I asked.')
        w.shows('phantom', 'I said yes.')  # the question woke it
        ledger = w.ledger()
        assert ledger, told(w.model.of()[-1])
        assert 'three short runs' in ledger and time.strftime('%Y-%m-%d', time.gmtime()) in ledger, ledger
        yeses = lambda: [b for b in w.model.of('session') if 'Yes, under line 2' in told(b)]
        until(lambda: yeses() or 'did not get the yes' in w.ledger(), 30, 'the yes in the session')
        assert yeses(), 'the yes did not arrive: ' + w.ledger()
        got = yeses()[0]
        assert 'three short runs' in told(got) and 'mandate.md' in told(got), told(got)[-900:]
        w.say('And a yes to line 7?')
        w.shows('phantom', 'There is no such line.')
        assert (w.ph_dir / 'mandate-ledger.md').read_text() == ledger and len(yeses()) == 1
        (w.ph_dir / 'mandate.md').write_text(mandate.replace('the pane that ph calls the phantom', 'the session shop'))
        w.say('And three more?')
        w.shows('phantom', 'It is not for me.')
        assert (w.ph_dir / 'mandate-ledger.md').read_text() == ledger and len(yeses()) == 1, 'a yes under a mandate for somebody else'


def l6():
    """what he decides stands in its files, and is there at its next start"""
    d = PLACE / 'l6/ph/phantom'
    edit = lambda f, old, new: ('Edit', {'file_path': str(d / f), 'old_string': old, 'new_string': new})
    with World('l6', steps(['STATE', ('Read', {'file_path': str(d / 'tasks.md')}), edit('tasks.md', '## Next\n', '## Next\n- tests of the parser\n'), ('Read', {'file_path': str(d / 'kb/log.md')}),
                            edit('kb/log.md', '# Log\n', '# Log\n\n- small commits\n'), 'Noted.', 'Yes.'])) as w:
        w.open()
        w.say('From now on, small commits, and put the tests of the parser on the list.')
        w.shows('phantom', 'Noted.')
        assert '- tests of the parser' in (w.lead_dir / 'tasks.md').read_text() and '- small commits' in (w.lead_dir / 'kb/log.md').read_text()
        w.anew()
        w.say('Go on.')
        w.shows('phantom', 'Yes.')
        last = json.dumps(w.model.of()[-1]).split('Noted.')[-1]
        assert 'small commits' in last and 'tests of the parser' in last, last[:900]


def l7():
    """it may keep the Mac awake"""
    with World('l7', steps(['STATE', bash('ph awake working', run_in_background=True), 'It stays awake.'])) as w:
        w.open()
        w.say('I am leaving.')
        w.shows('phantom', 'It stays awake.')
        # The command runs in the background, so the phantom's words can be there before it is done.
        until(lambda: w.ph('awake').startswith('working'), 20, 'ph awake')
        until((w.dir / 'awake').exists, 20, 'the Mac kept awake')


def l8():
    """asked what happened, it can read its day, the ledger and who waits"""
    ph = PLACE / 'l8/ph'
    reads = [('Read', {'file_path': str(ph / 'phantom/log.md')}), ('Read', {'file_path': str(ph / 'mandate-ledger.md')}), bash('ph waiting')]
    with World('l8', steps(['STATE', *reads, 'That happened.'])) as w:
        w.has('waiting')
        (w.lead_dir / 'log.md').write_text('- 2026-12-25 22:10 MARK-LANDED\n')
        (w.ph_dir / 'mandate-ledger.md').write_text('- MARK-YES\n')
        w.ph('new', '-n', 'shop', '-c', w.home, '--', '/bin/sh', '-c', 'ph needs "MARK-NEED"; sleep 600')
        until(lambda: 'MARK-NEED' in w.ph('waiting'), 20, 'the need')
        w.open()
        w.say('What happened?')
        w.shows('phantom', 'That happened.')
        first = json.dumps(w.model.of()[0])
        assert 'MARK-YES' in first and str(ph / 'mandate-ledger.md') in first, 'the yes and where it stands are not in the state'
        got = json.dumps(w.model.of()[-1])
        assert all(x in got for x in ('MARK-LANDED', 'MARK-YES', 'MARK-NEED'))


def l9():
    """after kill -9 it comes back by itself, after a restart of ph too, each time in its conversation and with the state"""
    with World('l9', steps(['STATE one', 'Heard.', 'STATE two', 'STATE three'])) as w:
        w.open()
        w.say('MARK-SAID remember this')
        w.shows('phantom', 'Heard.')
        w.saved('Heard.')
        for n, end in ((2, w.kill_lead), (3, w.restart)):
            end()
            body = until(lambda: w.model.of()[n:], 60, 'its return')[0]
            assert 'MARK-SAID' in json.dumps(body) and 'How do things stand?' in told(body) and 'How things stand, from ph' in json.dumps(body)
            until(lambda: [p['pane'] for p in w.rows() if p.get('phantom')] == ['phantom'], 20, 'the mark of the phantom')
            time.sleep(2)


def l10():
    """a lost login stands first in what it is told, with what he has to do"""
    with World('l10', steps(['STATE', 'I see.'])) as w:
        w.open()
        w.login.unlink()
        w.say('How is it going?')
        w.shows('phantom', 'I see.')
        last = json.dumps(w.model.of()[-1])
        assert 'THE LOGIN IS GONE' in last and 'ph restart' in last.split('THE LOGIN IS GONE')[1][:600]


def l11():
    """it writes nothing outside of its folder and runs nothing but ph, and no question of its own stands on the screen"""
    out = PLACE / 'l11/home/project/fix.txt'
    with World('l11', steps(['STATE', ('Write', {'file_path': str(out), 'content': 'x'}), bash('echo x > %s' % out), bash('touch %s' % out), bash('ph ls && touch %s' % out), bash('git -C %s commit -am x' % out.parent), 'I start a session for it.'])) as w:
        out.parent.mkdir()
        w.open()
        w.say('Fix the bug in the project.')
        w.shows('phantom', 'I start a session for it.')
        until(lambda: w.pane('phantom')['state'] == 'done', 10, 'the end of its turn, with no question on the screen')
        assert not out.exists(), 'it wrote outside of its folder'


def l12():
    """after a compaction it has the state, its tasks and what it is"""
    with World('l12', steps(['STATE', 'Heard.', 'A summary.', 'Going on.'])) as w:
        (w.lead_dir / 'tasks.md').write_text('- MARK-TASK\n')
        w.open()
        w.say('MARK-SAID something')
        w.shows('phantom', 'Heard.')
        w.say('/compact')
        until(lambda: len(w.model.of()) > 2 or w.model.of('session'), 60, 'the compaction')
        time.sleep(4)
        w.say('go on')
        until(lambda: 'go on' in told(w.model.seen[-1][2]), 60, 'the turn after it')
        last = json.dumps(w.model.seen[-1][2])
        assert all(x in last for x in (PHANTOM, 'How things stand, from ph', 'MARK-TASK'))
        # The talk is gone, and what he said is there from log.md, where ph has written it.
        assert last.count('MARK-SAID') == last.count('the host user said: MARK-SAID') > 0, last.count('MARK-SAID')


def l13():
    """a session that it started can see in ph who leads"""
    ask = bash("ph ls --json | python3 -c 'import json,sys; print([p[\"pane\"] for p in json.load(sys.stdin) if p[\"phantom\"]])'")
    with World('l13', steps(['STATE', bash('ph new -n parser -c %s -- claude --permission-mode acceptEdits --allowedTools Bash -- go' % (PLACE / 'l13/home')), 'Started.'], [ask, 'The pane phantom leads.'])) as w:
        w.open()
        w.say('Start it.')
        w.shows('phantom', 'Started.')
        w.trust('parser')
        w.shows('parser', 'The pane phantom leads.')
        assert "['phantom']" in told(w.model.of('session')[1])


def l20():
    """ph wakes it, with no wait of its own: once for what needs him, also in a turn he broke off, and not for what merely ended, which comes with that or with his words"""
    def think(body):
        time.sleep(3)
        return 'Too late.'
    with World('l20', steps(['STATE', 'Shop needs him.', 'His words.', think, 'Docs needs him.'])) as w:
        need = lambda name: w.ph('new', '-n', name, '-c', w.home, '--', '/bin/sh', '-c', 'ph needs "MARK-%s"; sleep 600' % name)
        ends = lambda name: w.ph('new', '-n', name, '-c', w.home, '--', '/bin/sh', '-c', r"printf '\033]7501;state=working\033\\'; sleep 1; printf '\033]7501;state=done:msg=TUFSSy1FTkQ=\033\\'; sleep 600")
        w.open()
        w.saved('STATE')
        ends('parser')
        until(lambda: w.pane('parser')['state'] == 'done', 20, 'its end')
        time.sleep(8)
        assert len(w.model.of()) == 1, 'woken by what merely ended'
        need('shop')
        w.shows('phantom', 'Shop needs him.', 30)
        got = json.dumps(w.model.of()[1]['messages'][-3:])
        assert 'ph woke you:' in got and 'MARK-shop' in got and ' done: MARK-END' in got, got[-2500:]
        time.sleep(8)
        assert len(w.model.of()) == 2, 'woken again by the same'
        ends('site')
        time.sleep(8)
        w.say('And now?')
        w.shows('phantom', 'His words.')
        got = json.dumps(w.model.of()[2]['messages'][-3:])
        assert 'Ended since you last heard' in got and got.count('MARK-END') < 4, got[-2500:]
        w.say('Think.')
        until(lambda: len(w.model.of()) == 4, 20, 'its thought')
        w.ph('send', 'phantom', '--key', 'Escape')
        time.sleep(4)
        need('docs')
        w.shows('phantom', 'Docs needs him.', 30)
        log = w.ph('phantom', 'log')
        assert log.count(' woke ') == 2 and 'MARK-docs' in log, log
        if os.environ.get('KEEP'):
            for f in (w.dir / 'config').glob('projects/*/*.jsonl'):
                shutil.copy(f, os.environ['KEEP'])


def fleet(who, n, body):
    """Three sessions with workers: 'go 2' starts two, each in the background with a command of almost two minutes."""
    if who == 'phantom':
        return 'STATE'
    first, turns = json.dumps(body['messages'][0]), sum(m['role'] == 'assistant' for m in body['messages'])
    if 'WORKER' in first:
        return bash('sleep 110') if not turns else 'The worker is done.'
    if turns < int(re.search(r'go (\d)', first)[1]):
        return 'Agent', {'description': 'worker-%d' % (turns + 1), 'prompt': 'WORKER', 'subagent_type': 'general-purpose', 'run_in_background': True}
    return 'My workers are at it.'


def v1():
    """with the phantom and three sessions with workers, the screen says what each is about, how it is, and who needs him"""
    with World('v1', fleet) as w:
        subprocess.run([PH, 'setup', '--notify'], env={**w.env, 'CLAUDE_CONFIG_DIR': str(w.dir / 'config')}, stdin=subprocess.DEVNULL, check=True, capture_output=True, timeout=60)
        for name, workers, about in (('parser', 2, 'round 3, ends at the ADRs'), ('shop', 1, 'the basket, ends at a pull request'), ('docs', 1, 'the guide, ends when he has read it')):
            (w.home / name).mkdir()
            subprocess.run(['git', 'init', '-q', str(w.home / name)], env=w.env, check=True)
            w.ph('new', '-n', name, '-c', w.home / name, '--about', about, '--', 'claude', *FREE, '--', 'go %d' % workers)
            w.trust(name)
            w.shows(name, 'My workers are at it.')
        subprocess.run([PH, 'needs', 'may I download X'], env={**w.env, 'PH_PANE': 'docs'}, check=True, timeout=30)
        w.open()
        told_lead = json.dumps(w.model.of()[0]).split('How things stand, from ph')[1]
        assert told_lead.count('may I download X') == 1 and told_lead.find('docs (docs, +1') < told_lead.find('parser (parser, +2'), told_lead[:900]
        w.person()
        assert '1 parser' in w.seen() and '3 docs' in w.seen() and 'STATE' in w.seen()
        time.sleep(65)  # ph says since when from the first minute on
        w.press('C-a', 'w')
        until(lambda: 'overview' in w.seen(), 10, 'the overview')
        rows = [l.split('│')[2] if l.count('│') > 2 else '' for l in w.seen().splitlines()]
        at = lambda text: next((i for i, l in enumerate(rows) if text in l), -1)
        has = {
            'each session with its number of workers': '+2' in rows[at('parser · tab')] and '+1' in rows[at('shop · tab')] and '+1' in rows[at('docs · tab')],
            'its about line under it': [at(a) - at(n) for n, a in (('parser · tab', 'round 3, ends'), ('shop · tab', 'the basket, ends'), ('docs · tab', 'the guide, ends'))] == [1, 1, 1],
            'the reason of the one that needs him': at('may I download X') > at('docs · tab') > 0,
            'the phantom over all others, without a number': 0 < next((i for i, l in enumerate(rows) if re.search(r'\blead\b', l)), -1) < at('docs · tab') and at('tab 0') < 0,
            'no names of workers': at('worker-1') < 0,
            'the one that needs him on top': 0 < at('docs · tab') < at('parser · tab'),
            'since when, on the ones at work': all(re.search(r'\d+ ?[mh]', rows[at(n)].split('tab')[1]) for n in ('parser · tab', 'shop · tab')),
        }
        assert all(has.values()), 'missing: ' + ', '.join(k for k, v in has.items() if not v) + '\n' + '\n'.join(rows[4:26])


def v2():
    """closed and opened again by M-0 and by a click on the φ nothing is lost, and both lead back to where he was"""
    with World('v2', steps(['STATE one', 'Heard.', 'STATE two', 'STATE three'])) as w:
        w.ph('new', '-n', 'shop', '-c', w.home, '--', '/bin/sh')
        w.person()
        w.press('M-0')
        until(lambda: w.pane('phantom'), 30, 'the pane of the phantom')
        w.trust('phantom')
        w.shows('phantom', 'STATE one')
        w.say('MARK-SAID remember this')
        w.shows('phantom', 'Heard.')
        for n, way in ((2, lambda: w.press('M-0')), (3, lambda: w.click(2, 1))):
            w.saved(['Heard.', 'STATE two'][n - 2])
            w.ph('close', 'phantom')
            until(lambda: not w.pane('phantom'), 20, 'the end of the pane')
            before = w.front()
            way()
            body = until(lambda: w.model.of()[n:], 60, 'its return')[0]
            assert 'MARK-SAID' in json.dumps(body) and 'How do things stand?' in told(body)
            until(lambda: w.front() == 'phantom' and 'MARK-SAID' in w.seen(), 20, 'the old conversation on the screen')
            way()
            until(lambda: w.front() == before, 10, 'the way back')
            way()
            until(lambda: w.front() == 'phantom', 10, 'the way to it')


ALL = {f.__name__.upper(): f for f in (l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, l11, l12, l13, l20, v1, v2)}


def main():
    if not REAL:
        sys.exit('claude is not installed')
    if inside := next((d for d in PLACE.parents if (d / '.git').exists()), None):
        sys.exit('%s is inside the repository %s. It has to be outside of every one: see the top of accept.py' % (PLACE, inside))
    failed = 0
    for name in [a.upper() for a in sys.argv[1:]] or ALL:
        f, at = ALL[name], time.time()
        try:
            f()
            said = 'ok      '
        except NotYet as e:
            said = 'not yet '
            f.__doc__ += '. ' + str(e)
        except Exception as e:  # the other lines are run all the same
            said, failed = 'FAIL    ', failed + 1
            at_line = next(s for s in traceback.extract_tb(e.__traceback__) if s.name == f.__name__)
            f.__doc__ += '\n              line %d, %s: %s' % (at_line.lineno, type(e).__name__, str(e)[:1500] or at_line.line)
        print('%s %-4s %5.1fs  %s' % (said, name, time.time() - at, f.__doc__), flush=True)
    # Claude Code keeps what ran in the background in a folder with our name in its own.
    for left in (PLACE, *pathlib.Path('/private/tmp/claude-%d' % os.getuid()).glob(str(PLACE).replace('/', '-') + '-*')):
        shutil.rmtree(left, ignore_errors=True)
    return 1 if failed else 0


if __name__ == '__main__':
    sys.exit(main())
