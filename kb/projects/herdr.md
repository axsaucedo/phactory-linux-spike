# herdr

Last read: 2026-12-22, source of herdr at `fc0f99a` (2026-12-05) and herdr-core at `fae26f2` (2026-12-21), both changelogs, and the issues linked below. Tags such as `[src]` are explained in the [index](../index.md#how-sure-we-are).

## What it is and who it is for

The best-known "tmux for agents": a server, a terminal client with a sidebar of agents, and a command line that agents use. In October 2026 the team moved on to **herdr-core**, a headless daemon that draws nothing, with a desktop app on top. herdr-core is the closest relative of our daemon, and its changelog is the most useful single file on this page. Licence Apache-2.0. `[study]`

## Source

https://github.com/herdrdev/herdr and https://github.com/herdrdev/herdr-core. The full study is `research/codebases/herdr.md` in the design record.

## Architecture in brief

- **Pty and emulator:** the server owns both, with libghostty-vt built from vendored source. In herdr-core a separate small process, the holder, owns the ptys. `[src]`
- **Threads:** one main loop owns the state. One thread per pane reads, parses and writes. `[study]`
- **What a client gets:** changed rows of cells. The client draws the sidebar and tabs itself. `[study]`
- **Limit on drawing:** 16 ms, one clock for the whole server (`MIN_RENDER_INTERVAL` in `src/app/mod.rs`). `[src]`
- **Protocol:** length and bincode for the client, JSON lines for everyone else. `[study]`
- **Input:** Ghostty's encoder, from each pane's own modes. `[study]`
- **Layout:** a two-way split tree with ratios. `[src]`
- **Persistence:** a JSON file with rolling backups. Agents are resumed by session id. `[study]`
- **Tests:** Rust tests that start the real binary, and a second Ghostty terminal as the judge. `[study]`

## Worth taking

- **A process that only holds ptys.** It never parses, keeps the last 1 MB of each terminal, and restarts a crashed core. Read `crates/herdr-core/src/holder.rs` in herdr-core (532 lines). `[src]`
- **A daemon with its own identity on macOS.** Read `platform/macos_launchd.rs` and `platform/macos_bundle.rs` in herdr-core, then our [macOS page](../concepts/daemon-on-macos.md). `[src]`
- **Different waits for different half-read input:** 10 ms for a lone ESC, 150 ms while the mouse is on, 500 ms for a known sequence that has started. Read the constants at the top of `src/raw_input.rs`. `[src]`
- **Compressing the history of hidden panes.** 10 full panes went from 122 MB to 28 MB. Read `src/pane.rs`. `[study]`
- **A ledger for patches to Ghostty:** the reason, the check and when to remove it. Read `vendor/libghostty-vt.patches.md`. `[study]`
- **The rule for hot paths:** price any work per byte, times panes, times clients. Read `AGENTS.md`. `[study]`

## What we already took

An id for the pane in its environment, a `--skill` command, scrollback capped in bytes, agents resumed by session id, a daemon that redraws on attach instead of saving state, and dropping old frames for a slow client.

## Plugins

Run on 2026-12-25 with 0.9.3 and 0.9.5. `[run]`

- **A folder with `herdr-plugin.toml` and programs in any language.** It declares actions, panes and popups, events, link handlers and startup commands. No library: the command line is the interface. Install is from GitHub, with a preview.
- **A new agent needs no plugin.** A program in a pane reports its own name, state and resume command.
- **Weak around a bad plugin:** no time limit, so 32 hanging commands block every plugin's actions; a popup that ignores ctrl+c locks the user in; files changed after the install run unnoticed; a failure from a key shows nothing.
- **Closed to plugins:** views and entries in the sidebar (only a short text, placed by the user's settings), setting a key, and a command of their own on the command line.

## What we do differently, and why

- **We never read the screen to guess a state.** herdr has 22 rule files for that, and about 16 open issues say a blocked agent shows as idle or done. `[study]` herdr-core dropped it.
- **No evidence is shown as unknown, never as idle.**
- **One word per level:** session, tab, pane. Theirs has session, workspace, space and tab.
- **A prebuilt Ghostty library,** so building phactory needs no Zig.
- **The daemon draws everything.** They moved the sidebar and tabs into the client to save work with many clients. We have one.

## Fixed after users hit it

None of these has been followed up in phactory unless it says so.

1. **Panes lose the local network on macOS** once the terminal that started the server quits. Still open in herdr. herdr-core fixed it by becoming a signed app. [herdr #808](https://github.com/herdrdev/herdr/issues/808) `[issue]`
2. **Every pane got the environment of whatever started the daemon,** such as a Claude Code session's variables. A core now starts from the login environment. Ours starts from a short list since 2026-12-22, see [the daemon page](../concepts/daemon-on-macos.md). [herdr-core changelog, 0.1.23](https://github.com/herdrdev/herdr-core/blob/master/CHANGELOG.md) `[issue]` `[run]`
3. **Pieces of mouse reports typed into the pane** when a report arrives in two reads. Ours does this too. [herdr #3911](https://github.com/herdrdev/herdr/issues/3911) `[issue]` `[run]`
4. **Programs never hear that the terminal went light or dark.** Claude Code and Neovim pick a theme at start and keep the wrong one. Ours has the same gap. [herdr #4183](https://github.com/herdrdev/herdr/issues/4183) `[issue]`
5. **Torn frames when something else triggers a draw** in the middle of a synchronised update. Still open. Ours tears too. [herdr #2968](https://github.com/herdrdev/herdr/issues/2968) `[issue]` `[run]`
6. **Typing delayed by the drawing clock.** One 16 ms clock for all panes puts an echo at 16 to 19 ms. Still open. [herdr #1134](https://github.com/herdrdev/herdr/issues/1134) `[issue]`
7. **10 CPU cores with 20 mostly idle agents.** After the fix, 28 panes took about 11% of one core. [herdr #4506](https://github.com/herdrdev/herdr/issues/4506) `[issue]`
8. **"Too many open files" at about 85 terminals.** macOS gives a process 256 by default. We raise it since 2026-12-22. [herdr-core #110](https://github.com/herdrdev/herdr-core/issues/110) `[issue]`
9. **All terminals frozen while the daemon saves to disk.** We save on the core thread. It is fast on a healthy disk and untested on a slow or full one. [herdr-core changelog, 0.1.17 and 0.1.22](https://github.com/herdrdev/herdr-core/blob/master/CHANGELOG.md) `[issue]`
10. **A dead client that asked for 80x24** made the server reflow every pane for 11 minutes. [herdr #3519](https://github.com/herdrdev/herdr/issues/3519) `[issue]`
11. **The folded sidebar strip.** Marks cut off, numbers that repeat, and a request for a key that hides it completely. We draw no strip. [herdr #1072](https://github.com/herdrdev/herdr/issues/1072), [#1344](https://github.com/herdrdev/herdr/issues/1344), [#3458](https://github.com/herdrdev/herdr/issues/3458), [#4117](https://github.com/herdrdev/herdr/issues/4117) `[issue]`
12. **`◐` drawn too wide.** JetBrains Mono has no such character, so Ghostty borrows it from another font, and some fonts draw it wider than a cell. We use the same mark for working. [herdr #3458](https://github.com/herdrdev/herdr/issues/3458) `[issue]`

## To revisit

- **Agents working in the background.** A Claude pane whose subagents still run shows as finished ([herdr #5004](https://github.com/herdrdev/herdr/issues/5004), open). We show such a pane as waiting, and since 2026-12-25 the number of its subagents.
- How often does our daemon die? If it does, the holder is the design to copy.
- Read herdr-core's changelog again at each phase. It had six releases in November 2026 alone.
