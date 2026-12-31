#!/usr/bin/env python3
"""Records what the real Claude Code, Codex and Copilot draw and get at the questions of run.py, for phfake to play it in the workflows:

    make record [AGENTS="codex copilot claude"]

The real programs run as in run.py, with a scripted model, in a folder of the trial, with no login. The ph of the trial writes down each pane
(src/tape.rs). The place of the trial is taken out, and nothing is kept if the name of whoever runs it, of their Mac or their home is in it."""
import base64, getpass, json, os, pathlib, re, shutil, socket, subprocess, sys, time
import run
from run import ROOT, Agent, Rig
LINES = {'claude': ['trust', 'yes', 'no', 'changed', 'start'], 'codex': ['trust', 'yes', 'no', 'changed', 'long', 'two'], 'copilot': ['trust', 'yes', 'no', 'changed', 'long', 'two']}

def clean(tape, place):
    """One piece for all that was drawn between two keys. As many letters for the place of the trial as it has, or the rows would shift."""
    all = []
    for kind, b in map(json.loads, tape.read_text().splitlines()):
        b = base64.b64decode(b)
        if all and kind == all[-1][0] == 'out': all[-1][1] += b
        else: all.append([kind, b])
    stand = '/private/tmp/' + 'trial'.ljust(len(place) - 13, '-')
    # Also where only the end of the path is shown, as in a question about a rule for this folder.
    name = place.split('/')[3]
    for e in all: e[1] = e[1].replace(place.encode(), stand.encode()).replace(name.encode(), 'trial'.ljust(len(name), '-').encode())
    return all

def private(all):
    """What of a person is in it: also where a row was broken in the middle of a word, so without what breaks it."""
    text = b''.join(b for _, b in all); bare = re.sub(rb'\x1b\[[\d;?]*[a-zA-Z]|[\s\xe2\x94\x82]', b'', text)
    words = {'the user name': getpass.getuser(), 'the name of the Mac': socket.gethostname().split('.')[0], 'the home folder': os.path.expanduser('~'), 'the place of the trial': 'ph-lead-eval'}
    return [kind for kind, w in words.items() if w and (w.encode() in text or w.encode() in bare)]

def version(name): return subprocess.run([shutil.which(name), '--version'], capture_output=True, text=True).stdout.split('\n')[0].strip()

def main():
    return any([record(name)[0] for name in sys.argv[1:] or list(LINES)])

def record(name):
    """The lines of run.py with one agent: its tapes, and the questions as ph hands them to the Floor. How many tapes were not kept, and where they are."""
    bad = 0
    out = ROOT / 'tmp/recorded' / ('%s-%d' % (name, time.time())); out.mkdir(parents=True)
    raw = out / 'raw'; raw.mkdir()
    start = Rig.start
    def with_tapes(self, start=start): self.env['PH_TAPES'] = str(raw); start(self)
    cards, card = [], Rig.card
    def with_cards(self, pane, *more):
        q = card(self, pane, *more); cards.append({**{k: q[k] for k in ('pane', 'text', 'yes', 'no', 'cut')}, 'options': [{'words': o['words']} for o in q['options']]}); return q
    Rig.start, Rig.card = with_tapes, with_cards
    try:
        with Rig() as rig:
            place = str(rig.dir)
            for line in Agent(rig, name).lines():
                if line.__name__ in LINES[name]: t = time.time(); line(); print('  taken  %-8s %-8s %4.1f s' % (name, line.__name__, time.time() - t), flush=True)
    finally: Rig.start, Rig.card = start, card
    for tape in sorted(raw.glob(name + '*.tape')):
        all = clean(tape, place)
        if found := private(all): bad += 1; print('  NOT KEPT  %s: %s is in it, at %s' % (tape.name, ' and '.join(found), ', '.join('piece %d of %d (%s)' % (i, len(all), k) for i, (k, b) in enumerate(all) if private([[k, b]]))[:200])); continue
        (out / tape.name).write_text(''.join(json.dumps([k, base64.b64encode(b).decode()]) + '\n' for k, b in all))
        print('  kept   %s, %d pieces, %d kB' % (out / tape.name, len(all), (out / tape.name).stat().st_size // 1000))
    # What a pane that is not the agent's drew is nobody's business.
    for tape in raw.glob('*.tape'): tape.unlink()
    raw.rmdir()
    # The place of the trial has a number in it, which is another one each time.
    same = lambda s: s.replace(place, '/the/trial').replace(place.split('/')[3], 'the-trial')
    (out / (name + '.cards.json')).write_text(json.dumps({'version': version(name), 'cards': [{**q, 'text': same(q['text'])} for q in cards]}, indent=1, ensure_ascii=False) + '\n')
    return bad, out

if __name__ == '__main__': sys.exit(main())
