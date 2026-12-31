# ADR-003: Agents, attention and control

Status: **decided for phase 0** by the owner on 2026-12-21. Attention beyond the status mark is decided when phase 3 starts.

## Where status comes from

Claude Code and Codex report their own status through an escape sequence, OSC 7501, once the terminal answers their probe. The daemon answers the probe and keeps what they report. Nothing is installed in the owner's Claude or Codex settings, and the screen is never read to guess a state. When an agent's process exits, that overrides everything else.

The session id comes from launching the agent with an id we choose, from Claude Code's own session file when he starts it by hand, or for Codex from its command line or its newest session file in that folder.

## The states

One state per pane: working, blocked (with a kind and the agent's own message), done and not yet seen, idle, error, unknown. A tab shows the most urgent state inside it, in this order: blocked, error, done and not seen, working, unknown, idle. A program that is not a known agent shows no state at all. For an agent, no evidence means unknown, and unknown is never shown as idle.

## Notifications

Decided, built in phase 3. A small helper app of our own, signed with an Apple Development identity. A banner is sent when an agent is blocked or errors, and when it finishes only after at least 2 minutes of work. A blocked banner waits 6 seconds. No banner is sent for the pane he is looking at. The first week only logs what it would have sent.

## The control surface

`ph` talks to the daemon over its socket, and each command can print JSON. The first phase has the basics: list, attach, new, send, read, wait. A skill that teaches agents the commands ships from the start. A tool server is not planned.

## What one agent may do to another

An agent can see every pane's status. It can read and type only in its own pane and the panes it started. Anything else needs a grant from the owner, and even with a grant an agent never types into another pane's permission prompt. His own shell may do anything.

## Still open

Whether an inbox with answering in place is built. Whether hooks are ever installed for more detail. The full command set and the event stream. Each is decided when its phase starts.

## Decided but not built yet

Found on 2026-12-22 when the living architecture files were written from the code. The decisions above stand; the code does not do these yet.

- **The rule between agents stands in the skill.** The daemon records who sent a request.
- **An agent's exit is not always noticed.** A state ends when the shell prints its prompt mark or when the pane's own program exits. An agent that exits inside a shell with no prompt mark keeps its last reported state.

