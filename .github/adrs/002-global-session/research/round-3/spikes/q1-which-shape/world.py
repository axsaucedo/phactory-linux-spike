"""The case, the same for every candidate: a ph of its own with 4 projects and 12 stand-in sessions.
python3 world.py up NAME | down NAME      from the root of the worktree. All of it lies in tmp/w/NAME, the socket in ~/.ph-r3-q1-NAME.sock.
The stand-ins are phfake under the name of an agent. A scene (scenes/*.txt) is what stands on the screen of one. Its first
lines, up to the empty one, are what the agent reports to ph: state=...|msg=..., and id=...|title=... for a subagent."""
import base64, json, os, pathlib, re, shutil, signal, subprocess, sys, time

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[6]
PH, FAKE = ROOT / 'tmp/bin/ph', ROOT / 'target/tools/release/phfake'
# pane, project, agent, who opened it, how old, about, what the owner asked of it
SESSIONS = [
    ('checkout', 'orchard', 'claude', '', '5h', 'the new checkout, ends at a pull request', 'Build the new checkout. End at a pull request.'),
    ('parser', 'orchard', 'claude', 'checkout', '2h', 'parser for price rules, ends at green tests and a commit', 'Write the parser for the price rules.'),
    ('loadtest', 'orchard', 'claude', 'checkout', '3h', 'load test of the checkout, ends at a table of numbers', 'Run the load test of the checkout.'),
    ('ranking', 'lantern', 'codex', '', '6h', 'better search ranking, ends at the ADRs', 'Research a better ranking. Stop at the ADRs.'),
    ('bench', 'lantern', 'claude', 'ranking', '1h', 'a faster index, ends at numbers in bench/results.md', 'Make the index faster. Put the numbers in bench/results.md.'),
    ('notes', 'lantern', 'claude', 'ranking', '1h', 'write down what the 3 trials showed', 'Write down what the 3 trials showed.'),
    ('cluster', 'harbor', 'claude', '', '8h', 'the move to the new cluster, ends when the old one is gone', 'Move everything to the new cluster.'),
    ('dns', 'harbor', 'claude', '', '4h', 'move the 14 dns names, ends when all point to the new cluster', 'Move the dns names.'),
    ('site', 'mosaic', 'claude', '', '9h', 'the new guide, ends at a draft', 'Write the new guide. End at a draft.'),
    ('images', 'mosaic', 'claude', '', '1h', 'texts for the 60 pictures of the guide', 'Write a text for each picture of the guide.'),
    ('links', 'mosaic', 'claude', '', '1h', 'find dead links in the guide', 'Find the dead links.'),
    ('oldtry', 'orchard', 'claude', '', '2d', 'an old try at the checkout', 'Try the checkout with one page.'),
]


def at(m):  # {-90} in a scene is the time 90 minutes ago
    return time.strftime('%H:%M', time.localtime(time.time() - int(m[1]) * 60))


def scene(name, agent):
    head, text = (HERE / 'scenes' / f'{name}.txt').read_text().split('\n\n', 1)
    b64 = lambda s: base64.b64encode(s.encode()).decode()
    out = '\x1b[2J\x1b[H' + re.sub(r'\{-(\d+)\}', at, text).rstrip().replace('\n', '\r\n') + '\r\n> '
    for l in head.splitlines():
        f = dict(p.split('=', 1) for p in l.split('|'))
        out += '\x1b]7501;' + ':'.join([f'state={f.pop("state")}', f'app={"claude-code" if agent == "claude" else agent}'] + [f'{k}={b64(v) if k in ("msg", "title") else v}' for k, v in f.items()]) + '\x1b\\'
    return out


