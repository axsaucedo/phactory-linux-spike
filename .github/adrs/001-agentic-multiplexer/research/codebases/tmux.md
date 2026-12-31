# tmux, read as the reference we replace and test against

Written 2026-12-20 from a clone of github.com/tmux/tmux at `edb37cce` (master, 2026-12-19), the 3.4 tag, and a 3.8a build made in this worktree. Grades: **measured** means I ran it here (command given), **read** means I opened the source or issue (path or URL given), **reported** means second-hand.

## 1. Summary

- **tmux is a single-threaded C server that owns every pty and writes straight to each client's terminal.** The client hands its terminal file descriptors to the server over a Unix socket and then only relays signals and resizes. There is no rendered frame sent between processes. One bad pointer anywhere kills every pane, which is the bug class that keeps biting.
- **A crash seen in a spike is understood.** It hit the private servers of the round 1 emulators spike: `set -g window-size manual` plus a detached `new-session` dereferences a NULL window in `clients_calculate_size` on 3.4 and kills the whole server. I reproduced it on 3.4 and confirmed 3.8a does not crash. It was fixed in 3.7 (June 2026).
- **3.4 is from February 2024; current is 3.8a.** 3.7 fixed both the control mode NULL dereference that agent-deck warns about (issue 4980) and this crash. Whoever still runs 3.4 should upgrade.
- **OSC 7501 status is now in tmux master, unreleased.** The maintainer first declined it as premature and heavyweight (issue 5713), then accepted a narrow version: one root status record per pane, exposed as formats, and forwarded for the active pane only (PRs 5830 and 5907, merged November 2026, listed for 3.9). On 3.4 the probe goes unanswered, so Claude Code never reports inside tmux.
- **Control mode already carries raw pane bytes.** On 3.4 and 3.8a, `%output` passes OSC 7501 through untouched (measured). An oracle or observer on control mode sees what programs emit, even when tmux itself ignores it.
- **The surface is large and a multiplexer needs a sliver of it.** 92 commands, about 200 options, about 220 format variables and 27 hooks on master. About a dozen commands cover the multiplexer itself.
- **tmux's 409 regression scripts drive tmux only through its own command line.** About 35 input-emulation scripts need only six commands and two formats, so a small tmux-shaped shim on our core could run them unchanged. The fuzzers link tmux internals and cannot be pointed elsewhere, but their dictionaries can seed our own.
- **Memory is a real comparison point:** my 50,000-line test pane grew the tmux server's resident memory by about 300 MB, five times Ghostty's measured cost. macOS memory accounting is noisy, so treat this as a flag to re-measure, not a result.

## 2. Shape

