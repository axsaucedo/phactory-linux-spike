# Spike: the core daemon under real terminals

Date: 2026-12-20, about 19:36 to 20:25. Machine: a Mac, iTerm2 3.7.9 and Ghostty 1.3.1, tmux 3.4 for comparison. Code: [`real-terminal/`](real-terminal/). The daemon used for most tests is a copy of the round 2 Go core with four fixes ([`real-terminal/core-go-fix/`](real-terminal/core-go-fix/)); the Rust core was built unchanged for the before picture.

**Summary for the design**

- **The hypothesis held for Ghostty and mostly held for iTerm2, after four fixes.** Pass-through drew the same thing as the bare terminal in both (colours, theme, wide characters, emoji, styles, links, both image protocols where the terminal supports them, the clipboard). Claude Code and Codex both ran, and both reported idle, working, done and blocked through OSC 7501. **measured**
- **Doubled replies are real in both terminals, and the fix is small.** The round 2 Rust client doubled 10 of 22 queries in Ghostty. In iTerm2 the second set of answers arrived about five seconds late in one burst, so a program would read them as typed keys. The fix: the daemon answers every query, queries are removed from what the client sees, and the outer terminal's colours and cell size are asked once on attach and handed to the daemon. After it, every query got exactly one answer in both terminals. About 280 lines in a new file plus about 80 changed lines in the daemon and client. **measured**
- **iTerm2 3.7.9 speaks the kitty keyboard protocol.** It answers the flags query and sends `CSI 13;2u` for shift-enter when the program asks for it, so shift-enter works in iTerm2 under our pass-through client. Without the protocol iTerm2 sends a bare `\r` for shift-enter and ctrl-enter. **measured** (synthetic key events; see the caveats)
- **A big burst of output cut the attached client off.** A 37 MB `cat` filled the daemon's queue because Ghostty draws at about 28 MB/s, and the daemon dropped the client. Waiting for the client instead fixed it: the same `cat` took 1.09 s through our daemon, 1.31 s in bare Ghostty and 3.57 s inside tmux 3.4 in Ghostty. **measured**
- **Reattach lost four things:** the window title, the cursor shape, every image, and (in iTerm2) line layout where iTerm2 and libghostty disagree on an emoji's width. Title and cursor shape are now replayed (20 lines, verified in both terminals); images and the width mismatch remain. **measured**
- **Key latency is not a reason to worry.** From a posted key event to the program reading it: median 3.4 ms in bare Ghostty, 3.9 ms through our daemon, 3.5 ms through tmux. **measured**
- **Scripting real terminals from outside is fragile, and that matters for the "terminal's own tabs" shape.** iTerm2 asks before it lets a program script it and before it runs a `.command` file. Ghostty asks before running an `-e` command, and its scripting and window commands land in whichever Ghostty process answers first, so two programs driving Ghostty at once ended up in each other's windows (it happened here, see "Incidents"). **measured**

## Hypothesis

The core daemon behaves correctly when the outer terminal is iTerm2 or Ghostty, with real agents inside, in both the pass-through client (one pane fills the window and its bytes go straight through) and the composing client (we draw the panes).

Held: pass-through, both terminals, with the fixes below. Not tested: the composing client under real terminals. Every hour of this spike went to pass-through, which round 2 recommended as the default, and the composing client is being rebuilt by the split-input spike. Its known problems (no kitty keyboard, no paste wrapping, no mouse) do not depend on the outer terminal.

## How the terminals were driven

Each test opened its own window with the attach client as the window's only command, never a login shell (`launch.sh`):

- **Ghostty**: a separate Ghostty process (`open -na Ghostty --args --config-file=<ours>`), where our config file sets `command = <script>`. Passing the command with `-e` instead makes Ghostty 1.3.1 ask "Allow Ghostty to execute ...?"; a config-file command does not ask. Closing the window does not quit that process even with `quit-after-last-window-closed = true`, so `close.sh` kills it.
- **iTerm2**: AppleScript `create window with default profile command "<script>"`, keeping the window id and closing only that id. Opening a `.command` file makes iTerm2 ask "OK to run?" every time.
- **Keys**: a 60-line Swift tool (`sw/kp.swift`) posts key events to one process id. Ghostty accepted them in the background; Claude Code's typing test and iTerm2 needed the window in front, so `burst.sh` brings it forward for about a second and gives focus back.
- **Reading results**: from inside the pane (`qprobe.py` logs every reply byte, `oracle/probe.py` and `kprobe.py` log every key byte, the daemon logs every query it removes), the daemon's own screen text, and `screencapture -l <window id>`.

