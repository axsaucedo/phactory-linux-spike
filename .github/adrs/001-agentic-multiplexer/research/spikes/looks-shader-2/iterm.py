#!/usr/bin/env python3
"""What ph looks like in iTerm2: a still and a clip of today's ph and of the best cells can do.

It never runs your iTerm2. It runs a copy of the app in ./tmp under another name and bundle id, with a
home folder of its own, so your profiles and settings are neither read nor written; it checks that your
iTerm2 files are the same afterwards, takes the copy out of macOS's list of apps and deletes it.

macOS asks whether "PhTest" may find devices on the local network, in a question that comes to the front:
iTerm2 does that on its own at start. Press Don't Allow. For that reason, run it only when you want to."""
import hashlib, os, pathlib, plistlib, shutil, signal, subprocess, sys, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent / "tools"))
import run
from stage import HERE, TMP, PH, Stage, tool
APP, HOME, ID, REAL = TMP / "PhTest.app", TMP / "ithome", "com.phactory.lookstest", pathlib.Path.home()
LS = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"

def his():
    out = {}
    for p in [REAL / "Library/Application Support/iTerm2", REAL / ".iterm2", REAL / "Library/Saved Application State", REAL / "Library/HTTPStorages", REAL / "Library/Caches", REAL / "Library/Preferences"]:
        for f in (sorted(p.rglob("*")) if p.name in ("iTerm2", ".iterm2") else sorted(p.glob("*")) if p.exists() else []):
            if p.name in ("iTerm2", ".iterm2") or "iterm" in f.name.lower() or ID in f.name:
                out[str(f)] = hashlib.md5(f.read_bytes()).hexdigest() if f.is_file() else "dir"
    return out

def prepare():
    shutil.rmtree(APP, ignore_errors=True); shutil.rmtree(HOME, ignore_errors=True)
    subprocess.run(["cp", "-Rc", "/Applications/iTerm.app", str(APP)], check=True)
    f = APP / "Contents/Info.plist"; p = plistlib.loads(f.read_bytes())
    for k in ("CFBundleURLTypes", "CFBundleDocumentTypes", "UTExportedTypeDeclarations", "UTImportedTypeDeclarations", "NSServices", "SUFeedURL", "SUFeedURLForFinal", "SUFeedURLForTesting"): p.pop(k, None)
    p.update(CFBundleIdentifier=ID, CFBundleName="PhTest", SUEnableAutomaticChecks=False); f.write_bytes(plistlib.dumps(p))
    (APP / "Contents/embedded.provisionprofile").unlink(missing_ok=True)
    subprocess.run(["codesign", "--force", "--deep", "-s", "-", str(APP)], check=True, capture_output=True)

def main():
    before = his(); prepare(); pid = None
    s = Stage("iterm", look="1", window=False)
    try:
        cmd = s.dir / "cmd.sh"; env = {k: v for k, v in s.env.items() if k.startswith("PH_") or k in ("LANG", "PATH")}
        cmd.write_text("#!/bin/bash\n" + "".join(f"export {k}={v!r}\n" for k, v in env.items()) + f"export HOME={str(REAL)!r}\nexec {str(PH)!r} attach\n"); cmd.chmod(0o755)
        col = lambda r, g, b: {"Red Component": r, "Green Component": g, "Blue Component": b, "Color Space": "sRGB"}
        prof = {"Name": "ph", "Guid": "PH-LOOKS-TEST", "Custom Command": "Yes", "Command": str(cmd), "Normal Font": "MesloLGS-NF-Regular 13", "Columns": 120, "Rows": 32,
                "Background Color": col(0, 0, 0), "Foreground Color": col(.73, .73, .73), "Cursor Color": col(.73, .73, .73), "Prompt Before Closing 2": 0, "Close Sessions On End": True, "Use Bold Font": True, "Window Type": 0}
        pref = HOME / "Library/Preferences"; pref.mkdir(parents=True)
        (pref / f"{ID}.plist").write_bytes(plistlib.dumps({"moveToApplicationsFolderAlertSuppress": True, "New Bookmarks": [prof], "Default Bookmark Guid": "PH-LOOKS-TEST", "PromptOnQuit": False, "OnlyWhenMoreTabs": False, "SUEnableAutomaticChecks": False, "NSQuitAlwaysKeepsWindows": False, "NoSyncTipsDisabled": True, "NoSyncOnboardingWindowHasBeenShown": True, "NoSyncHaveUsedCopyMode": True}))
        subprocess.run(["defaults", "import", ID, str(pref / f"{ID}.plist")], check=True)   # the settings are read from the real home, under the copy's own name
        # Asked in the background to open a folder it makes a window at once, as Ghostty does; without one it makes none.
        # TMUX and PH_PANE are set so that a login shell, should it ever start one, leaves your tmux alone.
        (TMP / "room").mkdir(exist_ok=True)
        subprocess.run(["open", "-g", "-n", "-a", str(APP), str(TMP / "room"), "--env", f"CFFIXED_USER_HOME={HOME}", "--env", "TMUX=none", "--env", "PH_PANE=none"], check=True)
        for _ in range(150):
            time.sleep(0.2)
            r = subprocess.run(["pgrep", "-f", f"{APP}/Contents/MacOS/iTerm2"], capture_output=True, text=True).stdout.split()
            if not r: continue
            pid = int(r[0]); w = [l.split() for l in subprocess.run([str(tool("winid")), r[0]], capture_output=True, text=True).stdout.splitlines()]
            w = [x for x in w if float(x[3]) > 600]
            if w: s.wid = w[0][0]; break
        else: print("no window", w); return
        time.sleep(2); s.scene(); time.sleep(0.5)
        for n, k, t in (("iterm-today", "look=2", "iTerm2: ph as it is today"), ("iterm-best", run.S["cells-best"]["knobs"], "iTerm2: the best cells can do")):
            run.reset(s, k); s.shot(TMP / "full" / f"{n}.png"); r, cap = s.record(60, n); time.sleep(0.6); run.cells(s); s.record_end(r, cap, HERE / "media" / f"{n}.mp4")
            print(n, flush=True)
    finally:
        if pid: os.kill(pid, signal.SIGTERM); time.sleep(2)
        subprocess.run(["pkill", "-f", f"{APP}/Contents/MacOS/iTerm2"])   # its session server outlives it
        s.close()
        subprocess.run(["defaults", "delete", ID], capture_output=True); (REAL / f"Library/Preferences/{ID}.plist").unlink(missing_ok=True)
        subprocess.run([LS, "-u", str(APP)], capture_output=True)
        left = subprocess.run(["pgrep", "-fl", str(TMP / "PhTest.app")], capture_output=True, text=True).stdout
        shutil.rmtree(APP, ignore_errors=True)
        after = his(); print("your iTerm2 files that changed:", [k for k in {**before, **after} if before.get(k) != after.get(k)] or "none", "| processes left:", left.strip() or "none")
main()