- **Size** (measured, `cloc .` at `edb37cce`): 97,160 lines of C in 210 files plus 5,610 in headers; 42,719 lines of shell, nearly all in `regress/`. 157 top-level `.c` files, 63 of them `cmd-*.c`.
- **Dependencies:** libevent (event loop), ncurses or terminfo (outer terminal capabilities), optional utf8proc and jemalloc, an imsg copy in `compat/` (read: `configure.ac`, the build in `tmp/dl/configure.log`). The 3.8a configure now refuses to run without an explicit `--enable-jemalloc` or `--disable-jemalloc` (measured).
- **Licence:** ISC.
- **Activity** (measured, `git log --format=%ad --date=format:%Y | sort | uniq -c`): 279 commits in 2024, 346 in 2025, 2,364 in 2026. The 2026 jump includes many merge commits from the OpenBSD mirror and a burst of regress work. Releases: 3.4 2024-02-13, 3.5 2024-09-27, 3.6 2025-11-26, 3.7 2026-06-26, 3.8 2026-10-08, 3.8a 2026-12-09 (measured, `git log -1 --format=%ad <tag>`).
- **Who writes it:** one maintainer, Nicholas Marriott (1,707 of the last year's commits under two spellings), plus Thomas Adam's mirror merges and outside patches applied by hand (measured, `git log --since=2025-12-20 --format=%an | sort | uniq -c`). Only one commit in that year carries an AI co-author trailer (measured, grep of bodies). Development happens in OpenBSD CVS first and is mirrored to GitHub ("Applied to OpenBSD now, will be in GitHub later", read in several issues).

## 3. Architecture

One process, the server, owns every pty, every screen and every session. Clients are thin. Everything runs on one libevent loop (read: `server.c` `server_loop`, `proc.c` `proc_loop`).

```
 iTerm ── tty fd ──► tmux client ──(Unix socket, imsg; passes the tty fds)──► tmux server
                                                                                │ one thread, libevent
                     server
                      └─ session ($id, name, cwd, options, environment)
                           └─ winlink (index → window; a window can be linked into many sessions)
                                └─ window (@id, name, layout tree, options)
                                     └─ window_pane (%id, pty fd, child pid, screen = grid + history)
```

- **Ids** are global and never reused within a server: `$1` sessions, `@3` windows, `%7` panes (read: `tmux.h` structs at lines 1407, 1560, 1641, 1756). Indexes (`base-index`) are per user config and break scripts: tmuxwright had to switch to `%N` ids for this reason (read: its commit `5d397df`).
- **Window links.** A window belongs to no session; a `winlink` places it at an index in a session, and one window can sit in several sessions (read: `struct winlink`, `tmux.h:1641`). Session groups share a window list. Whoever works in one session never needs this.
- **Layouts** are a tree of `layout_cell`s, split left-right or top-bottom (read: `tmux.h:1717`, `layout.c`). The classic string is `checksum,WxH,X,Y{...}` with a 16-bit checksum (read: `layout-custom.c:260-287`). In 3.8 it became a JSON subset that includes floating panes, and control mode clients get the old format unless they set a `new-layouts` flag (read: `CHANGES` line 170).
- **Grid and history.** Each cell is a packed 5-byte entry (attribute, colours, one byte of character, flags); anything wider (RGB colour, multi-byte characters) goes to a per-line extended array (read: `struct grid_cell_entry` and `struct grid_line`, `tmux.h:978-1020`). History is lines scrolled off the top, capped by `history-limit`. Lines also carry OSC 133 prompt marks since 3.8.
- **Memory** (measured, `tmp/mem.sh`: private server, 200x50 panes, `history-limit 50000`, then 52,000 lines of 186 characters): server resident size went from 4 MB to 314 MB after a plain-text pane and 605 MB after a second pane with RGB colour on every line. macOS compresses memory, which makes resident size a poor measure. Compare properly with a footprint tool in the core spike before quoting either number.

## 4. Protocol

- **Transport:** a Unix socket per server (`/private/tmp/tmux-<uid>/<name>`, `-L name` picks it), carrying OpenBSD imsg messages: a fixed header with type, peer id and pid, an optional payload and optionally one passed file descriptor (read: `proc.c:88-148`, `compat/imsg.c`).
- **Messages:** 43 types (measured, `sed -n '/^enum msgtype/,/^};/p' tmux-protocol.h | grep -c MSG_`). The client identifies itself in pieces (`MSG_IDENTIFY_FLAGS`, `TERM`, `TTYNAME`, `CWD`, `ENVIRON`, `FEATURES`, `TERMINFO`, `STDIN`, `STDOUT`, `DONE`), then sends `MSG_COMMAND` with argv. `STDIN` and `STDOUT` carry the client's terminal descriptors (read: `client.c:477-480`, `server-client.c:3209`).
- **Versioning:** a single `PROTOCOL_VERSION` integer, now 8; a mismatched client is told to go away (read: `tmux-protocol.h:23,78`). Client and server must be the same build in practice.
- **Attach and redraw.** Because the server holds the client's terminal descriptor, it writes escape sequences directly. Pane output is parsed by `input.c` into `screen_write_*` calls (`screen-write.c`); each call updates the pane's grid and is fanned out by `tty_write` to every client currently showing that pane (read: `tty.c:1668`), which emits the minimal terminal sequence or falls back to redrawing lines (`tty-draw.c`). Borders, status line and full redraws on attach or resize come from `screen-redraw.c`. 3.9 adds skipping of unchanged cells (read: `CHANGES` 3.9). So tmux is an immediate-mode relay, not a compositor that diffs frames, and the outer terminal's capabilities (terminfo plus `terminal-features`) decide what it can pass on.
- **Lesson for us:** fd passing is elegant and fast, but it ties rendering to the server process and to one machine. A server that sends cells or frames to a client (as herdr and cmux do) costs more bytes and buys a native window, a web view and remote clients.

## 5. Emulator

tmux is its own emulator: `input.c` (4,237 lines) is a state machine after Paul Williams' VT parser, writing into the grid. Agent-relevant sequences, at master unless noted (read: `input.c` `input_exit_osc` from line 2905, CSI dispatch around 1995-2040, mode reports around 1790):

| Sequence | What tmux does | Since |
|---|---|---|
| OSC 0/2 title | sets `pane_title` if `allow-set-title` | old |
| OSC 7 cwd | stored as `pane_path` | old |
| OSC 8 hyperlinks | stored per cell and re-emitted | 3.4 |
| OSC 9;4 progress | stored as a pane progress bar; plain OSC 9 notifications are **dropped** (only `9;4` and `9;9` parsed, `input_osc_9`) | 3.6+ |
| OSC 777 notify | **dropped** as unknown (`default:` case) | - |
| OSC 52 clipboard | forwarded to the outer terminal when `set-clipboard` allows | old |
| OSC 133 prompt marks | stored per line, used by copy mode since 3.9 | 3.8 |
| OSC 7501 status | master only: probe answered, root record kept per pane, exposed as `pane_program_state`, `pane_program_name`, `pane_program_message`, active pane forwarded to the outer terminal if it supports it. **3.4 answers only the DA1 query, so Claude never reports.** | 3.9 (unreleased) |
| kitty keyboard (`CSI > flags u`, `CSI ? u`) | **not handled**; `CSI u` with an intermediate is ignored. tmux offers xterm modifyOtherKeys instead (`CSI > 4 ; m m`) via `extended-keys` and `extended-keys-format` | - |
| synchronised output (`?2026`) | honoured: drawing is held while set (`screen-write.c:262,1202`) | 3.4 |
| kitty graphics, sixel | stored and redrawn (`--enable-images`) | 3.9 / older |
| DCS `tmux;` passthrough | wraps raw bytes for the outer terminal when `allow-passthrough` is on | old |

Measured (`tmp/cc/cc2.py` against private 3.4 and 3.8a servers): a program printing `ESC ] 7501 ; state=working:app=demo ESC \` shows up verbatim in control mode `%output`, while tmux itself does nothing with it on those versions.

The 7501 story in the issues is worth knowing because it shows how the maintainer thinks (read: https://github.com/tmux/tmux/issues/5713, 5830, 5889, 5907). He called the request premature, then said the spec is "far too complicated and heavyweight" (64 records per pane), then accepted a contributor's root-record-only version after asking for simpler code, then asked that forwarding have no option at all ("if the terminal supports this we can just do it"). The direction for us is the same: one status per pane, no record tables.

## 6. Persistence

Nothing survives a server exit: no state file, no session save (read: no serialisation code outside buffers). Plugins such as tmux-resurrect and continuum rebuild layouts and pane commands from snapshots taken at an interval. A detached client loses nothing, because the server keeps every screen. A server crash loses everything, which is why crash bugs matter more in a multiplexer than in a terminal.

## 7. Agent awareness

Before 3.9 tmux knows only the pane's foreground command (`pane_current_command`), title, path, activity, bell and silence. Anything agent-shaped has to be built from user options (such as `@agent_status`) that hooks set. 3.9 adds `pane_program_*` formats and shows program name and status in tree and switch mode by default (read: issue 5830 closing comment, `CHANGES` 3.9).

## 8. Attention

Alerts are bell, activity and silence per window, with `monitor-*` options, `visual-*` options and `alert-*` hooks (read: `alerts.c`, `options-table.c`). `monitor-activity` flags windows where agents print constantly, which is noise. There is no queue, no unread state beyond window flags, and no OS notification of its own.

## 9. Control surface

### The command language

Commands are typed at the prompt, in config files or as `tmux <cmd>` from a shell. Each has flags and an optional `-t` target. Targets are `session:window.pane`, where each part can be an id (`$1`, `@2`, `%3`), an index, a name, a name prefix, an `fnmatch` pattern or a token such as `{last}`, `{next}`, `{marked}`, `{top-left}`; an empty target means "the current one" resolved from the calling client, `$TMUX_PANE`, or the most recently used session (read: `cmd-find.c`, 1,363 lines). Formats are `#{...}` expressions with conditionals, comparisons, loops over sessions, windows and panes, and modifiers (read: `format.c`, 7,376 lines).

| Surface | 3.4 (measured on a private server) | master / 3.8a |
|---|---|---|
| Commands | 90 (`list-commands \| wc -l`) | 92 |
| Options (server + session + window lines from `show -s`, `show -g`, `show -gw`) | 136 | 204 |
| Hooks (`show-hooks -g` lines) | 54 | 62 (27 event hooks in `options-table.c`, plus `after-<command>` hooks) |
| Format table entries | 168 | 223 (`FORMAT_TABLE_` rows in `format.c`) |

### What a replacement needs

The commands that an ordinary configuration with scripts for agents calls: `bind`, `set` / `set-option` / `setw`, `unbind`, `source-file`, `run`, `new-window`, `split-window`, `select-window`, `select-pane`, `swap-window`, `resize-pane`, `kill-pane` (bound), `copy-mode`, `send-keys` (copy-mode bindings), `display-message -p`, `display-popup`, `list-panes -F`, `capture-pane`, `switch-client`, `rename-window`. tmux-resurrect adds `list-sessions`, `list-windows`, `list-panes -a -F`, `capture-pane -e -S`, `new-session`, `select-layout`, `respawn-pane` (reported from the plugin's purpose; not read this session).

The smallest command set that covers this: **new (session, tab, pane, with cwd, env and command), close, focus (tab or pane, by id or direction or number), move tab, resize pane, rename, list (as JSON), read screen, send (text, keys), set status, popup, copy mode, reload config.** Thirteen verbs. Everything else in tmux (window linking, session groups, choose-tree templates, the format language as a programming language, 130 options) is surface that this use never touches.

### Control mode, our oracle interface

`tmux -C` turns a client into a line protocol on stdin and stdout; `-CC` additionally wraps it in `DCS 1000p ... ST` and disables echo, for terminals such as iTerm2 that want to own the drawing (read: `tmux.c:485`, `client.c:347-430`, man page section CONTROL MODE).

- **Commands in:** any tmux command, one per line. **Replies out:** `%begin <time> <number> <flags>`, the output, then `%end` or `%error` with the same numbers. Notifications never appear inside a reply block (read: man page; `control.c` keeps a "deferred" queue to guarantee it).
- **Notifications** (read: man page, and the same 21 `%`-names in `control.c` and `control-notify.c` at 3.4 and master): `%output %extended-output %pause %continue %layout-change %window-add %window-close %window-renamed %window-pane-changed %unlinked-window-add %unlinked-window-close %unlinked-window-renamed %session-changed %session-renamed %session-window-changed %sessions-changed %client-session-changed %client-detached %pane-mode-changed %paste-buffer-changed %paste-buffer-deleted %subscription-changed %message %config-error %exit`.
- **Output** is the pane's raw byte stream, octal-escaped, one notification per read from the pty (measured: echoed typing arrives as `%output %0 pr`, `%output %0 in`, ...). A control client must run its own emulator to know what the screen looks like, or ask with `capture-pane`.
- **Flow control:** `refresh-client -f pause-after=N` makes tmux pause a pane that is more than N seconds behind and send `%pause`; without it, a client whose output is more than 300 seconds old, or whose unread command replies exceed 64 MB, is disconnected with "too far behind" (read: `control.c:127-137`, 439-445, 608-610). Other flags: `no-output`, `wait-exit`, `read-only`, `ignore-size`, `active-pane`, `new-layouts` (read: `server-client.c:3603-3693`).
- **Subscriptions:** `refresh-client -B name:target:format` sends `%subscription-changed` when a format's value changes, checked about once a second (measured: subscribing to `#{pane_title}` produced `%subscription-changed st $0 @0 0 %0 : mytitle`). This is the nearest tmux has to "tell me when status changes".
- **How iTerm2 uses it:** `tmux -CC` maps tmux windows to native tabs and panes to native splits, with iTerm drawing everything from `%output` and `%layout-change` (reported; iTerm2 source not read this session).
- **Limits:** no screen state in the protocol, so every client re-implements an emulator; no push of the rendered screen after attach (the client asks `capture-pane` per pane); sizes are per client and interact with `window-size` (the crash below lives exactly there); and the protocol is only as stable as the commands it wraps.
- **The 3.4 crash agent-deck warns about** (read: https://github.com/tmux/tmux/issues/4980): a client that has set the control flag but not finished identifying is visible to notification loops, and `control_write` dereferences its NULL `control_state`. It needs a control client connecting while notifications fire, as when a tool reconnects `tmux -CC` under load. Fixed as `e5a2a25f` (2026-04-13), first released in 3.7 (measured, `git tag --contains`). A related fix for clients that have not identified yet, issue 5663, also landed. Control mode has its own crash history: issues 5551 (display-popup on a control client), 5243 (session-window-changed NULL dereference), 5024 (livelock under control-mode load), 5553 (unbounded reply buffering), 4916 (destroyed session) (read: issue titles via `gh issue list --search 'control mode in:title'`).

## 10. Projects and sessions

Sessions are named and nothing more: no project, no history of closed sessions, no search. `choose-tree` and the 3.9 `switch-mode` are the pickers. A project picker, a list of agents and hooks for restoring have to be built on top.

## 11. Looks

Status line and borders are drawn from format strings with `#[style]` blocks (read: `format-draw.c`, `style.c`). A face in the divider between panes is a pane-border format. 3.9 adds a vertical side status line, which is the first sidebar tmux has had (read: `CHANGES` 3.9, issue 5468). No animation; redraws happen on events and once a second for the status line.

## 12. Testing and tooling

- **regress/** (measured, `ls regress/*.sh | wc -l`): 409 shell scripts, run by `regress/Makefile` with logs per failure, and in GitHub Actions on Linux and macOS (read: `.github/workflows/regress.yml`). 432 commits touched `regress/` in 2026 against 11 in 2025, nearly all by the maintainer (measured, `git log -- regress`).
- **How they are written** (read: `regress/input-common.inc`, `input-cursor.sh`): each starts a private server (`-Ltest$$ -f/dev/null`), creates a detached session of a fixed size running `printf '<escape sequences>'`, sets the pane title as a ready marker, polls `display-message -p '#{pane_title}'` until it appears, then compares `capture-pane -p` output and `#{cursor_x},#{cursor_y}` with expected text. Control mode scripts feed a fifo to `tmux -C` and grep the notifications (read: the control-client test quoted in its header comment).
- **Which could be pointed at another implementation:** 373 of 409 scripts honour `TEST_TMUX` (measured, `grep -l TEST_TMUX`). The 35 `input-*.sh` emulation scripts use only `new-session -d -x -y`, `set-option -g history-limit`, `display-message -p` with `#{pane_title}` and cursor formats, `capture-pane -p`, `send-keys`, `kill-session`, `has-session` and `kill-server` (measured, grep of `$TMUX <word>` in those files). A tmux-shaped shim over our core that answers those commands would run tmux's own emulation tests unchanged. Most of the other scripts test tmux features we will not have (copy mode, hooks, key tables, layouts).
- **Fuzzers** (read: `fuzz/*.c`, 1,605 lines): 12 libFuzzer harnesses (`input`, `cmd-parse`, `format`, `layout`, `json`, `imsg-frame`, `sixel`, `style`, `copy-mode`, `modes-tree`, `session-cmds`), each linking tmux internals and calling e.g. `input_parse_buffer` on a fake pane; run by OSS-Fuzz in CI for 300 seconds per change (read: `.github/workflows/cifuzz.yml`). They cannot drive another program, but `input-fuzzer.dict` is a ready list of interesting escape sequences to seed a differential fuzzer of our own.
- **Agents in development:** none visible (no AGENTS.md or skills; one AI trailer in a year).

## 13. Lessons from its history

- **Crashes cluster where clients and sizes meet.** The NULL window in manual sizing (issue 4849, fixed 3.7), control clients before identification (4980, 5663), popups on control clients (5551), and a server stuck forever after `kill-server` when a control client stops reading (the 2026 `regress` control-client test describes "server exited unexpectedly" for every new client). 43 commits since 3.4 mention a crash, use-after-free or NULL dereference (measured, `git log --oneline -i --grep='crash\|use.after.free\|NULL deref' 3.4..master | wc -l`), 30 of them before 3.8a.
- **Popups became floating panes** (3.8 and 3.9): a second, special kind of overlay was replaced by making it an ordinary pane. A good sign that one primitive beats two.
- **Layout strings moved to JSON** in 3.8, keeping the old format for old control clients: a versioned flag rather than a break.
- **The maintainer prefers the smallest version of every protocol.** OSC 7501 went from rejected to accepted once it was cut to one record per pane and no option.

### Why tmux 3.4 crashed in the spike

The crash report (read, parsed with Python): tmux 3.4, `EXC_BAD_ACCESS` at address `0x208`, stack `clients_calculate_size + 100 ← default_window_size ← spawn_window ← cmd_new_session_exec ← cmdq_next ← server_loop ← server_start ← client_main`, parent launchd. The server had just been started by that very command.

At 3.4, `clients_calculate_size` begins with `if (type == WINDOW_SIZE_MANUAL) { *sx = w->manual_sx; ...}`, and `spawn_window` calls `default_window_size(..., NULL, ...)` for a new session, so `w` is NULL and `w->manual_sx` reads a small offset from zero (read: `git show 3.4:resize.c` lines 127-133, 319; `git show 3.4:spawn.c` line 155). The trigger is `window-size manual`, which the round 1 emulators spike set in `spikes/emulators/record/tmux.conf` and `replay/tmux_replay.py` (read). Upstream fixed it in two steps: `6234d798` (2026-01-08, guard the NULL) and `7d41761e` (2026-02-10, fall back to `default-size`, issue 4849), both first released in 3.7 (measured, `git tag --contains`).

Reproduced (measured, `tmp/crash/manual.conf` is one line, `set -g window-size manual`):

```
$ tmux -L r2ctlA -f tmp/crash/manual.conf new-session -d -x 80 -y 24 'sleep 30'
server exited unexpectedly
$ tmux -L r2ctlB -f /dev/null new-session -d ...; tmux -L r2ctlB set -g window-size manual; tmux -L r2ctlB new-session -d 'sleep 30'
server exited unexpectedly          # the running server and its first session die too
$ tmp/dl/tmux-3.8a/tmux -L r2ctlC -f tmp/crash/manual.conf new-session -d -x 80 -y 24 'sleep 30'
exit=0                              # 3.8a: no crash
```

The reproduction wrote a third crash report at 15:19 with an identical stack (measured). A configuration that does not set `window-size` is not affected.

## 14. What to borrow, what to avoid, open questions

Borrow, ranked:

1. **Global, never-reused ids for every object** (`%7`, `@3`), printed on creation (`new-session -P -F '#{pane_id}'`). Study `tmux.h` and `cmd-find.c`. Scripts that use them never break on user indexing.
2. **Control mode's shape as our event stream:** replies bracketed and numbered, notifications never inside a reply, explicit pause and continue for slow consumers, "too far behind" as a defined failure. Study `control.c` comments at the top and lines 120-140. Add JSON and screen state, which tmux lacks.
3. **Subscriptions to a value** (`refresh-client -B`): "tell me when this pane's status changes" is exactly what agents want. Ours should push on change, not poll once a second.
4. **The regress style as our oracle style:** private server, fixed size, ready marker in the title, compare `capture` text and cursor. And a tmux-compatible shim of about eight commands so the 35 input scripts run against our core.
5. **The 7501 minimalism:** one status record per pane, forward the active one, no options.

Avoid:

- **Writing to the client's terminal from the server.** It forbids a native or remote client.
- **One process, one thread, no isolation.** A NULL dereference in a sizing helper killed every session. Keep the pty-owning core small, and keep pickers, indexes and agent logic in other processes that can crash alone.
- **The sizing model** (largest, smallest, latest, manual, per-client window sizes). It is the source of the crash above and of many issues. One size per tab, set by the one attached client, is enough for one person.
- **The format language as an API.** Agents should get JSON, not `#{?pane_active,...}` templates.

Open questions for the ADRs:

- Ship a tmux shim for Claude Code agent teams and for running tmux's regress scripts? (See control-surface.md; tuios and cmux both did.)
- Move to 3.8a now (fixes 4980 and the sizing crash), or wait for 3.9 to get OSC 7501 while ours is built?

## 15. Not done / could not read

- iTerm2's tmux integration source was not read; its use of `-CC` is from memory and docs, graded reported.
- tmux-resurrect's command list was not re-read this session.
- Memory was measured as resident size only; no footprint or `vmmap` comparison with Ghostty under identical input.
- I did not build master to run the OSC 7501 path; that behaviour is read from source and issues.