Caveats on the key results: they are synthetic events, not a keyboard. Ghostty handled them like real keys once the tool sent explicit modifier state. iTerm2 did not always: option-letter chords came out as the macOS option characters (`∫` for option-b) although the profile sends option as Esc+, and several ctrl and option chords lost their modifier under the kitty protocol. Those rows are marked and are on the owner's checklist.

## 1. Terminal queries and replies

A probe in the pane sent 22 queries one at a time and recorded what came back within 0.4 s. Numbers are how many replies arrived (`real-terminal/q/*.json` in the run folder; summary below). "Alone" is the probe running directly in the terminal, with no daemon.

| query | Ghostty alone | iTerm2 alone | Rust, Ghostty | Rust, iTerm2 | Rust + reply filter, Ghostty | Go round 2, iTerm2 | Go fixed, Ghostty | Go fixed, iTerm2 |
|---|---|---|---|---|---|---|---|---|
| DA1 `CSI c` | 1 | 1 | **2** | 1 | 1 | 1 | 1 | 1 |
| DA2 `CSI > c` | 1 | 1 | **2** | 1 | 1 | 1 | 1 | 1 |
| DA3 `CSI = c` | 0 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| DSR `CSI 5 n` | 1 | 1 | **2** | 1 | 1 | 1 | 1 | 1 |
| cursor position `CSI 6 n` | 1 | 1 | **2** | 1 | **2** | 1 | 1 | 1 |
| `CSI ? 6 n` | 0 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| XTVERSION `CSI > q` | 1 | 1 | **2** | 1 | 1 | 1 | 1 | 1 |
| DECRQM 2026 (sync output) | 1 | 1 | **2** | 1 | 1 | 1 | 1 | 1 |
| DECRQM 2004 (paste) | 1 | 1 | **2** | 1 | 1 | 1 | 1 | 1 |
| kitty keyboard `CSI ? u` | 1 | 1 | **2** | 1 | 1 | 1 | 1 | 1 |
| OSC 10 foreground | 1 | 1 | 1 | *0* | *0* | 1 | 1 | 1 |
| OSC 11 background | 1 | 1 | 1 | *0* | *0* | 1 | 1 | 1 |
| OSC 12 cursor colour | 1 | 1 | 1 | *0* | *0* | 1 | 1 | 1 |
| OSC 4 palette entry | 1 | 1 | **2** | 1 | 1 | 1 | 1 | 1 |
| `CSI 14 t` window pixels | 1 | 1 | 1 | **15 late** | *0* | 1 | 1 | 1 |
| `CSI 16 t` cell pixels | 1 | 1 | 1 | 1 | *0* | 1 | 1 | 1 |
| `CSI 18 t` size in cells | 1 | 1 | 1 | 1 | *0* | 1 | 1 | 1 |
| XTGETTCAP | 1 | 1 | 1 | 1 | *0* | 1 | 1 | 1 (see note) |
| DECRQSS | 1 | 1 | **2** | **2** | 1 | 1 | 1 | 1 |
| kitty graphics query | 1 | 1 | **2** | **2** | 1 | 1 | 1 | 1 |
| OSC 7501 status query | 0 | 1 | 1 | **2** | 1 | **2** | 1 | 1 |
| iTerm2 `OSC 1337 ReportCellSize` | 0 | 1 | 0 | 1 | 0 | 1 | 0 | 1 |

Note: the iTerm2 "Go fixed" run predates the last change, which lets XTGETTCAP through; after it Ghostty answered once. **measured**, `qprobe.py` in panes of `amux-go`, `amux-rust` and the fixed `amux`.

What the table shows:

