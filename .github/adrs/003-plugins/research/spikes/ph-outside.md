# Spike 5: micro plugins on ph as it is

**The hypothesis holds, with one correction in ph's favour.** From outside, commands, views, drawing and reported state work with no change to ph. The sidebar's entries, the status line, keys and `ph NAME` are closed. A new agent is half open: any program that reports by OSC 7501 is treated as an agent everywhere, and one started with `--session-id X` even comes back with `--resume X` after a restart. **A single program can always be closed with `C-a x`.**

**A bug in ph, found on the way, also in `main`.** Every pane or popup whose program ends with 0 is, 11 s later, reported as stuck, and the status line stays red: `4 programs of closed panes do not end (pids ...): save your work and restart the Mac`. The programs were long gone. `Core::exited` (`src/core.rs:943`) calls `discard` while the pane still has its pid, so `close_pane` puts a pid that was already reaped on the list of dying ones, and after 1 s sends SIGKILL to that process group. Seen for all 14 such panes in the log of the run. Not fixed here. Views end this way all day, so this comes before any plugin.

Run on 2026-12-25 with `target/release/ph` of this branch, protocol 4, in a sandbox with a client in a headless tmux. "Read" marks what I only read. The plugins are in `ph-plugins/`, started by `ph-plugins/run`.

| Plugin (lines of script) | Works from outside today | Missing | Where in ph |
|---|---|---|---|
| `todo` (54) | Command, popup, pane, the file at its line in a tab, the editor in place | `ph todo`, a key. A popup cannot open `ph view` in its default place: `a popup is open (p135); one at a time` | `src/main.rs:124`, `src/core/popup.rs:99`, `src/core/keys.rs:376` |
| `autos` (60) | List, runs, log, run, pause, go to the pane | `C-a a`, the entry with `1 late`, going back to the sidebar, news without asking (it asks every 2 s). Not built, though the command line allows it: remove, the box to add and edit, resuming a session, the filter, the mouse, the details beside the list | `src/core/list.rs:36`, `src/core/views.rs` |
| `detached` (66) | Its own list, opening a row, one state for all rows | A row in ph per session, `unknown` as a reported state | `src/core/list.rs`, `status_names` in `src/core/pane.rs:646` |
| `parrot` (26) | States, message, `C-a N`, status line, sidebar, `ph wait`, the notification rule, resume by `--session-id` | Its name (`bash` is shown), logo, session id in `ph ls`, resume when typed in a shell | `src/agents.rs:79`, `src/core/saved.rs` (`resume_argv`) |
| `branch` (29) | A pane of its own, or the tab's name | A text in the status line or on a pane's border | no request for it |
| `diary` (63) | Blocked panes three ways, ends of runs from the ledger | One stream of events without the output | `src/core/requests.rs:358` |
| `swatch` (57) | Picture, neon, selection, state | Nothing | |
| `worktree-tool`, `disk-usage` (0) | Popup and pane, unchanged, a manifest only | Variables for the new pane | `Req` in `src/proto.rs:101` |

`detached` and `diary` are over the 60 lines asked for.

## The seven questions

**1. What does the author write?** A `plugin.conf` of 3 to 5 keys (`about`, `run`, `view`, `place`, `size`) and one script. `run` is 24 lines of shell and is all the host there is.

**2. Install, update, pin, turn off, remove?** ph has none of it. Left to spike 6. `branch --tabs` shows the cost: once stopped, its text stays in the tab's name.

**3. Drawing.** All a terminal can, in a popup or a pane. `swatch` sent a picture to a client that says it shows pictures (120 cells of it arrived, answer `OK`), and `rgb(184,44,255)` came out as the theme's colour. In tmux the answer is `EINVAL` or none, and a program must cope. Not outside its own box: no border, tab bar, status line or sidebar. A new pane has no size option, so the one line of `branch` takes half the tab.

**4. Talking to the host.** `PH_PANE`, `PH_SOCK`, `PH_DIR` and the whole command line. Three gaps:

