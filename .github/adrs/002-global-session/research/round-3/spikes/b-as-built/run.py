"""The phantom as it is in ph, on the case of ../q1-which-shape: python3 run.py PASS [1 6 ...]
Its scripts are used as they are, but for the name (the pane and its folder were called lead then), the lock, the count (runs.txt
here, 6 at most) and the setting up: nothing is added to the page of text, only the main session of each project to tasks.md."""
import pathlib, shutil, sys
HERE = pathlib.Path(__file__).resolve().parent
OLD = HERE.parent / 'q1-which-shape'
sys.path.insert(0, str(OLD))
import world
src = (OLD / 'run.py').read_text().split("\nif __name__ == '__main__':")[0]
src = src.replace("'lead'", "'phantom'").replace("--name lead", "--name phantom")
src = src.replace("/ 'runs.txt'", "/ '../b-as-built/runs.txt'").replace('spike, 20)', 'spike, 6)')
run = {'__name__': 'run', '__file__': str(OLD / 'run.py')}
exec(compile(src, 'run.py', 'exec'), run)
ROOT = world.ROOT
run['LOCK'] = ROOT / 'tmp/model.lock'

files = world.World.files
def renamed(self):
    files(self)
    for a in ('claude', 'codex'):
        f = self.dir / 'bin' / a
        f.write_text(f.read_text().replace('"$PH_PANE" = lead', '"$PH_PANE" = phantom'))
    m = self.dir / 'ph/mandate.md'
    m.write_text(m.read_text().replace('the lead', 'the phantom'))
world.World.files = renamed

if __name__ == '__main__':
    pas, ns = sys.argv[1], [int(x) for x in sys.argv[2:]] or [1]
    (ROOT / 'tmp/bin').mkdir(parents=True, exist_ok=True)
    shutil.copy(ROOT / 'target/release/ph', ROOT / 'tmp/bin/ph')
    w = world.World('phantom' + pas)
    w.up()
    try:
        run['real'](w, 'sonnet', 'b')
        w.ph('setup', '--phantom')
        lead = w.dir / 'ph/phantom'
        k = lead / 'tasks.md'
        k.write_text(k.read_text().replace('## Projects\n', (OLD / 'texts/projects.md').read_text(), 1))
        talk = run['start']('b', w, lead)
        for n in ns:
            if n == 6:
                talk = run['start']('b', w, lead)
            run['ask']('b', w, talk, n, 'sonnet', 'phantom')
    finally:
        w.down()