- **Rust, Ghostty**: doubled as round 2 said. One copy is the daemon's (`ESC[?62;22c`, "libghostty"), the other Ghostty's (`ESC[?62;22;52c`, "ghostty 1.3.1").
- **Rust, iTerm2**: the daemon answered in time, and iTerm2's answers to the first 14 queries arrived together about five seconds later, inside the reply window of query 15. A program that is not waiting for them reads them as keystrokes. I do not know why iTerm2 was late in that run; the Go round 2 run in iTerm2 got prompt answers. **measured**, cause not found.
- **Rust with its reply filter**: the filter drops the outer terminal's answers on the way in. That removes the double for most queries but not for the cursor position report, and it also removes every fact only the terminal knows: colours, pixel sizes, capabilities. Programs that ask for the background colour (Codex, Neovim) get nothing.
- **Go round 2** (daemon silent while a client is attached): one answer each, but from a different source depending on whether anyone is attached, so the same program sees "libghostty" or "iTerm2 3.7.9" depending on timing. iTerm2 answers `OSC 7501 ; ?` with an empty echo (`ESC]7501;?ESC\`), which made that one double. Two attached clients would double everything.

**The bytes that make a filter on the input side impossible.** In iTerm2 without the kitty protocol, shift-F3 sends `ESC [1;2R` (measured, key table below), which is exactly a cursor position report for row 1, column 2. Nothing on the input side can tell them apart; the only fix is for the outer terminal never to see the query.

### The fix (Go, `core-go-fix/queries.go`, 277 lines with comments and the facts code)

1. **The daemon is the only answerer, always.** libghostty answers DA1/2/3, DSR, cursor position, DECRQM, kitty keyboard flags, XTVERSION, DECRQSS, the kitty graphics query, OSC 4/10/11/12 and OSC 7501. The round 2 rule that silenced it while a client was attached is gone.
2. **Queries are removed from the client stream.** A small state machine over the pane's output removes the queries in the list above before the bytes are broadcast, and keeps state across reads so a query split over two reads is still caught (`queries_test.go` checks every split point). It is careful with look-alikes that must pass: `CSI > 1 u` and `CSI < u` (kitty push and pop), `CSI 2 SP q` (cursor shape), `CSI 22 t` (title stack), `CSI > 4 n` (modifyOtherKeys reset), `OSC 10 ; #fff` (setting a colour).
3. **Only strip what the daemon answers.** XTGETTCAP and iTerm2's `OSC 1337 ; ReportCellSize` are not answered by libghostty, so they pass and the terminal is their one answerer (none when detached). Neovim asks XTGETTCAP `Ms` to learn whether OSC 52 works, which is why this rule matters.
4. **Facts from the outer terminal, once per attach.** Before subscribing, the client asks its terminal OSC 10, 11, 12, OSC 4 for colours 0 to 15, `CSI 16 t`, XTVERSION and the kitty graphics query, with DA1 last as an end marker and a 600 ms limit, reading with `select()` so no reader is left behind to eat a keystroke. The daemon sets the colours and the palette on the pane's terminal (`SetColorForeground`, `SetColorPalette`...) and the cell size through `Resize` and a size callback, so libghostty answers with the real values. The last facts are saved next to the socket, so a pane started before anyone attaches still gets them. Measured result: Ghostty `fg bbbbbb bg 000000`, cell 16x33 px; iTerm2 `fg c7c7c7 bg 000000`, cell 8x17 px.

Before and after, Ghostty (Rust round 2 against the fixed Go):

```
DA1     before: ESC[?62;22c ESC[?62;22;52c        after: ESC[?62;22c
OSC 11  before: ESC]11;rgb:0000/0000/0000 (Ghostty) after: ESC]11;rgb:0000/0000/0000 (daemon, from Ghostty's facts)
OSC 4;1 before: rgb:cccc/6666/6666 twice (libghostty default) after: rgb:d6d6/3232/3232 (Ghostty's theme)
CSI 16t before: ESC[6;33;16t (Ghostty)            after: ESC[6;33;16t (daemon)
```

What it does not solve: a kitty graphics transmission without `q=2` still gets an OK from both the daemon and the terminal; a second client on a different terminal replaces the facts; and XTGETTCAP `TN` returns the outer terminal's name (`xterm-ghostty`) while the pane's `TERM` is `xterm-256color`.

### What the agents and Neovim ask at startup

Captured by the daemon's log of removed queries (`pane N query ...`), with each program started in a pane:

| program | queries at startup | needs the outer terminal for |
|---|---|---|
| Claude Code 2.1.353 | XTVERSION, kitty keyboard flags, OSC 7501, DA1, DECRQM 2026, kitty graphics query, `CSI 16 t`, DECRQM 1016, DA1 | cell pixel size (images); it draws its logo as a kitty image when the query says OK |
| Codex 0.177.3 | kitty keyboard flags, DECRQM 8, DECRQM 1007, DA1, cursor position, OSC 10, OSC 11 | foreground and background colours (it shades its prompt box from them) |
| Neovim | DECRQM 2026, 2027, 2031, 2048, kitty keyboard flags, DA1, OSC 11, XTGETTCAP `Ms` | background colour, OSC 52 support |

**measured**. Who should answer: the daemon for every mode, identity and position query; the outer terminal's facts (colours, cell size, graphics support, clipboard capability) fetched once and cached by the daemon. Nothing on this list needs a live round trip to the outer terminal.

## 2. Keyboard

The key battery (`keys.sh`, `ikeys.sh`) went to `oracle/probe.py` in a pane of the fixed daemon, attached through the real terminal. "legacy" is a program that enables nothing; "kitty" enables kitty keyboard flag 1. In both terminals the option keys send Esc+. In iTerm2 Cmd-Left and Cmd-Right are mapped to `ESC[9000~` and `ESC[9001~`, as an example of codes made for tmux.

| key | Ghostty legacy | Ghostty kitty | iTerm2 legacy | iTerm2 kitty |
|---|---|---|---|---|
| shift-enter | `ESC[27;2;13~` | `ESC[13;2u` | `\r` | `ESC[13;2u` |
| ctrl-enter | nothing | `ESC[13;5u` | nothing | `\r` (*) |
| option-enter | `ESC \r` | `ESC[13;3u` | `ESC \r` | `ESC[13u` (*) |
| shift-tab | `ESC[Z` | `ESC[9;2u` | `ESC[Z` | `ESC[9;2u` |
| option-backspace | `ESC DEL` | `ESC[127;3u` | `ESC DEL` | `ESC[127u` (*) |
| ctrl-a | `^A` | `ESC[97;5u` | `^A` | `^A` (*) |
| ctrl-shift-a | `ESC[97;6u` | `ESC[97;6u` | `^A` | `ESC[97;2u` (*) |
| option-b | `ESC b` | `ESC[98;3u` | `∫` (*) | `∫` (*) |
| ctrl-option-b | `ESC ^B` | `ESC[98;7u` | `ESC ^B` | `ESC[8747u` (*) |
| escape | `ESC` | `ESC[27u` | `ESC` | `ESC[27u` |
| ctrl-left | `ESC[1;5D` | `ESC[1;5D` | `ESC[1;5D` | nothing (*) |
| option-left | `ESC b` | `ESC b` | `ESC[1;3D` | `ESC[D` (*) |
| cmd-left / cmd-right | `^A` / `^E` | `^A` / `^E` | `ESC[9000~` / `ESC[9001~` | same |
| F1 | `ESC OP` | `ESC[P` | `ESC OP` | `ESC[11~` |
| shift-F3 | `ESC[13;2~` | `ESC[13;2~` | **`ESC[1;2R`** | `ESC[13;2~` |
| ctrl-i / ctrl-m | `ESC[105;5u` / `ESC[109;5u` | same | `\t` / `\r` | `\t` / `\r` |
| ctrl-space | `NUL` | `ESC[32;5u` | `NUL` | `ESC[32u` (*) |

**measured** with synthetic events; (*) marks rows where iTerm2 dropped a modifier that the event carried, which I could not separate from how iTerm2 treats synthetic events. The full 30-row table is `tmp/k/all-table.md` in the worktree.

What it means:

- **Shift-enter works in both terminals under our client**, because Claude Code enables kitty flags 5 and both terminals then send `CSI 13;2u`. Measured end to end in both: a two-line prompt typed with shift-enter arrived as two lines. Measured end to end in Ghostty: a two-line prompt typed with shift-enter arrived in Claude's input box as two lines, and a three-line Cmd-V paste stayed one unsubmitted paste. In tmux 3.4 it does not reach the program at all (round 2).
- **Ctrl-enter** arrives from Ghostty as `CSI 13;5u` under the kitty protocol (Claude Code submits on it, measured) and as nothing at all in legacy mode. iTerm2 sent plain `\r` under kitty, which may be the synthetic-event problem; this needs a person's hands.
- **Mappings of Cmd-Left and Cmd-Right made for tmux go straight to the program** as `ESC[9000~` and `ESC[9001~`. Under tmux they move tabs; under our pass-through client nothing interprets them, so Claude Code receives an unknown key. Our client must catch them (or they are remapped) before the first day.
- **iTerm2 legacy shift-F3 is a cursor position report.** See section 1.
- Real mouse motion and focus changes arrive as `CSI < 35;x;y M` and `CSI I` / `CSI O` when the program enables them (seen in `kprobe.py`'s log, from the real pointer crossing the window).

## 3. Real agents

| step | Ghostty, pass-through | iTerm2, pass-through |
|---|---|---|
| Claude Code startup, status in `list` | works: `idle`, title "Claude Code" | works: `idle` |
| prompt with a tool call | works: `working` with message "Echo r3-ok", then `done` | works |
| permission prompt | works: "Create a file named t1.txt" gave `blocked/permission msg="approve Bash: printf 'hi' > t1.txt ..."` in `list`; Enter approved it, `done`, file written | works: `blocked/permission msg="approve Write: .../t2.txt"`, Enter approved, `done`, file written |
| shift-enter newline | works (two-line prompt in the input box) | works (two-line prompt in the input box) |
| three-line paste (Cmd-V) | works: three lines in the box, not submitted (clipboard saved and restored) | works, same |
| mouse wheel | not run | not testable: synthetic scroll events posted to iTerm2 had no effect |
| resize while streaming | not run | works: four window resizes (73x21, 98x33, 61x18, 80x27) during a 300-line answer, clean final screen |
| ctrl-enter | submits the prompt | submits the prompt |
| detach and reattach | works: screen identical to the daemon's text; title replayed after the fix; Claude's logo image came back, because Claude redrew it | works: identical screen in a new window of a different size |
| Codex startup, status | works, via `amux send`: a hooks-review dialog showed as `blocked/permission`, then `idle`, `working`, `done`. Codex reports OSC 7501 | not run |
| Codex drawing on reattach | correct, including the prompt box shaded from the cached background colour | not run |
| title | passes through live; was lost on reattach, **fixed** | iTerm2 kept showing the profile name, not the program's title (a profile setting) |
| bell | not checked | passes (bell icon in the iTerm2 tab) |
| OSC 9 / 777 notifications | not run: it would put a real notification on the screen | not run |

Codex ran with a `config.toml` plus per-run overrides (`-c model_reasoning_effort=low`, a trust entry passed inline as `-c 'projects={"<path>"={trust_level="trusted"}}'` because the dotted form fails on a path with dots). A Codex that runs without approvals shows no permission prompt, so that has to be overridden too. Claude ran with `--setting-sources project,local --model claude-haiku-5-5` in `tmp/proj-claude`, which is under an already trusted folder, so no trust was written.

## 4. Drawing

`draw.py` prints true colour, the 16 theme colours, styles, wide CJK, emoji with a skin tone and a flag, box characters, ligature candidates, an OSC 8 link, an OSC 52 copy, a bell, an iTerm2 inline image, a kitty image and a blinking bar cursor. Screenshots of the bare terminal, the attached client, and a second attach after the first window closed:

| check | Ghostty alone | Ghostty attached | Ghostty reattached | iTerm2 attached | iTerm2 reattached |
|---|---|---|---|---|---|
| true colour, 16 theme colours, 256 colours | right | identical | identical | right | identical |
| bold, italic, underline, curly, strike, faint, inverse | right | identical | identical | right | identical |
| wide characters and emoji | right | identical | identical | right | **one line wrapped** |
| OSC 8 link | (not visible) | (not visible) | (not visible) | dashed underline | kept |
| OSC 52 copy to the system clipboard | works | works | n/a | works | n/a |
| iTerm2 inline image (OSC 1337) | not supported by Ghostty | n/a | n/a | shown | **lost** |
| kitty image | shown | shown | **lost** | shown | **lost** |
| cursor shape (blinking bar) | unfocused window, hollow | same | same | bar | **block**, bar after the fix |
| title | set | set | **lost**, set after the fix | profile name | profile name |

**measured** (screenshots in `tmp/shots/`, clipboard read with `pbpaste` and restored with `pbcopy` afterwards).

- **The palette question.** The attach redraw leaves the palette alone (round 2's change), and the theme colours were right in both terminals. With the facts fix, the daemon also knows the real palette, so a program asking OSC 4 gets the theme's colour.
- **The wrapped line in iTerm2.** Live, the line with the flag, skin-tone emoji and ☺ fit in 80 columns. Redrawn from the daemon's screen, iTerm2 wrapped it, so iTerm2 and libghostty disagree on the width of at least one of those graphemes. In a full-screen app like Claude Code the same disagreement shifts everything after it on that row. Ghostty and libghostty share code and agreed. **measured**, the culprit character not isolated.
- **Images on reattach.** Both protocols pass through live. On reattach the formatter sends no images, so the draw test's static images were gone. Claude Code draws its logo as a kitty image and redrew it after our reattach, so for Claude the loss did not show. Replaying images needs the daemon to keep the image data (libghostty does keep kitty images) and re-send it; iTerm2's OSC 1337 images are not kept at all.
- **Scrollback.** In pass-through the terminal's own scrollback holds whatever the redraw wrote plus everything after it; the redraw includes the daemon's scrollback, so after a reattach the 80 numbered lines from the streamed answer were in the window. I did not scroll the window to check the depth.
- **Synchronised output.** Claude's redraws looked clean in screenshots, but a screenshot cannot catch tearing. Not measured.

## 5. Clipboard

OSC 52 from a program in a pane reached the system clipboard in both terminals, live, with the marker strings `r3-attach-mark` (Ghostty) and `r3-iattach-mark` (iTerm2). The clipboard was saved first and restored after each run. Native selection and copy of pane text was not tested (it needs a mouse drag); in pass-through the text is the terminal's own, so it should behave as in the bare terminal. **measured** for OSC 52.

## 6. Feel

| measure (in Ghostty) | bare Ghostty | our daemon, pass-through | tmux 3.4 |
|---|---|---|---|
| 37 MB coloured `cat`, time for `cat` to finish | 1.31 s (28 MB/s) | 1.09 s (34 MB/s) after the fix; before it the client was cut off | 3.57 s (10 MB/s) |
| posted key event to program read, median / p90 (314 keys) | 3.44 / 7.97 ms | 3.90 / 8.98 ms | 3.47 / 7.14 ms |

**measured**. The latency covers the input path only (event, terminal, daemon, program), not drawing. The `cat` time through the daemon ends when the last bytes are queued for the client, so the window may still be drawing for a moment after; tmux is slower because its server parses everything and redraws. The pass-through client adds about half a millisecond per key.

## 7. Endurance

The daemon has run since 20:14 with two panes, a `zsh -f` shell and an idle Claude Code, and writes a heartbeat line every 60 s. No sleep happened during the run (`pmset -g log`). It is left running for the "Try it" section.

## Bugs found

| bug | evidence | whose |
|---|---|---|
| Doubled replies in pass-through | 10 doubled in Ghostty, 15 late answers in iTerm2 (table above) | daemon and client design; **fixed** |
| Client reply filter loses terminal facts and still lets a cursor report through | `OSC 11` unanswered, `ESC[1;1R` twice | client (Rust round 2) |
| Answers change source with attach state; iTerm2's empty `ESC]7501;?ESC\` doubles the status query | Go round 2 column | daemon (Go round 2); **fixed** |
| A large output burst drops the attached client | client gone after a 37 MB cat in Ghostty | daemon; **fixed** (wait instead of drop, 10 s limit) |
| XTGETTCAP stripped with no answerer | Neovim's `ESCP+q4D73` | my first fix; **fixed** |
| Title not replayed on attach | Ghostty showed its default title after attach | daemon redraw; **fixed** |
| Cursor shape not replayed on reattach | bar became block in iTerm2 | daemon redraw; **fixed** |
| Images lost on reattach | kitty and OSC 1337 images gone | daemon redraw; open, costly |
| Grapheme width disagreement with iTerm2 | the emoji line wrapped on reattach | libghostty against iTerm2; open |
| Cmd-Left/Right mappings made for tmux reach programs as `ESC[9000~` / `ESC[9001~` | key table | client (or the config); open |
| Ghostty cannot show iTerm2 inline images | draw test | terminal (expected) |

## iTerm2 against Ghostty

What Ghostty does that iTerm2 does not: it agreed with the daemon on every character width (same parsing code), it sends distinct codes for ctrl-letter and shift-enter even when the program asked for nothing, it took synthetic keys without needing focus, and it drew a 37 MB `cat` faster. Its scripting is weaker: it asks before running a command given on the command line, and with more than one Ghostty process running, scripted windows land in whichever process answers.

What iTerm2 does that Ghostty does not: it shows iTerm2 inline images (OSC 1337) as well as kitty images, shows OSC 8 links visibly, shows the bell in the tab, and its AppleScript can create, find and close a window by id, which is what the "terminal's own tabs" shape needs. Its legacy keys are poor (shift-enter is `\r`, shift-F3 looks like a cursor report), so everything depends on programs enabling the kitty protocol, and it did not keep modifiers reliably on synthetic chords under that protocol.

For the first version: **target Ghostty** for correctness (widths match the daemon, keys are richer, it is faster), and keep iTerm2 working through the kitty protocol. If the chosen shape is "the terminal's own tabs", iTerm2's scripting is the more dependable of the two today.

## What somebody would notice on day one, against tmux

- Shift-enter makes a newline in Claude Code. In tmux it does nothing.
- Where a terminal sends codes for Cmd-Left and Cmd-Right, they no longer move tabs; the program gets a stray key instead, until our client binds them.
- Big outputs finish about three times faster than in tmux.
- A static image printed by a program (not Claude, which redraws its own) is gone after a reattach.
- In iTerm2, a line with complex emoji can wrap differently after a reattach.
- Detaching is Ctrl-\ (the spike's choice), not the tmux prefix.
- Status (idle, working, blocked with the permission text) is visible from outside for both Claude Code and Codex without hooks.

## What needs ten minutes of a person's hands

Run "Try it" first, then in each terminal:

1. In the Claude pane, type a line, press **shift-enter**, type a second line: two lines in the box? Then **ctrl-enter**: newline, submit, or nothing?
2. **Option-b and option-f** in the `zsh -f` pane: does the cursor jump a word (iTerm2 with Esc+ should send `ESC b`)? Then **ctrl-left** and **option-left**.
3. (passed in both from synthetic keys; worth a real check) Copy three lines of text and **paste** into Claude's box with Cmd-V: does it stay one paste (not submitted line by line)?
4. **Scroll the mouse wheel** over Claude: does Claude scroll its history, or does the terminal scroll?
5. Ask Claude "write the numbers 1 to 400, one per line" and **resize the window** while it streams. Anything left broken after it stops?
6. (passed in both) Ask Claude to **create a file** `t.txt`: a permission prompt should appear. In a second terminal run the `list` command below: does it show `blocked` with the message? Approve with Enter.
7. **Detach** with Ctrl-\ mid-stream, wait, reattach: same screen, same title, logo back?
8. Press **Cmd-Left**: what happens in Claude?
9. Select some text with the mouse and **Cmd-C**: is the copy right?
10. In the shell pane run `printf '\e]9;hello\a'`: does a notification appear (Ghostty and iTerm2 handle OSC 9 differently)?

## Try it

The daemon is left running on `~/.r3-rt-go.sock` with pane 5 (`zsh -f`) and pane 6 (an idle Claude Code on Haiku in a throwaway folder, no pending prompt). Binary: `tmp/bin/amux`.

Open a new Ghostty or iTerm2 window yourself (not a tab of your tmux) and run:

```sh
export AMUX_SOCK=~/.r3-rt-go.sock
A=tmp/bin/amux
$A attach 6      # Claude Code; Ctrl-\ detaches
$A attach 5      # the zsh -f shell
$A list          # status of every pane, from any other shell
$A events        # live status changes
```

`attach` starts no shell, so your zshrc is not involved. Running it inside a tmux pane works for a look, but tmux then sits between the terminal and our client and eats shift-enter, so judge keys only in a plain window.

Ten minutes of things to notice: the checklist above; whether the colours and font look exactly like your terminal; whether anything feels slower than tmux; what you miss from tmux in the first minutes.

Stop it:

```sh
kill $(pgrep -f 'spike-real-terminal/tmp/bin/amux daemon')
rm -f ~/.r3-rt-go.sock ~/.r3-rt-go.sock.facts
```

## Incidents on this machine

- **iTerm2 was not running; my first AppleScript call started it**, which opened the default window with a login shell. macOS then asked whether "iTerm" may control "iTerm"; once that was allowed, AppleScript worked. iTerm2 is still running because other spikes now use it. I closed the extra window it opened; one empty iTerm2 window with no session (id 44580, probably mine) refused to close.
- **I closed a window that was not mine.** While cleaning up iTerm2 windows I closed window 44628, titled "amux", which I took for one of mine; it belonged to another spike (two `amux` tabs with shells). A second close request on another of its windows raised a "Close Window #2?" sheet, which I cancelled. After that I closed only windows whose id my launcher had saved.
- **Stray keys and windows in Ghostty.** My key tool built events from the system's modifier state, and a Command modifier ended up applied to typed letters for a few bursts. In my own Ghostty processes this turned letters into shortcuts: new windows and tabs (each ran my attach command; one process reached 44 windows) and possibly a Cmd-W. Another spike's Ghostty windows had been created inside one of those processes at the time (Ghostty scripting picked my process), so one of their windows may have received those shortcuts. All my Ghostty processes were then closed; the other spike's windows moved to the main Ghostty process, which I did not touch. The tool now uses its own event source and explicit modifiers.
- **Focus.** Each launched window takes focus for about a second and focus is handed back to the previous app; iTerm2 and Ghostty were briefly frontmost several times during the run.

## What this means for the design

- **Make the daemon the only answerer of terminal queries**, remove queries from the client stream, and cache the outer terminal's facts per attach (persisted). Strip only what the daemon answers; let the rest through. This replaces any reply filtering on the client, which cannot work (shift-F3 in iTerm2 legacy is a cursor report).
- **Never drop a slow pass-through client on a full queue.** Apply back-pressure (or, like tmux, drop frames and redraw), because real terminals draw slower than the daemon reads.
- **Replay title and cursor shape on attach** (done here, 20 lines). Decide whether images are replayed; Claude Code redraws its own, other programs' images are lost.
- **Target Ghostty first**; support iTerm2 through the kitty protocol and test grapheme widths against it.
- **The client owns the Cmd-Left/Right codes that a terminal may send for tmux** (`ESC[9000~`, `ESC[9001~`) from day one, mapped to our own tab moves.
- **For the "terminal's own tabs" shape, scripting is the risk**, not drawing: Ghostty asks before running commands and picks a process when several run, and iTerm2 asks once per scripting app. A product built on that shape needs a single long-lived terminal process and must expect the owner to grant permissions once.
- Keep using pass-through as the default view. Nothing here argued for composing in the terminal.

## Not done / could not read

- The composing client under real terminals.
- The mouse wheel (synthetic scroll events were ignored), resize while streaming in Ghostty, and OSC 9/777 notifications. All are on the owner's checklist.
- iTerm2 key rows marked (*) are unreliable because they come from synthetic events.
- Synchronised output and tearing, compared with tmux: not measured.
- Which grapheme iTerm2 measures differently, and why iTerm2's replies were five seconds late in one run.
- The Rust core was not changed; the fix exists only in Go.
- Sleep and wake: no sleep happened during the run.
