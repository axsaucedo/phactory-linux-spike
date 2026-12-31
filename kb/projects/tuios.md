# tuios

Last read: 2026-12-22, source at `53b6774` (2026-12-22), release notes 0.12.0 to 0.13.3, and the issues linked below. Tags such as `[src]` are explained in the [index](../index.md#how-sure-we-are).

## What it is and who it is for

A terminal window manager in Go for people who run many agents: tiled panes, an inbox of what waits for you, hooks for 19 agents. It is the most complete tool of this kind, written almost entirely by one person, and also a warning: about 930,000 lines and 221 daemon commands. Licence MIT. `[study]`

## Source

https://github.com/Gaurav-Gosain/tuios. The full study is `research/codebases/tuios.md` in the design record.

## Architecture in brief

- **Pty and emulator:** the daemon owns the pty and one emulator per pane. Each client runs a second emulator per pane. The emulator is its own, in Go, or libghostty-vt in a separate build. `[study]`
- **Threads:** many goroutines. The client's model runs on one. `[study]`
- **What a client gets:** a snapshot tied to a position in the output, then the pane's raw output from there. `[study]`
- **Limit on drawing:** the display's frame rate. Output within 50 ms of a key counts as its answer and goes faster (`internal/app/frame_rate.go`). `[src]`
- **Protocol:** binary for clients, JSON lines for scripts and agents. `[study]`
- **Input:** encoded again per pane by its own code in `vt/`. `[src]`
- **Layout:** a two-way split tree with ratios. `[src]`
- **Persistence:** a file per session about 2 seconds after a change, plus history. Agents are offered for resume, not resumed. `[study]`
- **Tests:** about 8,600 Go tests, many against the real binary, with tmux and Ghostty as references. `[study]`

## Worth taking

- **The inbox as items the daemon owns.** An item closes by itself when its reason goes away, and a pane has at most one blocking item. Read `internal/session/attention.go` before phase 3. `[study]`
- **Ranked sources of state, not scores.** A weaker source never overwrites a stronger one. Read "Sources and precedence" in `docs/AGENT_STATE.md`. `[study]`
- **Settle, snooze and quiet** as fields of a pane. `[study]`
- **Rules for a correct reattach,** each with a test. Read `docs/REHYDRATION.md` if we ever send raw output to a client. `[study]`
- **Key hints that drop the least important first** when the row is narrow. Read `internal/app/mode_legend.go`. `[study]`
- **A test that an idle client writes nothing.** Read `docs/perf.md`. `[study]`
- **Error replies that carry the command that fixes them.** Read `docs/protocol.md`. `[study]`

## What we already took

An `unknown` state that is never shown as idle, states drawn as shapes as well as colours, an ASCII set, a key that jumps to whoever waited longest, and JSON as the protocol from the first day.

## What we do differently, and why

- **No reading of the screen and no hooks.** Item 5 below is what the screen rules cost them.
- **A finished agent counts as needing you** until you have seen it. In tuios the jump key skips it.
- **The client has no emulator,** so there is one copy of the truth.
- **No modes and no inbox yet.** Their [#1673](https://github.com/Gaurav-Gosain/tuios/issues/1673) asks for help with how much there is to learn.

## Fixed after users hit it

None of these has been followed up in phactory unless it says so.

1. **No local network in panes on macOS** after the terminal that started the daemon quits. They fixed it with a small signed app that starts the daemon, and wrote down how to test and reset it. [#1133](https://github.com/Gaurav-Gosain/tuios/issues/1133), [#1143](https://github.com/Gaurav-Gosain/tuios/pull/1143) `[issue]`
2. **The daemon's environment leaking into what it starts.** A daemon started by an agent passed on that agent's session id and token. [#2171](https://github.com/Gaurav-Gosain/tuios/pull/2171) `[issue]`
3. **Prompts shown twice in bash after a pane got narrower.** Ghostty's library clears a marked prompt so the shell can redraw it, and bash redraws only the last line. The prompt mark has to say `redraw=last`. We use the same library, and have not tried this. [#2031](https://github.com/Gaurav-Gosain/tuios/pull/2031) `[issue]`
4. **Mouse movement sent to programs that asked only for clicks.** It looked like key presses in kakoune. We check the mode before sending motion. [#78](https://github.com/Gaurav-Gosain/tuios/issues/78) `[issue]`
5. **Two agents left waiting about 7 hours,** because a Codex update added a footer row and an empty input box read as a draft. [#1588](https://github.com/Gaurav-Gosain/tuios/issues/1588) `[issue]`
6. **Hover running seconds behind the mouse.** The limit between frames was counted from the start of a frame, so slow frames ate it. Count from the end. [#1123](https://github.com/Gaurav-Gosain/tuios/pull/1123), [#1137](https://github.com/Gaurav-Gosain/tuios/pull/1137) `[issue]`
7. **A program in a pane could take every connection** and lock out the person. Some are now reserved for the person, with a cap per pane. [#2170](https://github.com/Gaurav-Gosain/tuios/pull/2170) `[issue]`
8. **Prompt marks that could fill the daemon's memory,** because each one kept a copy of the text. [#2163](https://github.com/Gaurav-Gosain/tuios/pull/2163) `[issue]`
9. **A cursor that blinked fast** in an old WezTerm. Redraws restarted the blink, and it was the first thing a new user saw. [#1140](https://github.com/Gaurav-Gosain/tuios/issues/1140) `[issue]`
10. **Background agents flooding the inbox.** A pane can now be quiet, but its permission requests still show. [#921](https://github.com/Gaurav-Gosain/tuios/issues/921) `[issue]`

## To revisit

- Should "finished, not seen" count for our jump key? We say yes and they say no. Ask again after real use.
- Read `attention.go` again when phase 3 starts. It is three months old and changes fast.
