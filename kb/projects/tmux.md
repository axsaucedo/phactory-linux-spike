# tmux

Last read: 2026-12-22, source at `24721d9` (2026-12-22), `CHANGES` from 3.6 to 3.9, and the issues linked below. Tags such as `[src]` are explained in the [index](../index.md#how-sure-we-are).

## What it is and who it is for

The general-purpose multiplexer that phactory replaces, and our reference for how keys, copy mode and closing panes should behave. It is one C program with one main maintainer, and it is conservative about new protocols. Licence ISC. `[study]`

## Source

https://github.com/tmux/tmux. The development happens in OpenBSD and is mirrored there. The full study is `research/codebases/tmux.md` in the design record.

## Architecture in brief

- **Pty and emulator:** the server owns both. The emulator is its own (`input.c`, `screen-write.c`, `grid.c`). `[src]`
- **Threads:** one event loop for everything. `[src]`
- **What a client gets:** escape codes. The client passes its terminal's file descriptor to the server, and the server writes to it directly. `[src]`
- **Limit on drawing:** when a client is too far behind, output to it is discarded and it is redrawn, with a retry every 100 ms (`TTY_BLOCK_INTERVAL` in `tty.c`). `[src]`
- **Protocol:** binary messages with one version number. Client and server must match. `[src]`
- **Input:** decoded and encoded again by its own code (`tty-keys.c`, `input-keys.c`). It offers modifyOtherKeys to programs, not the kitty keyboard protocol. `[study]`
- **Layout:** a tree of cells, each with any number of children. `[study]`
- **Persistence:** none. A server crash loses everything. `[study]`
- **Tests:** 413 shell scripts that drive the real binary on a private server. `[src]`

## Worth taking

- **A frame hold that cannot stick.** A pane in synchronised output is not drawn, but a 1 second timer ends the hold if the program never does. Read `screen_write_start_sync` in `screen-write.c`. `[src]`
- **Wait longer for the rest of a sequence when one is expected.** A lone ESC normally waits for `escape-time`. It waits 500 ms while a query is unanswered or a paste end has half arrived. Read `tty-keys.c`, from "Get the time period". `[src]`
- **Name lookups at most twice a second.** Read `names.c` (`NAME_INTERVAL`). `[src]`
- **Clean signals for every child.** Read `spawn.c` and `proc_clear_signals` in `proc.c`. `[src]`
- **One primitive for overlays.** Popups were replaced by floating panes, which are ordinary panes. Read the 3.7 to 3.9 entries in `CHANGES`. `[issue]` ph's popup is built this way (`adrs/client.md`).
- **Its input tests.** `regress/input-*.sh` need only about six commands, so a small shim could run them on our daemon. `[study]`

## What we already took

The prefix keys, the vi copy mode key for key (checked against tmux by the `c02` workflow), zoom, wrapping movement, closing a shell's pane on any exit, composing in the daemon, and tests that run the real binary from outside.

## What we do differently, and why

- **The emulator is Ghostty's, not ours.** Most of the fixes below are in code we do not have to write.
- **The daemon sends frames over a socket** instead of holding the client's terminal. That leaves room for other kinds of client.
- **Every pane has its own box.** The focused border is one unbroken line. It costs two columns per split.
- **The layout is saved on every change** and restored.
- **JSON for scripts,** not a format language.

## Beside ph, driven by a model

On 2026-12-24 a Sonnet did twelve tasks in a private tmux with no text about it, and the same in ph with only `ph skill`. `[run]` The runs are in `research/agent-skill-eval.md`.

- **Every model knows tmux.** No failed command in twelve runs but one, `-d -P -F '#{pane_id}'` every time, and `tmux wait-for` with a channel to learn that a shell command has ended. ph has no such channel. The model used a marker on the screen instead.
- **It does not say what an agent does.** The model read screens in a loop: 30 commands to wait for the first of two agents, against 6 in ph, and then it could not say which was first. 17 reads to wait for a server, against 1 `ph wait --text`.
- **It does not know who opened a pane.** The task to close only its own panes was impossible. The model looked at 30 things, found nothing, and rightly closed none.
- **Arranging is as short:** `break-pane -n`, `select-pane`, `resize-pane -Z`. tmux names the new window in the same command; ph needs a second one.
- **A pane that runs a command goes when that ends,** also with an error. ph keeps it, so the reason can be read.

## Fixed after users hit it

None of these has been followed up in phactory unless it says so.

1. **A paste end that never comes.** Terminal.app loses the end marker of some pastes, and every later key became paste text. tmux now gives up after 5 seconds. Ours does the same since 2026-12-22: see [input](../concepts/input.md#pastes-that-pause). [#4527](https://github.com/tmux/tmux/issues/4527) `[issue]` `[run]`
2. **A half-read reply typed into the pane.** A clipboard reply that arrived in two parts ran into the ESC timer and came out as keys. [#5388](https://github.com/tmux/tmux/issues/5388) `[issue]`
3. **The longer ESC wait never ended** on a terminal that did not answer one query, so every ESC took 500 ms. If we lengthen our wait, it needs an end too. [#5777](https://github.com/tmux/tmux/issues/5777) `[issue]`
4. **Frames torn when a synchronised update spans two reads.** [#4983](https://github.com/tmux/tmux/issues/4983) `[issue]`
5. **The first Claude Code screen missing,** because a clear inside a synchronised update was never sent to the client. [#5340](https://github.com/tmux/tmux/issues/5340) `[issue]`
6. **Clipboard writes dropped** when they came right after a synchronised update. [#5653](https://github.com/tmux/tmux/issues/5653) `[issue]`
7. **A spinner that sends whole lines.** One animated cell resent a 16 KB truecolour row 58 times a second, 65 times what the program wrote. We also resend whole rows. [#5755](https://github.com/tmux/tmux/issues/5755) `[issue]`
8. **A server that spins for ever** while drawing a row with a broken wide character, seen with 65 panes of agents. Only SIGKILL ended it. [#5024](https://github.com/tmux/tmux/issues/5024) `[issue]`
9. **Live output drawn over an open menu.** ph draws its popup last, over the finished frame, and `p02` checks it over a pane that prints. [#5593](https://github.com/tmux/tmux/pull/5593) `[issue]`
10. **Crashes on entering copy mode on macOS** after hours of use, twice reported, worked around by changing the allocator in 3.7c. [#4962](https://github.com/tmux/tmux/issues/4962), [#5385](https://github.com/tmux/tmux/issues/5385) `[issue]`

## To revisit

- 3.9 lets copy mode select a command's output by its OSC 133 marks. Do we want that?
- 3.9 skips unchanged cells when drawing. Read how when we look at item 7.
