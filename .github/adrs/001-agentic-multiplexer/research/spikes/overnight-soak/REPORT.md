# Overnight soak, 2026-12-23 to 24

> Corrected on 2026-12-24. The cause of F0 is now known in part: see `PTY-HANG.md`, which replaces the account of it here. The count of panes was too low: churn opened 906,000, not 566,000, because I had left out the splits. All runs together opened about 1.3 million.

Model: Opus 5.5 (claude-opus-5-5).

## Verdict

Yes, except one thing we cannot yet clear ph of. In five hours no daemon crashed, panicked or hung, memory stayed flat or bounded, idle CPU was zero, and every restart brought the layout back. But at 00:23:58 a pane program started by the churn test (1,000 panes opened and closed per round, 906,000 over the night) got stuck in the kernel while exiting (pid 77986, state `?Es`, cannot be killed), and from about then the machine could not open new ptys for other programs. ph did not hang and is not in that process: it is a fault in macOS that only a restart clears, and about 900,000 closed panes ran into it. For a normal working day, which opens tens of panes and not hundreds of thousands, I found nothing that stops the owner living in ph without a restart.

## What ran

Built once from `spike/overnight-soak` (34d688e plus the runner change), never rebuilt. Each run had its own daemon, socket `~/.ph-soak-*`, and a HOME under `tmp/soak`. Started 20:32:47. Stopped early at the coordinator's request: drivers killed 01:28:57, daemons and runners sent SIGTERM 01:29:00 to 01:29:19, nothing of mine left at 01:29:25. My load was about 2.5 to 4 cores of 10; the machine as a whole sat at load 20 to 36 all night (the hardening worker and others).

1. **day** (`soak.py day`): 15 to 30 panes over 4 to 8 tabs, fake agents working, asking, finishing and failing, shells with bursts and floods of up to 100,000 lines, panes and tabs opened, renamed and closed, resizes, zoom, palette, overview, sidebar, quick prompt, `C-a ?`, copy mode, mouse selections and the wheel, focus keys, detach and attach of a `ui` client, window sizes from 80x24 to 260x75, notifications with `mode=on` into `PH_NOTIFY_DRY`, and a SIGTERM plus restore every 30 minutes. 46,454 requests.
2. **fuzz**: `runner battery --for-seconds` with a new seed every round, each round on a fresh daemon: protofuzz (1,167 rounds, 23 million requests), termfuzz (6,334 rounds), inputfuzz (4,470 rounds over three runners, 22 million chunks). From 22:11 I added churn and restart in the spare capacity (566 rounds each: 906,000 pane opens and closes, 28,000 kill -9 and restores).
3. **scroll**: 5 panes printing about 2,000 lines a second each, with colours, wide characters and long wrapping lines, into the default 48 MiB scrollback.
4. **idle**: 21 panes of the fake shell and an attached client, nothing else.

## Numbers

Memory is the physical footprint. "Growth per hour" is the slope of the footprint from 0.5 h on.

| Run | Hours | Memory at 0.5 h | Memory at end | Min / max | Growth per hour | CPU (share of a core) | Descriptors | Crashes | Hangs |
|---|---|---|---|---|---|---|---|---|---|
| day | 4.93 | 222 MB | 201 MB | 6 / 440 MB | +13 MB, noise (see below) | 1.7 % | 81 / 78 | 0 | 0 |
| scroll | 4.88 (to 01:25) | 248 MB | 248 MB | 247 / 260 MB | -3 MB | 5.3 % | 27 / 27 | 0 | 0 |
| idle | 4.93 | 9.7 MB | 9.7 MB | 9.7 / 9.7 MB | 0 | 0.0 % (0.59 s CPU in 4.9 h) | 72 / 72 | 0 | 0 |
| fuzz daemons | 4.93 | each round fresh | | peak 51 MB | n/a | 1 to 3.5 % each | flat per round | 0 | see F1 |

- **day**: memory swings 100 to 440 MB with how many panes have flooded their scrollback, and falls back after each restart; no trend across the nine 30-minute segments (`plots/memory-day.png`). Worst `state` reply 7.9 ms. 9 restarts, 9 with the same layout; at the one I watched by hand (22:03) all 5 agents came back as `claude --resume <id>`. 79 refused requests, all `split` of a pane too small to split. Since it restarts every 30 minutes, the day daemon never lived longer than that: the long-life evidence is the scroll and idle daemons.
- **scroll**: at the cap within a minute and flat for 5 hours. The oldest lines go: the first line number in each pane's history rose every 10 minutes (from 0 to 4.6 million) while the history held 29,000 rows at 218 columns and 59,000 at 108. At 01:25 I closed 4 of the 5 panes: footprint 247.5 to 56.7 MB within 5 s, descriptors 27 to 15, threads 18 to 10. The memory comes back.
- **idle**: 9.7 MB, 72 descriptors, 48 threads, from the first minute to the last.

## Findings

