# Can ph outlive the Ghostty it was started from?

2026-12-24, macOS 27.3.1, Ghostty 1.4.0, ph at `307a6f5`. No code of ph was changed.

**Short answer.** macOS does this on purpose. When an app is gone, macOS ends what the app left running, unless the app is allowed to run in the background, and Ghostty is recorded as not allowed. The switch for that should be in System Settings, and it needs no code. We have not tried it. One way of starting the daemon also gets past it, but it costs the access to Documents, Desktop and Downloads, and it goes around that setting. Both need the owner's word, so nothing is built.

## Who sends the signal, and why

`loginwindow` sends SIGTERM (`si_pid` 497, uid 0), 1.2 s after Ghostty is gone (`ways.log`). Its own log says why (`loginwindow.log`):

1. An app dies. loginwindow lists the processes left in the app's *coalition*, a group the kernel keeps for each app. A child is born into it. `setsid`, a double fork and being launchd's child do not leave it. A daemon in daily use is in the coalition of its Ghostty too.
2. It also asks launchd which jobs came from that coalition.
3. It asks the background task manager (BTM) whether the app may run in the background. The answer: "BTM said this application is not allowed to run background processes".
4. It sends SIGTERM to every process of the coalition, one by one, so the programs in the panes get it too and not only the daemon. It unloads the jobs.

It is not Ghostty: `killPid` in its `src/termio/Exec.zig` (tag v1.4.0) sends SIGHUP, and only to the process group of the program in each window.

The first time it is slower, by the same mechanism; we saw this once. While BTM does not know Ghostty yet, what is left is "temporarily allowed", with a check 31 s later. Then Ghostty "was just added by BTM to the database and is not allowed to run in the background", and everything is ended. macOS posts a notification about it then. From that moment the record exists, and the end comes after one second instead of 33.

The "no" looks like the default of macOS. That is our reading of "just added".

## What we tried

All in a real Ghostty of our own, ended with SIGTERM. "Test program" is `sigwatch.c`, which logs each signal and its sender and goes on.

| Way | Daemon after Ghostty is gone | Its panes | Documents, Desktop, Downloads | Seen with |
|---|---|---|---|---|
| Today: `setsid` and two forks | SIGTERM from loginwindow | SIGTERM too | granted, as Ghostty has them | test program, ph |
| Disclaim (`responsibility_spawnattrs_setdisclaim`) | SIGTERM from loginwindow | SIGTERM too | not decided | test program |
| `launchctl submit` | SIGTERM from launchd, then gone | got no signal | not decided | test program |
| `launchctl bootstrap`, plist removed at once | SIGTERM from launchd, then gone | got no signal | not decided | test program |
| The same job, but the daemon forks out of it and the job is removed | **lives** | **live** | not decided | ph |
| Ignore SIGTERM from loginwindow | lives: no SIGKILL came in the 38 s we watched | still get SIGTERM | granted | test program |
| Allow Ghostty in the background | not tried | not tried | should stay | log only |

- **Disclaiming** changes who is responsible for permissions, not the coalition. It is the wrong tool here, so the private symbol is not needed.
- **A launchd job** has a coalition of its own, but launchd remembers which app it came from, and loginwindow unloads it. `submit` also starts a program again when it fails.
- **Leaving the job** is what herdr does (`macos_launchd.rs`). A second Ghostty attached to that daemon, and `ph kill-server` ended it. `ph restart` worked, but the new daemon came from the client and was back in Ghostty's coalition, so a fix belongs in `client::ensure_daemon`. No job was left in `launchctl list`. It is not a few lines: a plist, two calls of `launchctl`, a fork in `ph daemon`, the environment, and what to do when it fails.
- **Ignoring the signal** is wrong. The panes' programs get their own SIGTERM, so ph would stay with dead panes. We expect loginwindow to be the sender at a logout too, and then ph must stop.

## Permissions

Read with `TCCAccessPreflight`, a private call that answers without asking the owner. We did not open a protected folder from a pane. No prompt was logged by macOS.

- Observed: today the daemon has Ghostty's grants for the three folders, and still had them just after Ghostty was gone. Full Disk Access is denied either way. In a pane of the ph that left its job, all three are "not decided".
- Observed: `codesign -d -r-` gives ph the requirement `cdhash H"..."`, because it is only signed ad hoc by the linker.
- Inferred: the first touch of such a folder would raise a prompt naming `ph`, and the grant would be lost at every build that changes the binary. Keeping it needs a signature that stays the same.

## What we recommend

1. The owner allows Ghostty in System Settings, General, Login Items & Extensions, in the list of apps allowed in the background. The place is from what we know of macOS, not looked up on this Mac. Then repeat the test below. It should keep the grants and needs no code. The log suggests two effects: Ghostty stays in the Dock while ph runs, and anything else started from Ghostty lives on too.
2. Only if that fails or he does not want it: build "leave the job" in `ensure_daemon`, knowing that it costs the folder grants and goes around a macOS setting.

## Not seen

The switch itself, a quit with Cmd-Q (we used SIGTERM, which macOS logs as an abnormal death), a crash or SIGKILL of our own Ghostty, a logout, a reboot, and the local network from a pane.

## Do it again

From the root of the worktree, after `make build`. Each run opens one small window behind the others and quits it by its pid.

```sh
R=.github/adrs/001-agentic-multiplexer/research/spikes/outlive-ghostty
clang -o tmp/sigwatch $R/sigwatch.c -framework CoreFoundation
$R/window.sh ways 6 $PWD/$R/ways.sh $PWD 45     # the test program, each way; log in tmp/ways.log
$R/window.sh ph 14 $PWD/$R/ph-ways.sh $PWD      # ph as today in ~/.ph-out-plain, ph that left its job in ~/.ph-out-left
$R/window.sh attach 17 $PWD/$R/attach.sh $PWD   # a second Ghostty attaches to the second one
```

After the switch is on, `plain` in the first run must get no signal. In the second run both daemons must still be there: end them with `kill-server`, with `PH_DIR` set to their folder. `ways.sh` was meant to try leaving the job with the test program too, but its window was gone before that line ran; it was seen with ph only. `ways.log`, `ph.log` and `loginwindow.log` are from our runs, shortened.
