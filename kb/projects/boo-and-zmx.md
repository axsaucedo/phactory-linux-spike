# Boo and zmx

Last read: 2026-12-22, source of Boo at `39245a7` (2026-07-05) and zmx at `ee04cbf` (2026-12-14), the zmx changelog, and the issues linked below. Tags such as `[src]` are explained in the [index](../index.md#how-sure-we-are).

## What they are and who they are for

Two small Zig programs that keep a terminal session alive and do little else. Boo has a command line for agents. zmx is for people who want their terminal's own tabs and windows. They share one page because they have the same design, and they show how small a daemon on Ghostty's library can be: about 3,500 and 3,800 lines. Licence MIT for both. `[study]`

## Source

https://github.com/coder/boo and https://github.com/neurosnap/zmx. The full study is `research/codebases/small-and-adjacent.md` in the design record, sections 1 and 2.

## Architecture in brief

- **Pty and emulator:** one daemon per session owns the pty. libghostty-vt watches the output. `[study]`
- **Threads:** one `poll` loop. `[study]`
- **What a client gets:** a redraw made from the emulator, then raw output. `[study]`
- **Limit on drawing:** none needed, the bytes pass through. `[study]`
- **Protocol:** a small binary header. zmx has a version byte, Boo ignores unknown types. `[study]`
- **Input:** passed through as it is. `[study]`
- **Layout and persistence:** none.
- **Tests:** an integration program (Boo), shell tests on the real binary (zmx). `[study]`

## Worth taking

- **Killing a whole process tree.** List the descendants first, then signal each with a check of its start time. Read `src/reap.zig` in Boo when we look at programs that outlive the daemon. `[study]`
- **Attach in the right order:** resize our terminal, take the snapshot, resize the pty, and send SIGWINCH even if the size did not change, so Claude Code redraws. Read `src/loop.zig` in zmx from "Resize our terminal". `[src]`
- **Never replay synchronised output** (mode 2026) in a snapshot. Clients then wait for an end that does not come. Read `src/terminal.zig` in zmx. `[src]`

## What we already took

The idea behind `ph attach <pane>`, a queue with a limit per client, `ph wait`, and reading a pane's rendered screen from a command.

## What we do differently, and why

- **One daemon holds all panes,** because tabs, a status per tab and one key to the next waiting agent need them together.
- **We draw the panes.** That is why the bugs in [input](../concepts/input.md) and [drawing](../concepts/drawing.md) are ours to avoid.

## Fixed after users hit it

None of these has been followed up in phactory unless it says so.

1. **A client that stopped reading froze the daemon.** Writes are now queued with a cap. Ours are too. [Boo #85](https://github.com/coder/boo/issues/85) `[issue]`
2. **Killing a session left grandchildren running.** [Boo #97](https://github.com/coder/boo/issues/97) `[issue]`
3. **Programs saw the wrong light or dark theme.** [Boo #91](https://github.com/coder/boo/issues/91) `[issue]`
4. **The library's own log lines drawn into a pane.** Any library that writes to stdout or stderr can do this. [Boo #64](https://github.com/coder/boo/issues/64) `[issue]`
5. **Duplicate prompts after a resize.** zmx changed the prompt mark to fix a vanishing prompt, and that caused this one. The real cause was a missed SIGWINCH. [zmx #326](https://github.com/neurosnap/zmx/issues/326) `[issue]`
6. **The active line in the middle of the screen** after reattaching at another size. [zmx #31](https://github.com/neurosnap/zmx/issues/31) `[issue]`
7. **An idle daemon ignored SIGTERM, and an idle client ignored a resize,** until the next byte came. [zmx changelog, 0.6.0](https://github.com/neurosnap/zmx/blob/main/CHANGELOG.md) `[issue]`
8. **Long lines cut at the old width after a reattach,** because the snapshot lost which rows were wrapped. [zmx changelog, unreleased](https://github.com/neurosnap/zmx/blob/main/CHANGELOG.md) `[issue]`

## To revisit

- Items 5, 6 and 8 make a good test list for `ph attach <pane>`: attach, narrow, widen, attach again.