- **Variables are lost.** `WTT_ROOT` exported in the shell did not reach `wtt` in the popup, which said "no worktrees" and no more.
- **Events.** For 5 minutes with 30 questions and a run every minute, each way heard every question after it had started. `subscribe`: 0.02 s of processor, but no runs, and 0.37 s more for 100 MB of output in some other pane, since it gets all output. `log.jsonl` with `tail`: about 0.2 s, but it is a debug log, and another plugin's `wait` for `blocked` looks like an event in it; my first version died of that. `ph wait`: 0.26 s without the `ph` processes it starts, knows only panes it names, so new ones are found up to 5 s late. A clean end of a run is in none of them, only in `auto/runs.jsonl`.
- **Asking has a cost on disk.** Each `ph` command writes to `log.jsonl`, which nothing shortens. One plugin that asks every 2 s writes about 8 MB a day.

**5. Another version.** A request with `v: 5` is refused, one without `v` is served. The error says `protocol 4, this ph speaks 4`: `mismatch` in `src/proto.rs:19` prints ph's own number twice.

**6. A bad plugin.** Idle: an echo in another pane 1.1 ms, `ph ls` 22 ms (medians; the machine was shared).

| What it does | What he sees | ph beside it |
|---|---|---|
| Exits with 1 | The pane or popup stays with the error text and `ended with status 1, C-a x closes` | fine |
| Hangs | The popup; Escape closes it | echo 0.7 ms, `ls` 7 ms |
| Floods, 200 MB | Text racing by; Escape closes the popup at once | echo 0.8 to 1.0 ms, `ls` 7 to 20 ms, one core busy for 6 to 9 s, 66 MB, then back to 17 MB |
| Leaves a child | Nothing. One in the job is ended | fine |
| Broken, 4 GB and half frames | A clear error each, or closed after 5 s | fine |
| 200 connections | Nothing | fine |

**7. What the author sees.** Errors on the socket and the command line are good enough for an agent. A lost variable and an empty view are silent.

## Can a plugin's program lock him in?

Seven kinds of popup: on the normal and the alternate screen, with kitty keys, ignoring the hangup, and mixes. All ignored ctrl+c, ctrl+z and ctrl+\.

- **Escape** closed the two on the normal screen without kitty keys, and none of the other five.
- **`C-a x` closed all seven**, and nothing was left after 1.5 s, also of those that ignore the hangup. It closed the same program in a pane.
- On the worst one (all three) `C-a` with `n 1 w f ? m a S p c s z N` closed it too, and so did a click outside. `C-a d` detaches and leaves it.

So no single program can.

## Floods and the one core thread

Neither a flood nor a hang delays the others. A pane's reader waits for credit from the core (`src/core/pane.rs`, read), so a flood is slowed, not the owner.

## `detached`, the five points

1. **Row by a key:** yes in its own list, by lines to the feeder. No in ph.
2. **Command that opens it:** yes, in a pane, not in a popup from a popup. In ph the open session is a second row beside the list.
3. **Counts as an agent:** only all rows as one. The list in a tab reported the most urgent row, and `C-a N`, the status line, `ph ls --json`, `ph wait` and the notification rule took it. Closed headings were not tried.
4. **One feeder:** yes. It holds a lock; after `kill -9` the rows said `unknown` within 2 s, and a second feeder is refused. To ph the list can only say `error`. After a restart of ph the list's pane is an empty shell.
5. **No answer from the row:** holds, there is no key for it.

**`CLAUDE_CONFIG_DIR`:** set in the shell that runs `ph new` or `ph popup`: lost, as expected. `/usr/bin/env CLAUDE_CONFIG_DIR=X` before the command: arrives. After a restart that pane is a plain shell, **unless the command has `--session-id`**: then it came back with the variable and `--resume`. A command given as `/bin/sh -c '...'` is run again as it was, variable included.

## What ph should take

- Commands by folder and a prefix key: the scripts need nothing else to feel built in.
- Variables in the requests that open a pane.
- One stream of events without output: state, pane opened and closed, focus, end of a run.
- Rows from a feeder over a connection that stays open: when it closes, they are `unknown`.
- `--session-id` to `--resume` as a promise, and a name that a program can report.

## What ph should avoid

- Popups from a program without a limit.
- A plugin without a mark. With one it takes no focus.
- A log that grows with each question a plugin asks.
- Running `sh -c` commands again after a restart without saying so. A plugin's one-time command would run twice.

## Not run

A real Ghostty, a real agent, notifications on the screen (only the log of decisions), two windows, and the `e` key of `todo`.
