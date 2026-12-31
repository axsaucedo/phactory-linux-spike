# Round 1: what the spikes showed

2026-12-25. Seven spikes, each with its own report in `spikes/`. All of it was run by hand except where a report says "read" or "not run".

## In short

**ph can have plugins with about 570 lines, and an agent can write one from a single page.** A plugin is a folder with a short manifest and ordinary programs. A command, a key and a view are programs that ph starts. What stays on the screen comes from one program that stays connected, `ph feed`. I see no need for a second round before deciding.

## What held

- **Separate programs are enough.** herdr, tmux, `gh` and git carry a command, a key and a live popup in 7 to 57 lines without a library ([herdr](spikes/herdr.md), [tmux, gh, git](spikes/tmux-gh-git.md)).
- **ph is open for half of it today.** Commands, views, drawing and reported state work from outside. `worktree-tool` and `disk-usage` ran unchanged ([ph from outside](spikes/ph-outside.md)).
- **The missing half is small.** Nine patches, 573 added lines. The sidebar entry, rows without a pane, status text and events are one thing, a lasting connection ([patches](spikes/ph-patches.md)). I applied them to a fresh copy and built it.
- **Agents are not the hard part.** The desk research put them last. A program that reports its own name, state and resume command needs no adapter, in herdr and nearly so in ph. What stays compiled in is finding old sessions and logos.
- **A fresh agent can do it.** Three of three ([fresh agent](spikes/fresh-agent.md), [the page](plugin-page.md)).

## What broke elsewhere, and how ph stands

| Seen in | What happened | ph |
|---|---|---|
| herdr | 32 hanging commands block all plugins | Commands run in the caller's terminal, not in the daemon, so there is nothing to block |
| herdr, tmux | A popup that ignores ctrl+c locks the user in | `C-a x` closed all seven kinds tried. |
| tmux | 1 MB of output freezes the server; a plugin that hangs while loading leaves a blank screen | Floods and hangs did not slow ph. Nothing of a plugin runs at start |
| tmux | Removing a plugin leaves its key, hook and text behind | They are declared, or belong to a connection, and go with it |
| DuckDB | An upgrade loses all extensions; a build for one version is rightly refused by another | Plugins are not stored per version. Calls have names, so a new ph refuses one unknown call and not the plugin |
| Claude Code, herdr, DuckDB unsigned | A plugin changed after approval just runs | Approval comes with an install command |

## The three questions, with my recommendation

They are the owner's to decide in the ADR.

1. **The Agent Plugins format or ph's own? Ph's own.** One folder does install in both Claude Code and Codex, but neither runs or checks ph's part, so it brings ph no reach. The same folder can still hold an agent plugin beside `plugin.conf` ([agent plugins](spikes/agent-plugins.md)).
2. **How much trust checking at first? None, as long as ph has no install command.** Then a plugin is a folder that he or his own agent put there, and that agent could do as much without ph. Installing from git and approval by the hash of all files come later and together, never one without the other. The hash costs 8 to 63 ms at a start.
3. **Which plugins first? `worktree-tool` and `disk-usage`,** which need a manifest and no code. Then `detached`, for the meta-harness. ph's own views and `ph-view` stay where they are: `autos` showed that a view can move out, not that it should.

## What a first version could be

- **Pull request 1, about 210 lines:** `ph NAME` (01), its key (02), `--env` (08) and the mark that keeps a plugin from taking the focus (09). This alone makes his finished tools feel built in.
- **Pull request 2, about 330 lines:** `ph feed` with the entry (03), status text (05), events (06) and rows (04), and the name an agent reports (part of 07).
- **Left out:** `ph session` (rest of 07), an install command, an index, a promise about versions beyond "calls keep their meaning, new ones are added".

The patches show the size and are not to be merged. From 03 on they clash with today's `main`.

## The four shapes of the global session

Asked for by the phactory creation session, about `.github/adrs/002-global-session/research/round-2-reading.md`. This is reasoning from the spikes, not a run.

- **Shape 4, a small lead of our own, and shape 3, a harness of our own:** a plugin could carry both. Each is a program in a pane that reports its state and uses ph's commands, with a feed for its entry.
- **Shape 2, a configured Claude Code:** a plugin could start it with its folder and variables. ph knows Claude Code already, so little is left to add.
- **Shape 1, an ordinary session with a fixed place:** nothing for a plugin to carry.
- **What no plugin gives any of them:** a pane with a fixed place that comes back after a restart, and a key that returns to it instead of opening a new view.

## Still open, to decide in the ADR

- Who starts a feed, and what happens when it dies. Today a person does. A line `feed = COMMAND` in the manifest is the simplest way.
- Whether a row that he has opened should survive a restart.
- A command that prints the sidebar and the status line, so that an agent can check its own work.
- `log.jsonl` grows with each question a plugin asks: about 8 MB a day for one that asks every 2 seconds. It is in `TODO.md`.

## Not run by anyone

A real Ghostty window, a real agent's detached sessions as rows, the battery and the speed bench on the patched ph, installing from git and approval by hash in ph, publishing in any of the systems, `gh`'s own install (it needs a login), and Zellij (reading only, as decided).

## Slips

- Codex downloaded a catalogue of 112 MB by itself, outside the approved list. It is in `./tmp`.
- The first fresh agent went over 40 by Claude Code's own count (54).
