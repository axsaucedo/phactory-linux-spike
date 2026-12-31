import os, tty
tty.setraw(0)
while True:
    d = os.read(0, 64)
    if d == b"\x04": break
    os.write(1, d)
