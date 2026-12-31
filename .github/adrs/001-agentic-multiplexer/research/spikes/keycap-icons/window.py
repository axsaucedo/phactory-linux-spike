"""A real window of ph to put the icons in: the daemon of a build on a socket of its own, read as tools/shadercheck.py
reads it, with ph's own shader run over it. The cells that hold a sign or a tab's number today are blanked first."""
import os, pathlib, re, shutil, subprocess, sys, time
import numpy as np
from PIL import Image
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[5]
sys.path.insert(0, str(ROOT / 'tools'))
import shadercheck as sc
BUILD = pathlib.Path(os.environ.get('PH_BUILD', ROOT)); sc.PH, sc.FAKE = BUILD / 'target/release/ph', BUILD / 'target/tools/release/phfake'
sc.ROWS = 20
CW, CH = sc.CW, sc.CH

class Daemon(sc.Daemon):
    def __init__(self):                                      # as there, with a folder of its own too: no logos, no settings of anybody
        self.sock = os.path.expanduser(f'~/.ph-keycaps-{os.getpid()}.sock'); self.dir = ROOT / 'tmp/keycaps/run'; shutil.rmtree(self.dir, ignore_errors=True); self.dir.mkdir(parents=True)
        env = {k: v for k, v in os.environ.items() if not k.startswith(('PH_', 'TMUX'))}
        env |= dict(PH_DIR=str(self.dir / 'ph'), PH_DEFAULT_CMD=f'{sc.FAKE} sh', PH_POWER_FILE=str(self.dir / 'power'), PH_NOTIFY_DRY=str(self.dir / 'notify'))
        self.p = subprocess.Popen([sc.PH, 'daemon', self.sock, self.dir / 'layout.json'], env=env, cwd=self.dir, stderr=subprocess.DEVNULL)
        self.power('mains')
        while not os.path.exists(self.sock): time.sleep(.01)

class Client(sc.Client):
    def feed(self, b): super().feed(re.sub(rb'\x1b\[58;[\d;]*m', b'', b))      # pyte takes the colour of an underline for that of the letter

SIGNS = {'+': 'new', '@': 'auto', '/': 'projects', '=': 'settings', '?': 'keys'}
def text(c, y): return ''.join((c.screen.buffer[y][x].data or ' ')[:1] for x in range(sc.COLS))
def blank(c, x, y): c.screen.buffer[y][x] = c.screen.buffer[y][x]._replace(data=' ')
def words(c, x, y, s, like):
    for i, ch in enumerate(s): c.screen.buffer[y][x + i] = like._replace(data=ch)

def shot(c, sh, turn, icons=True):
    """The window after the shader, and where each icon goes: name, cell, in front."""
    buf, places = c.screen.buffer, []
    was = {y: dict(buf[y]) for y in range(sc.ROWS)}           # ph sends a row again only when it changes, so ours is put back
    foot = next(y for y in range(sc.ROWS) if 'Settings' in text(c, y))
    inner = next(x for x in range(1, sc.COLS) if text(c, foot)[x] == '│')
    # The switch is not in this build: its row is ours, over Settings, and the thin line moves up for it.
    for x in range(1, inner): buf[foot - 2][x] = buf[foot - 1][x]; blank(c, x, foot - 1)
    words(c, 2, foot - 1, '~  By project', buf[foot][5])
    for y in range(1, sc.ROWS - 1):
        s = text(c, y)[2]
        if s in SIGNS or s == '~':
            if y < 6 or y >= foot - 1: places.append((SIGNS.get(s, 'project'), 2, y))
    row = text(c, 0)
    tabs = [(m[1], m.start(1), 0) for m in re.finditer(r'(?<= )([1-9]) \w', row)]
    if icons:
        for _, x, y in places + tabs: blank(c, x, y)
    pal = list(c.pal); pal[34] = turn << 8 | 255
    front = pal[26] & 255
    n = pal[39]; at = (n >> 12) / 16                         # the row the sidebar has lit, if it is selected
    raw = c.image(); im = np.asarray(sh.run(raw, pal)).astype(float) / 255
    for y, r in was.items(): buf[y].update(r)
    return im, [(k, x, y, bool(n & 2) and abs(y - at) < .5) for k, x, y in places], [(k, x, y, i == front) for i, (k, x, y) in enumerate(tabs)], turn / 65535, raw, pal

def windows():
    """At 32 cells, with the keys in the sidebar and Automations selected; and at 22, with the keys in a pane."""
    out = {}; d = Daemon()
    try:
        d.look('sidebar=on width=32 colours=always'); c = Client(d); c.run(.4)
        d.agent('newtab', 'a', 'shop'); d.do('kill', pane='p1'); d.agent('split', 'b', pane='a', data='h')
        for n, f in (('t2', 'docs'), ('t3', 'auto'), ('t4', 'web'), ('t5', 'infra')): d.agent('newtab', n, f)
        d.do('focus', pane='a')
        for p, s in (('a', 'the cart loses its discount'), ('b', 'work'), ('t2', 'ask'), ('t4', 'work'), ('t5', 'finish')): d.say(p, s)
        c.run(7.5); sh = sc.Shader(); turn = 0
        d.look('width=22'); c.run(1); out['22'] = shot(c, sh, turn)
        d.look('width=32'); c.run(1); out['plain'] = shot(c, sh, turn, False)
        c.type(b'\x01g'); c.run(.6); c.type(b'\x0b'); c.run(.6); c.type(b'\x1b[B'); c.run(1.2)
        out['32'] = shot(c, sh, turn)
        c.type(b'\x1b[27u'); d.look('shader=off colours=off'); c.run(1); out['off'] = np.asarray(c.image()).astype(float) / 255
    finally: d.close()
    return out
