#!/usr/bin/env python3
"""The whole of it: a build of ph, its own client and its own shader in a real Ghostty window, with two agents at work and
then at rest.   usage: live.py PH SHADER.glsl NAME"""
import pathlib, shutil, sys, time, zlib
import scenes as s
from scenes import sc, ROOT
from win import Window, HERE, TMP
ph, glsl, name = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2]).read_text(), sys.argv[3]
sc.PH = ph; shutil.rmtree(ROOT / "tmp/shader-check", ignore_errors=True); d = sc.Daemon(); w = None
try:
    d.look("sidebar=on"); c = sc.Client(d); s.panes(d); c.run(1); c.s.close(); parts = [TMP / f"live-{name}-{i}.glsl" for i in (1, 2)]
    parts[0].write_text(glsl); parts[1].write_text(glsl.replace("#define PART 1", "#define PART 2", 1))
    w = Window([str(p) for p in parts], command=f"/usr/bin/env PH_SOCK={d.sock} PH_DIR={ROOT}/tmp/shader-check PH_SHADER={zlib.crc32(glsl.encode()):08x} {sys.executable} -B {HERE / 'focus.py'} {ph} attach")
    time.sleep(2)
    for r in range(2):
        for p in "ab": d.say(p, "work")
        time.sleep(2); w.cost(f"live, work: {name}", 5)
        if r == 0:
            for i in range(6): w.shot(TMP / f"out/live-{name}-{i}.png")
        for p in "ab": d.say(p, "finish")
        time.sleep(9); w.cost(f"live, rest: {name}", 5)
finally:
    if w: w.close()
    d.close()