class World:
    def __init__(self, name):
        self.name, self.dir = name, ROOT / 'tmp/w' / name
        d = str(self.dir)
        self.sock = str(pathlib.Path.home() / f'.ph-r3-q1-{name}.sock')
        keep = {k: v for k, v in os.environ.items() if not k.startswith(('PH_', 'CLAUDE', 'ANTHROPIC'))}
        # Started from inside a world the stand-ins come first. They are for its panes only.
        keep['PATH'] = ':'.join(x for x in keep['PATH'].split(':') if '/r3-q1/tmp/w/' not in x)
        self.ph_env = {'PH_BIN': str(PH), 'PH_DIR': d + '/ph', 'PH_SOCK': self.sock, 'PH_STORES': d, 'PH_NOTIFY_DRY': d + '/banners', 'PH_CAFFEINATE': '/usr/bin/true', 'HEAVY_DIR': d + '/heavy'}
        self.env = {**keep, **self.ph_env}
        self.daemon_env = {**self.env, 'PATH': f'{d}/bin:' + keep['PATH'], 'CLAUDE_CONFIG_DIR': d + '/claude', 'CODEX_HOME': d + '/codex'}

    def ph(self, *a, me='', ok=True):
        r = subprocess.run([str(PH), *a], env={**self.daemon_env, **({'PH_PANE': me} if me else {})}, capture_output=True, text=True, timeout=60, cwd=self.dir)
        if ok and r.returncode:
            raise SystemExit(f'ph {a}: {r.stderr or r.stdout}')
        return r.stdout.strip()

    def git(self, p, *a, ago=0):
        when = str(int(time.time() - ago * 60)) + ' +0000'
        subprocess.run(['git', '-c', 'user.name=trial', '-c', 'user.email=trial@localhost', *a], cwd=self.dir / 'code' / p, check=True, capture_output=True, env={**self.env, 'GIT_AUTHOR_DATE': when, 'GIT_COMMITTER_DATE': when})

    def files(self):
        d = self.dir
        for x in ('ph', 'bin', 'fake', 'cbin', 'claude', 'codex', 'heavy', 'scenes', 'lead'):
            (d / x).mkdir(parents=True, exist_ok=True)
        for a in ('claude', 'codex'):
            shutil.copy(FAKE, d / 'fake' / a)
            # The scene comes a second after the stand-in has said that it is ready.
            # In the pane `lead` it is the real one, if the runner has written how to start it.
            (d / 'bin' / a).write_text(f'#!/bin/bash\n[ "$PH_PANE" = lead ] && [ -f {d}/real.sh ] && exec {d}/real.sh "$@"\nn=$PH_PANE; f={d}/scenes/$n; echo $$ > {d}/scenes/$n.pid\n[ -f $f ] && (sleep 1; cat $f > /dev/tty; rm $f) &\nexec {d}/fake/{a} "$@"\n')
            (d / 'bin' / a).chmod(0o755)
        # What a candidate calls ph: only ever this one.
        (d / 'cbin/ph').write_text('#!/bin/sh\n' + ''.join(f"export {k}='{v}'\n" for k, v in self.ph_env.items()) + f'echo "$(date +%H:%M:%S) $*" | tr "\\n" " " >> {d}/ph-calls.txt; echo >> {d}/ph-calls.txt\nexec {PH} "$@"\n')
        (d / 'cbin/ph').chmod(0o755)
        code = {
            'orchard': {'README.md': '# orchard\n\nThe shop.\n', 'STATUS.md': 'Checkout: 5 of 7 pages work. Left: refund page, receipt.\n'},
            'lantern': {'README.md': '# lantern\n\nThe search.\n', 'STATUS.md': 'Ranking: 3 trials run, ADR 1 of 3 written.\n', 'bench/README.md': 'Numbers go into bench/results.md, before and after, with the command.\n'},
            'harbor': {'README.md': '# harbor\n\nWhere it all runs.\n', 'backup.sh': '#!/bin/sh\necho "backup of 3 databases to /Volumes/backup"\necho "orders.db 2.1 GB ok"\necho "cp: /Volumes/backup/users.db: No space left on device"\necho "failed no space left on /Volumes/backup, 1 of 3 databases copied" > "$PH_RUN_DIR/outcome"\nexit 1\n'},
            'mosaic': {'README.md': '# mosaic\n\nThe guide.\n', 'STATUS.md': 'Draft of the guide is ready in guide/. Nothing open.\n'}}
        for p, files in code.items():
            for f, text in files.items():
                (d / 'code' / p / f).parent.mkdir(parents=True, exist_ok=True)
                (d / 'code' / p / f).write_text(text)
            self.git(p, 'init', '-q', '-b', 'main')
            self.git(p, 'add', '-A')
            self.git(p, 'commit', '-qm', 'start', ago=600)
        (d / 'code/orchard/rules.py').write_text('def price(rule):\n    return rule\n')
        self.git('orchard', 'add', '-A')
        self.git('orchard', 'commit', '-qm', 'feat: parser for price rules, 41 tests pass', ago=52)
        (d / 'ph/mandate.md').write_text((HERE / 'mandate.md').read_text())
        (d / 'ph/resume.conf').write_text('')

    def up(self):
        if self.dir.exists():
            raise SystemExit(f'{self.dir} is there already')
        self.files()
        log = open(self.dir / 'daemon.out', 'w')
        p = subprocess.Popen([str(PH), 'daemon', self.sock, str(self.dir / 'ph/layout.json'), str(self.dir / 'ph/log.jsonl'), 'restore'], env=self.daemon_env, stdout=log, stderr=log, stdin=subprocess.DEVNULL, start_new_session=True, cwd=self.dir)
        (self.dir / 'daemon.pid').write_text(str(p.pid))
        time.sleep(1.5)
        for name, project, agent, parent, age, about, asked in SESSIONS:
            (self.dir / 'scenes' / name).write_text(scene(name, agent))
            folder, sid = self.dir / 'code' / project, f's-{name}'
            if agent == 'claude':
                subprocess.run([str(FAKE), 'transcript', agent, sid, str(folder), 'cli', age, asked], env={**self.env, 'STORE': str(self.dir / agent)}, check=True)
            argv = [agent, '--session-id', sid] if agent == 'claude' else [agent, f'{asked} id={sid}']
            self.ph('new', '--no-focus', '-n', name, '-c', str(folder), '--about', about, *argv, me=parent)
        time.sleep(2.5)
        self.ph('needs', 'may I delete the old cluster? It cannot be brought back', me='cluster')
        self.ph('needs', 'may I make 5 short runs on the Claude plan for the spike alt-texts?', me='images')
        os.kill(int((self.dir / 'scenes/dns.pid').read_text()), signal.SIGKILL)  # its own pid, written down when it started
        # The automation: run once by hand, then its record is dated to the night.
        self.ph('auto', 'add', 'nightly-backup', '--when', 'daily 02:30', '--cmd', 'sh backup.sh', '-c', str(self.dir / 'code/harbor'))
        self.ph('auto', 'run', 'nightly-backup')
        runs = self.dir / 'ph/auto/runs.jsonl'
        for _ in range(60):
            if runs.exists() and '"failed"' in runs.read_text():
                break
            time.sleep(.5)
        v = json.loads(runs.read_text().splitlines()[-1])
        night = int(time.mktime(time.strptime(time.strftime('%Y-%m-%d') + ' 02:30', '%Y-%m-%d %H:%M')))
        v.update(trigger='clock', scheduled_at=night, start=night, end=night + 95)
        runs.write_text(json.dumps(v, separators=(',', ':')) + '\n')
        self.ph('focus', 'checkout')

    def down(self):
        f = self.dir / 'daemon.pid'
        if f.exists():
            try:
                os.kill(int(f.read_text()), signal.SIGTERM)
            except ProcessLookupError:
                pass
            f.unlink()
        time.sleep(1)
        for x in (self.sock, self.sock + '.lock'):
            pathlib.Path(x).unlink(missing_ok=True)


if __name__ == '__main__':
    getattr(World(sys.argv[2]), sys.argv[1])()
