# ADR-002: The engine

Status: **decided for phase 0** by the owner on 2026-12-21. We revisit it as we learn.

## The daemon

One background process owns every pane's program and its pty. Inside each pane it keeps the screen with Ghostty's emulator library, libghostty-vt, linked from a pinned prebuilt release. A client only draws and forwards input, so closing the window loses nothing.

The daemon is the only thing that answers a program's terminal queries. It handles the key bindings and re-encodes input for the focused pane according to what that pane's program asked for. Scrollback is capped in bytes per pane. A client that falls behind first has frames held back and gets one fresh frame when it catches up. Past a larger budget it is dropped, and gets a full redraw when it returns.

After a crash or a reboot the daemon restores the layout and the window size. Every pane comes back as a shell in its last folder, and each agent is resumed by its session id in that shell. Running commands, other programs and scrollback are not kept.

## The language and the binding

Rust, on a stable toolchain. The Go and Rust experiment found the two equally robust, so the choice rests on Rust's lighter runtime and on more existing code to learn from.

We talk to Ghostty's C library through our own thin binding: a safe layer of about 660 lines over generated declarations, covering only the calls we use. Nothing moves under us except the C library itself, which has only added things since 1.0. The community wrapper `libghostty-rs` works and is the fallback.

## The client

Our own client draws tabs and splits inside the owner's terminal, composing every tab. Ghostty is the first target and iTerm2 is kept working. "Attach to one pane" exists from the start, so the terminal's own tabs or a native window can be added later without changing the daemon.

## The look

We draw our own borders on all four sides of a pane and our own tab bar. The colours of the chrome are reserved so that a Ghostty shader can find them and add glow and motion on top, with text left crisp. Animation state lives in the daemon. The shader arrives in phase 1, animates on change and then rests, and the tool must look right without it.

## The protocol

Length-framed JSON over a Unix socket at a short fixed path. The layout lives in the daemon as data. The contract is `docs/protocol.md`.

## How we know it is right

Tests are multi-step workflows that check what the tool does and how its state changes across the steps. A workflow is a plain-text file that runs against the real program, with small fake programs standing in for agents and editors. Rules that must always hold are checked after every step.

There are no tests of one small component in isolation, unless one is needed to fix something in place as a design decision, and then the reason is written down. A set of workflows is hidden from the agents that build the tool. Before a change lands, the battery runs: a soak at 22 panes, thousands of open and close cycles, killed programs and clients, malformed requests, hostile program output and a restart loop. tmux is the reference wherever it can do the same thing.

The daemon writes down commands and state changes, never pane output, so a bug he hits can be exported as a workflow.

## Panes and the shell

The daemon sets a variable in each pane. A shell that attaches to tmux by itself needs one added condition, so that it does not in a pane.

## Where the code starts

From the Rust daemon of the language experiment with our own binding, `research/spikes/language-experiment/contestants/rust-own-binding/`. It passes the experiment's 30 workflows and its battery.

## Decided but not built yet

Found on 2026-12-22 when the living architecture files were written from the code.

- **Exporting a bug as a workflow.** The log of commands and state changes exists. The export does not.
- **Animation state in the daemon.** There is no animation and no shader yet, only the reserved colours.
- **The host field** that ADR-001 leaves as the hook for machines does not exist.

