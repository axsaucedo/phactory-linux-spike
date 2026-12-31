"""The pictures that run.sh times: a window at rest, 60 ms into a switch of tabs, and under a popup, with and without icons; with sparks from one; and while ph waits after C-a."""
import os, pathlib, sys
os.environ['PH_SHADER_SOCK'] = '~/.ph-px-scenes'
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / 'perf-100x-a'))
import scenes as s
sc = s.sc; s.OUT = s.ROOT / 'tmp/cost/scenes'; s.OUT.mkdir(parents=True, exist_ok=True); d = sc.Daemon()
try:
    d.look('sidebar=on'); c = sc.Client(d); s.panes(d); c.run(1.5)
    for k in ('off', 'on'): d.look(f'icons={k}'); c.run(.6); s.save(c, f'rest-{k}')
    c.type(b'\x01'); c.run(.3); s.save(c, 'waiting-on'); assert c.pal[18] & 4; c.type(b'\x1b[27u'); c.run(.3)
    c.type(b'\x1b[<0;20;1M\x1b[<0;20;1m'); c.run(.06); s.save(c, 'press-on'); assert c.pal[251] & 32; c.run(1)      # sparks from the tab in front
    d.do('focus', pane='t2'); c.run(1)
    for k in ('off', 'on'):
        d.look(f'icons={k}'); c.run(.6); d.do('focus', pane='a'); c.run(.06); s.save(c, f'switch-{k}', 60); c.run(1); d.do('focus', pane='t2'); c.run(1)
    c.type(b'\x01w')
    for k in ('off', 'on'): d.look(f'icons={k}'); c.run(1); s.save(c, f'popup-{k}')
    d.look('sidebar=off')
finally: d.close()
