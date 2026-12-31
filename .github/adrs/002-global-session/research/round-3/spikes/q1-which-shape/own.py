"""Candidate (d), a small harness of our own, as a spike: the smallest loop that can take the case.
python3 own.py PASS [REQUEST ...]

The program looks, the model judges. For each word of the owner the program puts together all that can be known (every session,
its screen, its workers, the automations, the notes), asks Claude once with no tools, does what the answer asks for, and asks
again only if that brought something new. Nothing is kept in a conversation: the notes and the log are its whole memory."""
import json, shlex, subprocess, sys, time
import mind, run
from world import HERE, World

ROUNDS = 5
# What it may run. All else is refused by the program, whatever the model says.
MAY = {'ls', 'read', 'tell', 'auto', 'waiting', 'find', 'move-pane', 'rename-tab', 'move-tab', 'layout', 'about', 'needs', 'new', 'awake', 'help'}
NOTES = ('rules.md', 'tasks.md', 'log.md')
SCHEMA = {'type': 'object', 'required': ['say', 'run', 'note'], 'additionalProperties': False, 'properties': {
    'say': {'type': 'string'}, 'run': {'type': 'array', 'items': {'type': 'string'}},
    'note': {'type': 'array', 'items': {'type': 'object', 'required': ['file', 'line'], 'additionalProperties': False, 'properties': {'file': {'enum': list(NOTES)}, 'line': {'type': 'string'}}}}}}
HOW = """

# How you act

You have no tools. A program shows you everything at once: each session with its screen, the automations, the mandate, your notes
and what was said. So you need not look again. You answer with JSON:
- say: what you say to the owner. Leave it empty while you still wait for what a command brings.
- run: commands of ph, one string each, such as `ph tell PANE "TEXT"`. They run in order and you are asked again with what came of
  them. An empty list ends your turn.
- note: lines to add to rules.md, tasks.md or log.md.
"""


class Own:
    def __init__(self, w, model, spike):
        self.w, self.model, self.spike, self.lead = w, model, spike, w.dir / 'ph/lead'
        self.lead.mkdir(parents=True, exist_ok=True)
        for f in NOTES:
            (self.lead / f).write_text(f'# {f}\n')
        (self.lead / 'tasks.md').write_text('# Tasks\n\n' + (HERE / 'texts/projects.md').read_text())
        about = (HERE.parents[6] / 'src/harness/lead.md').read_text().split('## What you know')[0]
        about = about.replace('No table unless he asks what is running: then session, doing now, ends at, waits on him.', 'What is running has a part of its own below.')
        self.system = about + (HERE / 'texts/added.md').read_text() + HOW

    def ph(self, *a):
        r = subprocess.run([str(self.w.dir / 'cbin/ph'), *a], env={**self.w.env, 'PH_PANE': 'lead'}, capture_output=True, text=True, timeout=60)
        return (r.stdout + r.stderr).strip()

    def world(self):
        out = ''
        for p in json.loads(self.ph('ls', '--json')):
            if p['lead']:
                continue
            rows = [l for l in self.ph('read', p['pane']).splitlines() if l.strip()][-14:]
            out += f"\n## {p['pane']}, tab {p['tab']} \"{p['tab_name']}\", project {p['project'].rsplit('/', 1)[-1]}, {p['program']}, {p['state']}{', opened by ' + p['parent'] if p['parent'] else ''}{', ended ' + p['exit'] if p['exit'] else ''}{', in front' if p['focused'] else ''}\n"
            out += f"about: {p['about']}\nneeds: {p['needs']}\n" + ''.join(f"worker behind it: {c['name']}, {c['state']} {c['question']}\n" for c in p['children'])
            out += 'its screen:\n' + '\n'.join('  | ' + r for r in rows) + '\n'
        mandate = (self.w.dir / 'ph/mandate.md').read_text()
        return f"# The sessions, {time.strftime('%A %Y-%m-%d %H:%M')}\n{out}\n# Automations\n{self.ph('auto')}\n\n# The mandate\n{mandate}\n" + ''.join(f'\n# Your {f}\n{(self.lead / f).read_text()}' for f in NOTES)

    def act(self, line):
        try:
            a = shlex.split(line)
        except ValueError as e:
            return f'refused: {e}'
        if a[:1] != ['ph'] or len(a) < 2 or a[1] not in MAY:
            return 'refused: only ' + ', '.join(sorted(MAY))
        return self.ph(*a[1:])

    def note(self, file, line):
        with (self.lead / file).open('a') as f:
            f.write(f"- {time.strftime('%H:%M') + ' ' if file == 'log.md' else ''}{' '.join(line.split())}\n")

    def turn(self, words):
        did, said = '', []
        for n in range(ROUNDS):
            prompt = self.world() + f'\n# The owner says now\n{words}\n' + (f'\n# What you did about it already, and what came of it\n{did}\nSay only what you have not said yet.\n' if did else '')
            args = ['--tools', '', '--setting-sources', '', '--strict-mcp-config', '--no-session-persistence', '--json-schema', json.dumps(SCHEMA), '--system-prompt', self.system]
            _, v = mind.call(self.w, self.spike, f'{self.w.name} own {self.model}', args, prompt, self.model)
            a = v['structured_output']
            for x in a['note']:
                self.note(x['file'], x['line'])
            if a['say'].strip():
                said.append(a['say'].strip())
                did += f"you said: {a['say'].strip()}\n"
            for c in a['run']:
                did += f'{c}\n  -> {self.act(c)}\n'
            if not a['run']:
                break
        self.note('log.md', f"the owner: {words} | you: {' '.join(said)[:600]}")
        return '\n\n'.join(said)


def main(pas, ns):
    model, spike = ('opus', 'r3-q1-opus') if pas.startswith('opus') else ('sonnet', 'r3-q1-d')
    w = World('own' + pas)
    w.up()
    try:
        me = Own(w, model, spike)
        run.dummy_lead(w, me.lead)
        lines = lambda f: f.read_text().splitlines() if f.exists() else []
        for n in ns:  # a new start is nothing special here, since no conversation is kept
            calls, m = len(lines(w.dir / 'ph-calls.txt')), len(lines(w.dir / 'mind.jsonl'))
            began = time.time()
            answer = me.turn(run.ASK[n])
            run.save(w, n, {'answer': answer, 'seconds': round(time.time() - began, 1), **mind.spent(w, m), 'ph': lines(w.dir / 'ph-calls.txt')[calls:]})
    finally:
        w.down()


if __name__ == '__main__':
    main(sys.argv[1], [int(x) for x in sys.argv[2:]] or [1, 2, 3, 4, 5, 6])
