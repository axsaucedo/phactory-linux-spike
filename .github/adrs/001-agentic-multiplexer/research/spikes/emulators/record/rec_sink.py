"""pipe-pane sink: append every byte the pane's program writes to stream.bin, plus offset/time to timing.tsv."""
import os, sys, time

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
t0 = time.time()
with open(os.path.join(out, "stream.bin"), "ab", buffering=0) as s, open(os.path.join(out, "timing.tsv"), "a") as t:
    off = 0
    while True:
        b = os.read(0, 65536)
        if not b:
            break
        s.write(b)
        off += len(b)
        t.write(f"{off}\t{time.time() - t0:.4f}\n")
        t.flush()
