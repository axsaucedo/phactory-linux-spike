# Spike: the oracle (same keys to tmux and another multiplexer, screens compared)

**Hypothesis:** the same scripted keystrokes sent to tmux and to another multiplexer give comparable screens, the comparison runs in seconds, and it catches real bugs.

**Verdict: held.** A small Python harness drives any multiplexer as a client in a pty we own, with libghostty-vt as the outer terminal. It encodes every key, click, focus change and paste exactly as Ghostty would for the modes the multiplexer has set, and a probe in the pane records the bytes that arrive. It ran against tmux 3.4, Zellij 0.46.1, herdr 0.9.5 and tuios 0.13.3 with no change to the harness core.

What matters for the design:

- **tmux 3.4 loses shift-enter and ctrl-enter completely** when the program in the pane asks for the kitty keyboard protocol (as Claude Code does), and also in plain mode. Nothing at all reaches the program. Zellij, herdr and tuios pass both through when the program asks for kitty keys, and turn them into a plain Enter otherwise. This is the landscape's top bug class, now measured. **measured** (`keys.py`)
- **The key check is fast and stable.** 70 rows per target, 11 to 18 seconds per target, about 80 seconds for five targets. Three clean repeats gave identical tables except one tuios row (a focus event once arrived half). **measured**
- **Seeded bugs were all caught:** 10 of 10 (six input faults, four tmux config faults). One scenario (`scrollback`) also flagged under every config fault, so it is a false alarm at exact tolerance and needs a looser check. **measured** (`seeded.py`)
- **Restore from snapshots of tmux-resurrect works and round-trips:** every layout and folder kept, and save-restore-save identical every time, about 2 seconds each. Building it found a tmux 3.4 crash: with `window-size manual` and no client attached, `new-window` segfaults the server. **measured** (`resurrect.py`, crash report read)
- **Our daemon needs one thing above all to be testable:** a way to ask for layout and pane state as data (geometry, folder, active tab, zoom). Keys and screens can go through the pty like any other target; the structural truth cannot be scraped reliably.

## What was built

All in `research/spikes/oracle/`, run on 2026-12-20 on a Mac (macOS 27.2, Apple silicon). Scratch state lives under `./tmp/oracle` (or `$ORACLE_TMP`), sockets under short `~/.r2o-*` paths that are removed on stop.

