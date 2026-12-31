"""Record a program's raw output bytes inside our own tmux server (-L emulators), never the owner's.

tmux answers the program's terminal queries like a real terminal, pipe-pane -O copies every byte the
program writes, and resize-window gives a real SIGWINCH. Usage: drive.py <scenario> <outdir>
"""
import os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
SOCK = "emulators"
SETTLE = 0.8


def tmux(*args, check=True):
    return subprocess.run(["tmux", "-L", SOCK, *args], capture_output=True, text=True, check=check).stdout


class Rec:
    def __init__(self, out, cmd, cwd):
        self.out, self.k = out, 0
        os.makedirs(os.path.join(out, "live"), exist_ok=True)
        for f in ("stream.bin", "timing.tsv"):
            if os.path.exists(os.path.join(out, f)):
                os.remove(os.path.join(out, f))
        self.events = ["0\tinit\t120 40"]
        tmux("-f", "/dev/null", "new-session", "-d", "-s", "rec", "-x", "120", "-y", "40",
             "-c", cwd, f"sleep 2; exec {cmd}", ";", "source-file", os.path.join(HERE, "tmux.conf"))
        tmux("pipe-pane", "-O", "-t", "rec", f"python3 {HERE}/rec_sink.py {out}")
        time.sleep(1.5)

    def offset(self):
        time.sleep(SETTLE)
        p = os.path.join(self.out, "stream.bin")
        return os.path.getsize(p) if os.path.exists(p) else 0

    def cp(self, label):
        off = self.offset()
        self.events.append(f"{off}\tcp\t{label}")
        with open(os.path.join(self.out, "live", f"{self.k}.txt"), "w") as f:
            f.write(tmux("capture-pane", "-p", "-e", "-t", "rec"))
        self.k += 1

    def resize(self, c, r):
        self.cp(f"before-resize-{c}x{r}")
        self.events.append(f"{self.offset()}\tresize\t{c} {r}")
        tmux("resize-window", "-t", "rec", "-x", str(c), "-y", str(r))

    def keys(self, *ks, lit=False):
        tmux("send-keys", "-t", "rec", *(["-l"] if lit else []), *ks)

    def type(self, s):
        self.keys(s, lit=True)

    def wait_for(self, pattern, timeout=60):
        t = time.time()
        while time.time() - t < timeout:
            if re.search(pattern, tmux("capture-pane", "-p", "-t", "rec")):
                return True
            time.sleep(0.3)
        print(f"timeout waiting for {pattern!r}", file=sys.stderr)
        return False

    def screen(self):
        return tmux("capture-pane", "-p", "-t", "rec")

    def finish(self):
        self.cp("end")
        tmux("pipe-pane", "-t", "rec", check=False)
        time.sleep(0.5)
        tmux("kill-session", "-t", "rec", check=False)
        with open(os.path.join(self.out, "events.tsv"), "w") as f:
            f.write("\n".join(self.events) + "\n")


def shell(r):
    for c in [
        "CLICOLOR_FORCE=1 ls -G /usr/bin | head -40",
        "for i in $(seq 0 15); do printf '\\e[48;5;%dm %3d ' $i $i; done; printf '\\e[0m\\n'",
        "printf '\\e[1mbold\\e[0m \\e[2mfaint\\e[0m \\e[3mitalic\\e[0m \\e[4munder\\e[0m \\e[7minverse\\e[0m \\e[38;2;255;100;0mtruecolor\\e[0m\\n'",
        "python3 -c \"print('long-line-' * 40)\"",
        "echo 'wide: 日本語のテキスト 中文 한국어 | end'",
        "echo 'emoji: 😀 🚀 ✅ ❤️ 👍🏽 👨‍👩‍👧 🇩🇪 | end'",
        "echo 'combining: e\u0301 a\u0308 n\u0303 | end'",
    ]:
        r.type(c); r.keys("Enter"); time.sleep(0.3)
    r.cp("after-text")
    r.type("git -C ghostty log --graph --oneline --color=always -25 | cat"); r.keys("Enter")
    r.cp("after-git")
    r.resize(80, 24)
    r.type("echo 'wide after resize: 日本語 😀 | end'"); r.keys("Enter")
    r.cp("small")
    r.resize(120, 40)
    r.type("seq 1 60"); r.keys("Enter")


def nvim(r):
    r.wait_for("~", 10)
    r.cp("open")
    r.type(":vsplit"); r.keys("Enter"); r.keys("C-d"); r.keys("C-d")
    r.cp("split-scroll")
    r.keys("C-w", "l"); r.type("Gonew line typed in insert mode with 日本 and 🚀"); r.keys("Escape")
    r.type("ggVjjj")
    r.cp("visual")
    r.keys("Escape")
    r.resize(80, 24)
    r.type(":help windows"); r.keys("Enter"); time.sleep(0.5)
    r.cp("help-small")
    r.resize(120, 40)
    r.keys("C-d")


def htop(r):
    time.sleep(3)
    r.cp("running")
    r.resize(80, 24)
    time.sleep(2)
    r.cp("small")
    r.resize(120, 40)
    time.sleep(2)


def agent(prompt, trust_pat):
    def run(r):
        time.sleep(4)
        s = r.screen()
        if re.search(trust_pat, s, re.I):
            if re.search(r"❯ *\d?\.? *No", s):
                r.keys("Down"); time.sleep(0.3)
            r.keys("Enter"); time.sleep(4)
        r.cp("start")
        r.type(prompt); time.sleep(0.5); r.keys("Enter")
        t = time.time(); approvals = 0; mid = False
        while time.time() - t < 150:
            time.sleep(1.5)
            s = r.screen()
            if not mid and time.time() - t > 6:
                r.cp("streaming"); mid = True
            if re.search(r"Do you want to|Allow|approve|Yes, proceed|\? \(y/n\)|1\. Yes", s) and approvals < 4:
                r.cp(f"permission-{approvals}")
                r.keys("Enter"); approvals += 1; time.sleep(2)
                continue
            if os.path.exists(os.path.join(CWD, "notes.txt")) and time.time() - t > 20:
                break
        time.sleep(6)
        r.resize(80, 24)
        time.sleep(1)
        r.cp("small")
        r.resize(120, 40)
        time.sleep(1)
    return run


GH = None
CWD = None
PROMPT = "List the files in this folder, then create notes.txt containing 30 numbered lines of a short poem about terminals. Keep the reply brief."
SCEN = {
    "shell": ("env ZDOTDIR=tmp/zdot zsh -d", shell),
    "nvim": ("nvim --clean sample.c", nvim),
    "htop": ("htop", htop),
    "claude": (os.path.expanduser("~/.local/bin/claude"), agent(PROMPT, r"trust")),
    "codex": (os.path.expanduser("~/.local/bin/codex"), agent(PROMPT, r"trust|Yes, continue|allow Codex")),
}

if __name__ == "__main__":
    name, out, cwd, GH = sys.argv[1], os.path.abspath(sys.argv[2]), os.path.abspath(sys.argv[3]), sys.argv[4]
    CWD = cwd
    cmd, fn = SCEN[name]
    r = Rec(out, cmd, cwd)
    try:
        fn(r)
    finally:
        r.finish()
