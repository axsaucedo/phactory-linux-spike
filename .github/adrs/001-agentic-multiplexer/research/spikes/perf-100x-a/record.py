#!/usr/bin/env python3
"""What ph sends to a client over time, for play.py: the same daemon and panes as scenes.py. tmp/play/<name>.json is a list
of [ms, base64]; "work" ends with two agents at work and holds all that came before; the others go on from there."""
import base64, json, time
import scenes as s
from scenes import sc, ROOT
OUT = ROOT / "tmp/play"; OUT.mkdir(parents=True, exist_ok=True)
def main():
    d = sc.Daemon(); log = []; t0 = [time.time()]
    feed = sc.Client.feed
    sc.Client.feed = lambda self, b: (log.append([round((time.time() - t0[0]) * 1000, 1), base64.b64encode(b).decode()]), feed(self, b))[1]
    def cut(name):
        (OUT / f"{name}.json").write_text(json.dumps(log)); print(name, len(log), "writes", sum(len(b) for _, b in log) * 3 // 4, "bytes", log[-1][0] if log else 0, "ms"); log.clear(); t0[0] = time.time()
    try:
        d.look("sidebar=on"); c = sc.Client(d); s.panes(d); c.run(1.5); d.say("a", "work"); d.say("b", "work"); c.run(1.5); cut("work")
        c.run(3); cut("atwork")
        for _ in range(4):
            d.do("focus", pane="t2"); c.run(0.5); d.do("focus", pane="a"); c.run(0.5)
        cut("tabs")
        for _ in range(4):
            d.do("focus", pane="b"); c.run(0.5); d.do("focus", pane="a"); c.run(0.5)
        cut("panes")
        for p in "ab": d.say(p, "finish")
        c.run(8); log.clear(); t0[0] = time.time(); c.run(3); cut("rest")
    finally: d.close()
main()