| File | What it does | Lines |
|---|---|---|
| `vtterm.c` | The outer terminal. libghostty-vt in a helper process with a line protocol: feed bytes (returns the terminal's replies to queries), resize, dump screen text and cursor, report modes, and encode key, mouse, focus and paste events with libghostty's own encoders, set from the terminal's current modes. | 146 C |
| `harness.py` | Runs a target in a pty, pumps its output into `vtterm`, writes query replies back. Wait conditions (`wait_text`, `wait_stable`, `ready`) instead of sleeps. One adapter class per target. | 274 Python |
| `probe.py` | The program in the pane: raw mode, optionally enables kitty keys, bracketed paste, SGR mouse and focus events, then logs every chunk it reads as hex. | 32 |
| `keys.py` | Key-delivery table: 32 keys in legacy and kitty modes, plus paste, click, wheel and focus. `direct` (no multiplexer) is the reference. | 115 |
| `scenarios.json`, `screens.py` | 12 scenarios from the parity list, run on tmux with its keys and on Zellij with its CLI; compares pane geometry as fractions of the tab area, tab count, active tab, zoom, expected text and the copied text. | 14 + 135 |
| `seeded.py` | Known bugs injected as input filters (between outer terminal and target) or as one broken line in the tmux config. | 51 |
| `resurrect.py` | Restore tmux-resurrect snapshots into a private server, save, kill, restore, save again. | 108 |
| `tmux.conf` | A small tmux config without plugins and popups; copy goes to a scratch file instead of `pbcopy`. | 62 |

Build: `clang -O2 -I<xcframework>/Headers -o tmp/bin/vtterm vtterm.c <xcframework>/libghostty-vt.a -lc++` (0.2 s). The download URL in the emulators page is wrong: the prebuilt is at `https://release.files.ghostty.org/libghostty-vt/1.1.0/ghostty-vt-1.1.0.xcframework.zip` (checksum matched `SHA256SUMS` from the same folder). **measured**

### The adapter

Every target is the same shape, so our daemon plugs in as one more class:

```
start(cols, rows)        run the client in our pty; wait until typed input echoes (ready)
send(bytes)              raw bytes, as the outer terminal writes them
key/mouse/focus/paste    encoded by libghostty for the outer terminal's current modes
resize(cols, rows)       outer resize plus SIGWINCH
screen()                 outer screen text and cursor (what the user sees)
layout()                 panes with geometry, folder, active flag (target's own API)
pane_text(pane)          one pane's text, if the target can say
action(name, arg)        split, new tab, select tab, resize, zoom, close, copy, scroll
stop()                   kill only what we started
```

Two design choices made this work with little code. First, going through a real pty with a real outer terminal tests what the user gets, including what the multiplexer asks of the outer terminal (tmux and Zellij turn on modifyOtherKeys and focus reporting there, which changes what Ghostty sends). Second, libghostty already contains Ghostty's key encoder, so "press shift-enter" means exactly what Ghostty would send in that state; no hand-written key tables.

Pane screens are read from the outer screen; geometry comes from each target's own API (`tmux list-panes`, `zellij action list-panes --json --all`, which reports content rectangles). herdr and tuios have APIs for this too (`herdr pane ...`, `tuios capture-pane`, `tuios call`) but I did not wire them up.

Traps hit and fixed: Zellij and tuios drop keys typed in the first moments after start, so `ready()` retries a harmless `echo` until it shows; tuios restores old sessions from disk, so each start wipes the scratch HOME; herdr opens a settings dialog on first run; tuios starts with no window.

## (a) Key delivery by target

Read it as: the `direct` column is what the program gets with no multiplexer (Ghostty straight into the program). `same` means the target delivered identical bytes. `^[` is Escape. Legacy mode means the program asked for nothing; kitty mode means it pushed kitty keyboard flag 1 (disambiguate), as Claude Code and Neovim do. Run 3 of 5 shown (`tmp/flake/3/table.md`); all **measured**.

| mode | key | direct | tmux 3.4 (this config) | Zellij 0.46.1 | herdr 0.9.5 | tuios 0.13.3 |
|---|---|---|---|---|---|---|
| legacy | shift-enter | `^[[27;2;13~` | **nothing** | `^M` | `^M` | `^M` |
| legacy | ctrl-enter | `^[[27;5;13~` | **nothing** | `^M` | `^M` | `^J` |
| legacy | alt-enter | `^[^M` | same | same | same | `^M` |
| legacy | ctrl-l | `^L` | nothing (`C-l` is a pane binding) | same | same | same |
| legacy | ctrl-a | `^A` | nothing (the prefix) | same | same | same |
| legacy | alt-1 | `^[1` | nothing (a tab key) | same | same | nothing |
| legacy | shift-up | `^[[1;2A` | same | same | same | nothing |
| legacy | alt-left | `^[[1;3D` | same | nothing | same | nothing |
| legacy | home / end | `^[[H` / `^[[F` | `^[[1~` / `^[[4~` | same | same | same |
| legacy | pgup | `^[[5~` | same | same | nothing | same |
| kitty | shift-enter | `^[[13;2u` | **nothing** | same | same | same |
| kitty | ctrl-enter | `^[[13;5u` | **nothing** | same | same | same |
| kitty | alt-enter, shift-tab, alt-backspace, esc, ctrl-c, ctrl-r, ctrl-/, alt-b, alt-. | CSI u forms | legacy forms (`^[^M`, `^[[Z`, `^[^?`, `^[`, `^C` ...) | same | same | same |
| kitty | f1 | `^[[P` | `^[OP` | same | same | same |
| kitty | alt-1 / shift-up / alt-left / pgup / home | | as in legacy | as in legacy | as in legacy | as in legacy |
| events | paste of two lines | `^[[200~line1^Jline2^[[201~` | same | same | same | same |
| events | click | `^[[<0;6;7M^[[<0;6;7m` | same | same | row 9 (correct for its pane) | row 8 (correct for its pane) |
| events | wheel up, one notch | `^[[<64;6;7M` | same | same | same, pane-relative | **three** wheel events |
| events | focus out then in | `^[[O^[[I` | same | same | same | same (once only `^[[O`) |

Rows not shown (letters, é, enter, tab, backspace, ctrl-c, ctrl-r, arrows, ctrl-left, delete, f5, shift-f5, f12) were identical everywhere. Mouse rows: the probe asks for its cursor position, so the harness knows the pane-relative row a click should arrive at; all four targets delivered the click at the right cell of their own pane.

Which are bugs and which are legitimate:

- **tmux 3.4 dropping shift-enter and ctrl-enter: a bug** (or at least a hostile default). tmux turns on modifyOtherKeys on the outer terminal, so Ghostty sends `CSI 27;2;13~`; tmux 3.4 then has nothing it is willing to forward to a program that did not ask for modifyOtherKeys, and kitty mode is something 3.4 does not know. The key simply vanishes. Newer tmux has `extended-keys-format csi-u`; I did not test 3.8.
- **tmux translating kitty keys back to legacy: expected for 3.4**, which has no kitty protocol. Programs that rely on it (telling esc from alt, ctrl-i from tab) lose that under tmux.
- **Zellij, herdr, tuios turning shift-enter into Enter in legacy mode: a reasonable choice**, better than dropping it, but a TUI that wants shift-enter must ask for kitty keys.
- **Keys taken by the multiplexer** (tmux: ctrl-a, ctrl-l, alt-1 from this config; tuios: alt-1, shift-up, alt-left; Zellij: alt-left; herdr: pgup) are bindings, not bugs. They are still a finding: each tool has a few keys a program in the pane can never get, and a `C-l` binding means clear-screen never reaches the shells.
- **tmux's home/end as `^[[1~`/`^[[4~`: legitimate**, from `tmux-256color` terminfo.
- **tuios sending three wheel events per notch and alt-enter as plain Enter: tuios quirks** worth reporting upstream; alt-enter is a real loss.

## (b) Screen parity: tmux against Zellij

12 scenarios from the parity list. tmux is driven with keys through the outer terminal (`C-a s`, `C-a i`, `C-a c`, `M-1`, `C-S-Left`, `Cmd-Right` as iTerm's `ESC[9001~`, `C-a z`, `C-h`, vi copy mode). Zellij is driven through `zellij action`, the way an agent would. **measured** (`screens.py zellij`, one run, 52 s for both targets)

| Scenario | tmux s | Zellij s | Result | Bug or legitimate |
|---|---|---|---|---|
| split right, new pane in same folder | 0.8 | 0.8 | same (50/50) | |
| split down, same folder | 0.8 | 0.8 | same | |
| new tab in the pane's folder | 0.8 | 4.8 | **diff**: Zellij's new tab opens in the session folder | legitimate default, but it breaks the tmux habit; `new-tab --cwd` would fix it |
| switch tab by number | 1.6 | 1.7 | same | |
| resize pane by two steps | 1.2 | 1.4 | **diff**: tmux 42/58, Zellij 30/70 | legitimate: Zellij resizes by percent, tmux by cells |
| move tab right | 1.6 | 1.7 | same | |
| close pane | 0.7 | 0.8 | same | |
| zoom | 1.1 | 1.3 | same | |
| move focus left | 1.2 | 1.3 | same | |
| scrollback, three pages up | 1.0 | 1.1 | same | |
| copy a line in copy mode | 1.7 | - | tmux copied the right text; Zellij not automated (copy needs a mouse drag or its config) | |
| outer terminal resized 120x40 to 100x30 | 1.8 | 1.9 | same | |

Normalisation: geometry is divided by the tab area (tmux loses one row to the status line; Zellij two, for the tab and status bars) and compared with a 0.05 tolerance, which absorbs borders (tmux draws a one-cell divider and a bottom border line; Zellij frames every pane). Text checks look for content, never at borders or status lines.

The first runs showed three more differences that were mine, not Zellij's: wrong resize direction in my adapter, reading the active tab from "focused pane" (every tab has one), and a scrollback expectation that matched neither tool. **The adapter mapping is where errors hide**; a structural action needs a check that it did what was meant, not only that the end state matches.

## Seeded bugs

**measured** (`seeded.py`, about 7 minutes; clean `direct` and clean tmux as the reference)

| Seeded bug | Check | Rows or scenarios that flagged |
|---|---|---|
| drops shift-enter | keys | 2 (legacy and kitty shift-enter) |
| strips paste brackets | keys | 1 (paste) |
| swallows focus events | keys | 1 (focus) |
| mouse row off by one | keys | 2 (click, wheel) |
| drops alt on arrows | keys | 2 (alt-left, both modes) |
| sends kitty esc as plain esc | keys | 1 |
| split at 40% instead of 50% | screens | 6, every scenario with a split |
| split loses the folder | screens | split_right_cwd (+ scrollback) |
| new tab loses the folder | screens | new_tab_cwd (+ scrollback) |
| resize step 1 instead of 5 | screens | resize_pane (+ scrollback) |

Caught 10 of 10, each by the row you would expect. The false-pass rate on this set is 0. The false-alarm rate is not: `scrollback` flagged under every config fault, at exact tolerance, so it is flaky as an exact check (what is on screen after three page-ups depends on timing). A clean-against-clean run is the way to measure false alarms; I ran it for keys (the repeats) but not for screens.

## Runtime and flakiness

- Keys: direct 11.4 s, tmux 17.3 s, Zellij 14.5 s, herdr 18.3 s, tuios 17.2 s per run of 70 rows (a fresh target per mode). A key that is swallowed costs its full 0.6 s timeout, which is most of the time; a shorter timeout or a sentinel key after each key would halve it.
- Five repeated runs of all five targets: runs 3, 4 and 5 took 79 to 80 s and gave identical tables except one tuios focus row in run 4 (one `^[[O` instead of `^[[O^[[I`). Runs 1 and 2 failed at tuios because my cleanup missed the tuios daemon (its process name is the full path); fixed, and a rerun left nothing behind. So: target flakiness 1 row in 210 tuios rows; harness flakiness 2 of 5 runs before the fix.
- Screens: 0.7 to 1.8 s per scenario per target, 52 s for 12 scenarios on two targets.
- Resurrect: about 1.8 s per snapshot.
- A whole suite (keys on five targets, screens on two, resurrect on the snapshots) is about 2.5 minutes serial. Targets are independent, so in parallel it is the slowest target, about 20 s for keys.

## Save, kill, restore (tmux, resurrect format)

A set of saved snapshots, read-only. Folders were mapped to scratch folders (a hash of the real path), every command replaced by `sh`, window sizes taken from the layout string. **measured**

| | Kept |
|---|---|
| Snapshots | save-restore-save identical in all |
| Windows (layout geometry, pane ids ignored) | all |
| Panes (folder) | all |

Snapshots taken close together are near duplicates; a corpus should pick distinct layouts across months. Pane ids and the layout checksum legitimately change on restore and are normalised away.

The tmux crash: with `set -g window-size manual` and no client attached, `new-window -d` killed the private server. The macOS crash report shows SIGSEGV in `clients_calculate_size` called from `default_window_size` and `spawn_window`. **measured** (`~/Library/Logs/DiagnosticReports/tmux-2026-12-20-15*.ips`). The coordinator's tmux dive reports the same bug fixed upstream in 3.7, and notes that the round 1 emulators spike's tmux files use that setting. The restore here uses `default-size` instead. This is the kind of thing an oracle finds by accident: the reference itself crashes, so the harness must tell "target died" apart from "target differs".

## Conformance (esctest2, vttest)

Not run, for time. How it plugs in, from what was built: esctest2 is a Python program that runs inside the terminal under test, sends sequences, and reads replies. Our `PtyRun` already runs a program in a pty with libghostty-vt as the terminal and writes the terminal's replies back, which is exactly the loop esctest needs. So `PtyRun(["python3", "esctest.py", "--expected-terminal=xterm", ...])` against `vtterm` tests libghostty-vt, and the same command inside our daemon's pane tests the daemon's pass-through of queries and replies, which is the part we would write ourselves. vttest is interactive; the Contour approach (drive its menus, save each screen as a golden dump, compare) fits `screen()` plus a scenario file.

The coordinator also pointed at tmux's own `regress/`: 35 input scripts that use about eight tmux commands through a `TEST_TMUX` variable (read by the tmux dive, not by me). A tmux-shaped shim (`new-session`, `send-keys`, `capture-pane`, `kill-server` and a few more) that maps onto this adapter would let them run against our daemon. Worth doing only for the input scripts, and only once our daemon has a command line: they are cheap tests someone else wrote and cannot have tuned to us. Not worth it for the rest, which test tmux-specific behaviour such as its config parser.

## Hold-out design

- **Split.** Scenarios are data files. The building agent sees a visible set; a hidden set lives outside its worktree and is run by the checker, never by the builder. Split by kind, not at random: the visible set has one scenario per feature; the hidden set composes features (split, then resize the outer terminal, then zoom, then close), because the prior research shows composition is where builds that pass alone fail.
- **Keeping the hidden set honest.** It must be generated from the reference, not written against our build: every hidden scenario must pass on tmux (or direct, for keys) before it is admitted, and a scenario that fails on the reference is quarantined. The builder gets only pass or fail per hidden scenario, never its text. Rotate a few hidden scenarios into the visible set each milestone and replace them, so the hidden set does not go stale.
- **Measuring the check's own false passes.** Keep a mutant list like `seeded.py` and run it against our daemon's adapter on every change to the harness: each mutant must flag at least one row, and the expected row. A mutant that stops being caught means the check got weaker. Measure false alarms by running clean against clean five times; any row that ever differs is flaky and moves to a looser check (as `scrollback` must).
- **Structural audit.** The oracle sees screens and bytes. It cannot see whether the daemon fakes them (for example a special case for the probe). A no-op ablation, as in the prior research, covers that: replace the daemon's input path with a pass-through of nothing and confirm the score drops to zero.

## What our daemon's adapter must expose

- A pty-attachable client, so keys and screens go through the same path as for every other target. Nothing special.
- **Layout as data**: tabs (index, name, active), panes (id, rectangle in cells, folder, active, zoomed). Zellij's `list-panes --json` is the model to copy; tmux's format strings work too.
- **One pane's text and cursor by id**, independent of what is drawn (so a hidden pane or a zoomed layout can still be checked).
- **Actions by name** over the command line or socket (split with folder, new tab with folder, select tab, resize by cells, move tab, zoom, close, copy mode, scroll), which is also what agents need.
- **A readiness signal** (the pane accepts input), so tests do not need the retry loop Zellij and tuios forced.
- A save format and a restore command, so the save-kill-restore check runs on it as it runs on tmux.
- Clean isolation: a socket path and state folder from the environment, no session restore unless asked, and a stop command that leaves no process behind. tuios's silent restore and daemon cost a third of my debugging time.

## What could not be automated

How it feels: key latency as perceived, flicker, smoothness of resize, and whether a redraw tears. Looks: colours, faces in borders, glyph widths in the font, the theme. Anything that needs the Mac clipboard or the real Ghostty window (the copy check writes to a file instead). Mouse drag selection was not scripted. These need a person, or screenshots compared by eye.

## What this means for the design

- Make this harness the test harness for our daemon. Add the daemon as a sixth target; it needs only the adapter above. Keep `direct` as the reference for keys and tmux as the reference for structure.
- Ship with the kitty keyboard protocol passed through when the program asks, and with shift-enter turned into something rather than nothing when it does not. tmux 3.4's silent drop is the bug users blame on agents.
- Never bind a key in the root table that a shell or agent needs without a way through (`C-l`); let the oracle list which keys a configuration takes.
- Expose layout and pane state as JSON from day one. It is what made Zellij testable in minutes and what herdr and tuios would need wiring for.
- Upgrade the tmux reference to 3.8 before relying on it for structure, and keep a check that tells "target crashed" from "target differs".
- Keep geometry checks tolerant (fractions, 0.05) and text checks content-only; anything exact about scroll position is flaky.

## Not done / could not read

- esctest2 and vttest were not run (plug-in path described above).
- herdr and tuios were not run through the screen scenarios; only through the key table. Their layout APIs were not wired.
- tmux 3.8 as a second reference was not built or run, so whether shift-enter still vanishes there is unknown.
- Screen checks compared geometry and text, not cell attributes; libghostty can dump attributes (the emulators replayer does) but `vtterm` does not yet.
- No real agent (Claude Code, Codex) ran inside any target; the probe stands in for it. Claude Code asks for kitty flags differently from the probe's flag 1, which was not checked.
- Clean-against-clean false-alarm runs for the screen scenarios; five-run flakiness was measured for keys only.
- The seeded run's per-mutant timing and the harness's own speed-ups (shorter timeouts, parallel targets) are estimates, not measured.
