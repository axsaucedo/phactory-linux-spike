"""A daemon of the patched ph with invented sessions in it: programs named claude, codex and copilot are the
repository's fake agent under those names. Shared by off.py (no window) and shots.py (one Ghostty window)."""
import os, pathlib, shutil, sys
HERE = pathlib.Path(__file__).resolve().parent; TMP = pathlib.Path(__file__).resolve().parents[6] / "tmp"
sys.path.insert(0, str(TMP / "ph/tools"))
os.environ["PH_SHADER_SOCK"] = "~/.ph-logos"
import shadercheck as sc
BIN = TMP / "bin"; MARKS = TMP / "marks"
def start(real=False):
    BIN.mkdir(exist_ok=True)
    for n in ("claude", "codex", "copilot", "zsh"): shutil.copy2(sc.FAKE, BIN / n)
    # Daemon drops PH_*, so the folder of the marks goes in by a wrapper.
    w = TMP / "ph-marks"; w.write_text(f"#!/bin/sh\nexport PH_MARKS='{MARKS}'\nexec '{TMP}/ph/target/release/ph' \"$@\"\n"); w.chmod(0o755); sc.PH = w
    (MARKS / "mode").write_text("none"); d = sc.Daemon()
    def go(op, name, prog, folder, **k):
        f = d.dir / folder; f.mkdir(exist_ok=True); d.do(op, name=name, argv=[str(BIN / prog), "sh" if prog == "zsh" else "agent"], cwd=str(f), **k)
    go("newtab", "a", "claude", "api"); go("split", "b", "codex", "api", pane="a", data="v"); go("split", "s", "zsh", "api", pane="b", data="h")
    go("newtab", "t2", "codex", "docs"); go("newtab", "t3", "copilot", "deploy"); go("newtab", "t4", "zsh", "notes"); go("newtab", "t5", "claude", "web"); go("newtab", "t6", "copilot", "infra")
    d.look("sidebar=on"); d.look("colours=always"); d.do("focus", pane="a")
    return d
def says(d):
    for p, s in (("a", "work"), ("b", "ask"), ("t3", "work"), ("t5", "finish"), ("t2", "work")): d.say(p, s)
def mode(d, m):
    (MARKS / "mode").write_text(m); d.look("glow=low"); d.look("glow=medium")
