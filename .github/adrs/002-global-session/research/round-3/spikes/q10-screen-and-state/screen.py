# What the owner's window would show: attaches a client in a pty of its own for 2 s and prints the last picture.
import fcntl, json, os, pty, select, struct, subprocess, sys, termios, time
cols, rows = int(sys.argv[1]), int(sys.argv[2]); ph = os.environ["PHBIN"]
pid, fd = pty.fork()
if pid == 0:
    time.sleep(0.2); os.environ["TERM"] = "xterm-256color"; os.environ.pop("PH_PANE", None); os.execv(ph, [ph, "attach"])
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
out, end = b"", time.time() + 2.5
while time.time() < end:
    if select.select([fd], [], [], 0.1)[0]:
        try: out += os.read(fd, 65536)
        except OSError: break
subprocess.run([ph, "press", "C-a d"], capture_output=True)   # leave as he would
shot = json.loads(subprocess.run([ph, "screen-text", str(cols), str(rows)], input=out, capture_output=True).stdout)
print("\n".join("".join(c or " " for c in row).rstrip() for row in shot["cells"]))
os.close(fd); os.waitpid(pid, 0)