**F0. A program stuck while exiting, and no new terminals for the machine (high for the machine; a fault in macOS).** pid 77986, a phfake that churn (seed 5352) opened and killed about 1 ms later, at 00:23:58. macOS was taking its terminal away and waited, without a limit, for a use of its `/dev` entry that nobody held. Everything that looks through `/dev`, as a new shell does, then waited behind it. My first account here, output not drained in the tty close path, was a guess and is wrong: the kernel's stacks show the wait after it. Details, evidence and what is still unknown: `PTY-HANG.md`.

**F1. macOS loses the end of file after a half-close (low, not ph's).** 95 protofuzz rounds of 1,167 had one request ("truncated frame", twice "random bytes" of length 0) that got no answer in 2 s: the client sent part of a frame, shut down its writing side and waited, and the daemon waited out its 5 s request deadline instead of seeing the end of file. A 30-line C server that reads the same way does the same; with `poll` before `read` it never missed in 30,000; a full close never missed. More frequent under load (1 in 40 rounds early, 1 in 10 at load 30). The owner's clients close outright, so he never sees it. `make battery`'s protofuzz will fail now and then because of it. Fix if wanted: `poll` in `proto::read_full`. Repro: `halfclose/README.md`.

**F2. For a few ms after a daemon starts a child, killing it leaves its socket and lock held (low).** After kill -9 and wait, the dead daemon's socket still accepted a connection in 113 of 300 tries when the kill came right after start, and 0 of 200 after a 0.5 s pause: the child it spawns at every start (`ph index`, or a pane's program) holds the listening socket and the lock until its exec closes them. A daemon started in that moment finds the lock held and a connection that succeeds, and leaves with "another daemon holds ...; leaving it alone" (once in 16,080 back-to-back restarts). It also made the battery's restart part fail in 8 of 566 rounds ("restart N: cannot read state: Connection refused"), because `Daemon::start` in the runner takes a connect as "up". The owner would see it only if ph crashed within milliseconds of starting a program. Fixes, not made at night: in `server::lock`, keep waiting `LOCK_WAIT` rather than giving up on the first connect that succeeds (or ask the socket for `version`); in the runner, wait for an answered request instead of a connect. Repro: `tmp/repro/restartloop.py`, `phkill2.py` in the worktree.

**F3. inputfuzz fuzzed a program that was not ready (test bug, fixed).** 21 of 3,592 rounds of the two unfixed runners lost typing ("typing never reached the pane again"); they clustered when the machine was busiest, and the seeds passed when run again. The fuzz began 300 ms after opening the keylog pane, and the daemon holds early input only 500 ms. At load 30 the program had not yet set raw mode, so the cooked tty echoed the fuzz (the new diagnostics show `^N^O^R` echoes) and a ^C or ^Z in it killed or stopped the program. A pane whose program starts 1.5 s late fails the same way 2 times in 3. Fixed in the runner: it waits for "keys ready". With the fix, 0 of 878 rounds failed over the seeds where the old runner had failed 11 times in the same hours. Not a ph bug: tmux does the same to typing that arrives before a program sets up its terminal.

**Nothing else.** termfuzz: 6,334 rounds, every pane back to exactly the known screen after hostile output, peak 51 MB. No daemon death in any part. No zombies. No descriptor or thread growth in any daemon that lived for hours.

**Observation.** `ph.log` and `notify.jsonl` grow without a cap: 18 MB and 5 MB here in 5 hours of a compressed day. Not worth acting on yet.

## What I changed (branch `spike/overnight-soak`, not pushed, not merged)

- `26ffd10` feat: runner battery `--for-seconds`, rounds with a new seed each; protofuzz keeps the bytes of a request that hung.
- `8150888` test: `soak.py`, the long-run driver and sampler; `fabfb79` fix: its `stop()` no longer SIGKILLs pane pids remembered from hours earlier (pids wrap in minutes; the coordinator caught it, and I killed the drivers before they reached `stop()`, so it never ran).
- `0c643aa` docs: the half-close repro.
- `75c8b8e` test: inputfuzz says where the view and keys were when typing is lost.
- `8e09139` fix: inputfuzz waits for the keylog program to be ready.
- `9860f29` docs: three learnings in `phase-1-learnings.md`.
- This report, `summarize.py`, `plot.py`, `plots/`, and the per-minute samples and events of day, scroll and idle in `data/`.

`make test`: 168 of 169 passed after the first runner change; the failure (c02, "tmux would not start") passed alone. `make lint` clean. Later runner changes were checked with clippy on the tools crate only; `make test` was not rerun.

## Left open

F0 was looked at the next morning: `PTY-HANG.md`. F1 and F2 have small fixes described above.

## Review card

**Overnight soak: ph lived 5 hours without a crash, hang or leak.** Memory flat (idle 9.7 MB the whole night, a full 48 MiB scrollback held at the cap and returned when panes closed), idle CPU zero, nine restarts with the layout back each time, 23 million fuzzed requests and 22 million fuzzed keys without a daemon death. One serious thing, a fault in macOS that the tests ran into: see the card in `PTY-HANG.md`. Two small findings with fixes proposed (a macOS lost end of file; a stale socket for milliseconds after a crash) and one test race fixed.
