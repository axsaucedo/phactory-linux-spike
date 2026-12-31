"""off.py OUT.png MODE   the patched shader without a window, as tools/shadercheck.py does it."""
import sys, scene
from scene import sc
d = scene.start()
try:
    c = sc.Client(d); scene.says(d); c.run(1.5); sh = sc.Shader()
    for m in sys.argv[2:]:
        scene.mode(d, m); c.run(1); sh.run(c.image(), c.pal).save(sys.argv[1].replace(".png", f"-{m}.png"))
finally: d.close()
