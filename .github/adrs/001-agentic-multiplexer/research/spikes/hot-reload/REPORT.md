# Spike: hot reload

Branch `spike/hot-reload`, 2026-12-22. Raw numbers in `measurements.md` next to this file. Nothing here is meant for main as it is.

**Index:** [Verdict](#verdict) · [Level 1](#level-1-rebuild-and-restart) · [Level 2](#level-2-the-daemon-re-executes-itself) · [Failure cases](#failure-cases) · [Architecture cost](#architecture-cost-of-level-2) · [Level 3](#level-3-on-paper) · [Not tested](#what-we-did-not-test) · [Files](#files)

## Verdict

1. **Value.** Level 1 (rebuild and restart) gets us a new build in about 5 s with release builds and 2.5 s with debug builds, but it kills every program, history and the attached client. Level 2 (the daemon re-execs) takes about the same time end to end, because the build is 80 to 95% of it. The difference is what you lose: with level 2, nothing we measured was lost. Programs, screens, history, modes, typing and the client all came through.
2. **Cost of level 1.** A 30-line script and no daemon change. With about 25 more lines, the client could reconnect by itself, so the window would survive too.
3. **Cost of level 2.** About 300 lines in 4 files (`core.rs` takes most), and a permanent rule. Every piece of daemon state must be either saved, handed over or knowingly lost. Every handover field is a contract between two builds.
4. **Safety.** The new build is asked whether it can read the handover before anything stops. On any mismatch the old daemon keeps running, and nothing is lost. The one case this check does not catch is a new build that crashes after the check. Then every pane dies, and the next start falls back to level 1.
5. **Recommendation.** Ship level 1 now as `make dev` plus a reconnecting client. Build level 2 only if you want `make install` upgrades of the daemon your agents run in to keep them running. That is where it pays: under level 1 every agent is killed mid-turn and resumed. Keep the cheapest safe rule: one handover number, check before stopping, and on any mismatch refuse and offer a restart.

## Level 1: rebuild and restart

`dev-loop.sh restart` polls `src/` every 0.5 s. On a change it builds. If the build fails the old daemon stays. Otherwise it stops the daemon with SIGTERM and starts the new one with `restore`.

Measured, 10 runs each, one-line change, 3 panes (`measure_l1.py`):

| | Build | Swap (build end to all panes answering) | Save to usable (median, min to max) |
|---|---|---|---|
| Release | 4.2 s | 0.80 s (0.74 to 0.91) | 5.1 s (4.6 to 5.8) |
| Debug | 0.9 s | 1.6 s (1.3 to 2.0) | 2.5 s (2.2 to 2.8) |

Add the poll interval, 0.25 s on average. Most of the release swap is the old daemon's shutdown grace for its panes. The debug daemon is slow at restore.

| What | Survives level 1? |
|---|---|
| Layout, names, focus, zoom, window size, terminal facts | Yes (existing restore) |
| Agent sessions | Resumed by session id (existing restore, workflows r01 to r04), but the running agent process is killed mid-turn |
| Shells | Restarted fresh in the same folder |
| Programs running in shells (`cat`, vim, a build) | No |
| Screen contents and history | No |
| The attached client | No, it prints `[detached]` and exits |
| Keys typed during the gap | No, the client is gone |

## Level 2: the daemon re-executes itself

How it works (commits `de24ccc`, `c3ac64a`, and the CLOEXEC fix):

1. `{"op":"reload"}` (or `ph reload`) names the binary on disk. The daemon writes a handover without screens and runs `newbin handover-check FILE`. If that check fails, the reload stops here and nothing has changed.
2. The daemon sends each attached client a `{"reload":true}` frame. The client acks on the same connection and stops reading the terminal. Every key sent before the ack is handled, so the keys typed meanwhile wait in the client's own tty.
3. The pane readers stop before their next read. Each reader now polls a stop pipe together with its pty, so bytes still unread stay in the kernel for the new build. The daemon feeds whatever the readers had already read into the emulators, and lets the pending input reach the programs.
4. It writes the handover: the existing `Saved` layout, plus per pane the pty fd, pid, start time, status and the redraw bytes. It clears CLOEXEC on the pty masters and `exec`s the new binary with `PH_HANDOVER=FILE`.
5. The new daemon skips killing orphans, adopts each fd and pid instead of spawning, and feeds the bytes into a fresh emulator. The client waits for the old connection to close, then reconnects and gets a full frame.

The surprise that made this small: the libghostty-vt VT formatter with no selection, which `screen::redraw` already uses, writes **the whole scrollback** above the screen, not only the screen. So "dump the screen as escape sequences" also carries the history, with colours, and we did not need a byte log. The first attempt added the history separately and got every row twice.

Measured:

| What | Survives level 2? | Evidence |
|---|---|---|
| Pane programs (shell, `cat`, `sleep`, fake agent, vim, less) | Yes, same pids | survival, fullscreen, many |
| History | Identical as text: 1 pane with 2k rows, 9 and 22 panes with 5k rows each, 1 pane at the 48 MiB cap (49,121 rows) | many |
| Visible screen, styles, cursor | Identical cell for cell, also for vim and less on the alternate screen | fullscreen |
| Modes (alt screen, bracketed paste, focus events, kitty keyboard flags) | Identical | fullscreen |
| A program writing about 15,000 lines/s through 5 reloads | 35,356 lines, contiguous from 0, nothing lost or doubled | flood |
| The attached client | Stays attached; 10 of 10 reloads | client_gap |
| Keys typed during the reload | 10 of 10 arrived, in order | client_gap |
| Agent status, unseen, session | Carried | by construction, not measured separately |
| The primary screen under a full-screen program | **Lost**: after quitting vim or less the shell's earlier lines are gone | fullscreen |
| Copy mode, a scrolled-back view, the copy buffer, pending `ph wait`, `subscribe` streams, a held prefix key, a mouse drag | Lost: the connections close and the in-memory state is not handed over | reasoned from the code |
| Panes whose program already ended (`error` with last screen) | Restarted as a shell, as in level 1 | reasoned from the code; the spike skips them |

Time and gap:

| | Median | Range |
|---|---|---|
| Reload, same binary, 1 pane | 32 to 81 ms | 18 to 200 ms |
| 9 panes, 5k rows each | 41 ms | 34 to 56 ms |
| 22 panes, 5k rows each | 82 ms | 55 to 95 ms |
| 1 pane at the 48 MiB cap | 61 ms | 43 to 77 ms |
| Client shows nothing (request to first new byte) | 64 ms | 24 to 114 ms |
| Swap after a real rebuild, release | 0.18 s | 0.16 to 0.21 s |
| Swap after a real rebuild, debug | 0.97 s | 0.69 to 1.30 s |
| Save to usable, release / debug | 4.35 s / 1.8 s | |

A freshly built binary is slower to launch the first time, and the swap pays that twice: once for the check, once for the exec. That is why the swap after a rebuild is 0.18 s and not 0.03 s, and why the variant runs below show 240 to 890 ms. On the screen, all of this is one stalled frame, and nothing is lost.

## Failure cases

| Case | What happened | Good? |
|---|---|---|
| The new build does not compile | `dev-loop.sh` only reloads after a successful build. The old daemon keeps running. | Yes |
| The binary is missing | The check cannot run, an error goes to stderr, the daemon goes on. Panes work and pids are the same. | Yes |
| The binary is not ph (`/usr/bin/false`) | The check fails, the daemon goes on | Yes |
| New field with `#[serde(default)]` | Reloads fine, the new field takes its default | Yes |
| New field without a default | The check refuses it, and the old daemon keeps running | Safe, but the new code does not run |
| Field removed | Reloads fine, the old value is ignored | Yes |
| Handover number raised | The check refuses it, and the old daemon keeps running | Safe |
| Handover number raised, check bypassed | The new build sees "format 1 is not ours". It falls back to a restart: kills the adopted programs, restores the layout, starts shells. The client stays attached. | Yes, degrades to level 1 |
| Protocol number raised | Panes survive, but the client exits with the existing "daemon is from another build" message, because it reconnects and meets a newer daemon | Acceptable, you run `ph` again |
| **The new build crashes at start** (after the check passed) | The daemon is gone, and so is every pane's pty. The agent died. The `/bin/sh` shell survived as an orphan, and so did a `sleep` inside it. The client waited 10 s and gave up. The next start restored the layout as in level 1. | **The one bad case.** It is no worse than a crash, but it is a total loss |

One weakness of the spike: `reload` answers `ok` before the check runs, so a refused reload is visible only in the daemon's stderr. A real version would run the check first and answer with the reason. `dev-loop.sh` would then fall back to a restart.

A side finding, not caused by reload: a `sleep` started from `/bin/sh` in a pane outlived a plain SIGTERM stop of the daemon, in a control run without any reload. `kill_orphans` cannot catch it either, because it only kills the pane leader's process group. It is worth an item in TODO.md.

## Architecture cost of level 2

**Lines.** 308 added and 23 removed in `src/`, in 4 files: `core.rs` about 260, `client.rs` 34, `main.rs` 12 (the `handover-check` and `reload` commands), `server.rs` 13. No new dependency. These modules had to change:

- The pane reader in `Core::start_pane` now polls a stop pipe, and keeps a count of live readers.
- `start_pane` takes an `adopt` argument instead of always spawning, and the writer skips its ready wait for adopted panes.
- `Core::restore` takes the handover.
- `server::run` must not kill orphans when it takes over.
- The client reconnects. This part is also useful for level 1.

**The rule every future change must obey.**

1. Every new piece of state in `Core` or `Pane` is put in one of three bins. Either it is saved (`Saved`, as today), or it is handed over (`HPane`), or it is lost on reload on purpose. Today there are about 40 fields in `Core` and 25 in `Pane`. The spike hands over 8 per pane, and everything else is either derived or knowingly lost. A reviewer has to ask this question about every field in every PR that touches `core.rs`. That is the real cost, more than the 300 lines.
2. Handover fields follow serde's rules. A new field has a default, or it gets a number bump. Removing a field is free. Changing a field's meaning needs a bump of `HANDOVER`.
3. On any mismatch, refuse the reload and keep the old daemon (the check). If the handover still fails to read after the check passed, fall back to a restart. **This is the cheapest safe rule.** It costs one number and one subprocess, and the worst outcome is "the new code does not run yet".
4. The screen is handed over as VT bytes, not as a memory layout. So a change of the libghostty-vt release between two builds does not break the handover. Keep it that way: never hand over emulator memory.
5. Anything new that holds an fd or a thread must say what happens to it at exec. The CLOEXEC bug that the spike itself hit shows how easy this is to get wrong: adopted pty masters were left without CLOEXEC, so later children would have inherited them.

**Workflows to keep it honest.** x01 (in this branch): history, program and client survive two reloads, and typing works after. It takes 193 ms. A real version would add about 3 more: a full-screen program on the alternate screen, a refused reload that keeps the old daemon, and keys typed during a reload, which needs the runner to type in the gap. Together that is under 1 s added to `make test` (33 s today). The runner would also need a reload step that checks the layout is unchanged, like its `restart` step. Each variant test (field added, number raised) needs a second binary built, about 10 s each. That belongs in the battery, not in `make test`.

**Battery.** We ran `make battery-quick` three times with the level 2 code in. The first run, before the last two commits, passed 7 of 7. The second, on the final code, failed only the soak's memory-growth check: RSS mean went from 33 to 79 MB between the second and fourth quarters, with fds flat at 76. The third, on the same code, passed 7 of 7, with RSS 68 then 57 MB. The soak never reloads, so we read the failure as flakiness in that check, not as a reload effect. It is worth a look on main.

## Level 3 on paper

Level 3 is one small host process per pane that owns the pty and the program (like `dtach` or zellij's server per session). The daemon would talk to the hosts over a socket each, and could then die and restart freely.

- **What it adds.** A crash of the daemon no longer kills anything, and that includes the one bad case above. An upgrade becomes "start the new daemon, reconnect to the hosts", with no exec and no fd passing.
- **What it costs.** A new process kind with its own protocol, and that protocol needs versioning too, because hosts outlive daemons. It means 20 more processes at 20 panes, and every byte copied once more. It also changes ADR-002 "one daemon owns every pane". Flow control, resize, exit codes, reaping and `kill_orphans` all move into the host or across its protocol. The screen still lives in the daemon's emulator, so the host needs its own emulator or a byte log to give the screen back. Otherwise we are back to the same handover problem in another place. A rough estimate is 600 to 1,000 lines, and a redesign of the engine ADR.
- **Does it change the answer?** No. Level 2 already keeps everything on a planned reload, and its check makes a planned reload safe. Level 3 only buys crash survival. The daemon has not been crashing (the battery and the soak pass), so that is not worth an architecture change now.

## What we did not test

- Real Claude Code or Codex agents. The fake agent and the existing resume workflows stood in for them, and an agent is a pty program like any other.
- A real terminal window. The client ran on a pty of our own, so we checked bytes and cells, not what Ghostty paints.
- `ph attach <pane>` single-pane clients and `subscribe` streams across a reload. Reasoned: the first reconnects with the same code; streams are dropped.
- Reload while in copy mode, during a mouse drag, with an unsent paste, or with a pane at `error`.
- Reload while a pane is being closed. Its pid is in the old daemon's dying list and is never reaped: a zombie until the daemon exits. Reasoned from the code.
- Repeated reloads over hours, or fd leaks across many reloads. The battery does not reload.
- 22 panes at the full 48 MiB history each (only 5k rows each, and one pane at the cap).
- The debug build's swap breakdown: why the debug daemon takes about 0.7 s more.

## Files

- `dev-loop.sh`: the level 1 and level 2 dev loop.
- `phx.py`: helpers for the scripts (requests, daemons, the real client on a pty).
- `measure_l1.py`: save-to-usable timing and what survives, level 1 against level 2.
- `measure_l2.py`: reload time, client gap, typing, flood, full-screen, 1/9/22 panes, failure variants.
- `make_variants.sh`: builds the variant binaries for the failure cases into `tmp/variants`.
- `crash_aftermath.py`: what is left after the new build crashes, and the next start.
- `measurements.md`: the raw results.
- `src/` changes and `tests/workflows/x01-hot-reload.wf` are commits on this branch.
