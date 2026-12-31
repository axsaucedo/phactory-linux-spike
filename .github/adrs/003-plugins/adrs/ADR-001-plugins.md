# ADR-001: plugins for ph

**Status:** decided by the owner on 2026-12-25, with every recommendation taken. The evidence is in `research/round-1-findings.md`.

## What a plugin is

**A folder `~/.ph/plugins/NAME/` with a file `plugin.conf` and ordinary programs in any language.** No library and nothing to register. The file says up to four things:

- **A command:** `ph NAME` runs a program in the caller's terminal.
- **A view:** a program that ph opens in a popup, a split or a tab, by a key after `C-a` or by `ph press`. A view in a tab opens once: if it is there already, the key goes to it.
- **A feed:** one program that stays connected, by `ph feed NAME`. It gives a line in the sidebar, rows for things that run without a pane, and a text in the status line. It hears what happens in ph.
- **A kind of file:** `opens = gltf glb scene` makes `ph view FILE` open those files with the plugin's view.

What stays on the screen belongs to the connection, so it cannot outlive its program. The one exception is rows: they turn to `unknown`, since what they stand for may still run.

## Decisions, each with my recommendation

1. **The format.** *ph's own `plugin.conf` (recommended, answered yes).* The format that Claude Code and Codex share brings ph nothing: neither runs or checks ph's part.
2. **Trust.** *None in the first version, and no install command (recommended, answered yes).* A plugin is a folder that he or his agent put there. Installing from git and approval by content come later, together.
3. **Who starts a feed.** *ph, by a line `feed = COMMAND`, when ph starts (recommended).* If it ends, the sidebar line says `ended`, and a minute later ph starts it once more, by the owner's word of 2026-12-26. After a second end it stays ended until `ph plugins restart NAME`. That way a broken plugin cannot loop. The other way, that a person starts each feed by hand, means that they are never running.
4. **What an author or agent can check.** *`ph plugins` (recommended)* lists each plugin with its key, whether its feed runs, what it shows at this moment, and what is wrong with its file. The fresh agents could not see the sidebar by any command.
   - **Its own test,** by a line `test = COMMAND` and `ph plugins test NAME` (his yes of 2026-12-26). A program and not a list of steps, against a ph of its own that nobody sees.
5. **A row that he has opened** *is saved like any pane and comes back after a restart (recommended).* A row that is not open comes back when its feed says it again.
6. **ph's own views** (overview, automations, settings) *stay built in (recommended).* A copy of one as a plugin worked, but nothing got better by it.

## Which project becomes what

**The engines are not plugins. They are what a plugin's view runs on.** That keeps them standalone, as both sessions want, and a plugin is then a few lines that name a command.

| Project | Becomes | Needs beyond a command, a key and a view |
|---|---|---|
| `worktree-tool` | Plugin `worktrees`: only a manifest | Its program `wtt` on the PATH |
| `disk-usage` | Plugin `disk`: only a manifest | Its program on the PATH |
| Detached agent sessions | Plugin `detached`: a feed with rows. A row opens the session and never answers a question | The feed. Its real source is the work of the meta-harness session; until that is there, it runs on made-up sessions |
| 3D renderer (`e3d`) | Plugin `models`: `ph view model.gltf` opens it | `opens`. Its session confirmed that `view FILE` stays; only the program's name is open |
| 2D engine (`e2d`) | Stays an engine. Its four projects (the always-on tab, disk explorer, session time line, build monitor) become plugins when they are built | Nothing that blocks. Its session confirmed it: the command is `e2d /path/app.js` or `e2d run PROGRAM`. It asked for the view that opens once, and for events with the same fields as `ph ls --json`; both are in |
| The ghost (`ph-mascot`), which floats over the panes and speaks when a session waits. On the list by the owner's word of 2026-12-26 | Plugin `mascot`, in its own repository: a feed, a command and a view, with a macOS window of its own | To do without that window: a layer over the panes, a click that counts as his, and the list of who waits as an event. Not decided. See `research/the-ghost-as-a-plugin.md` |
| `ph-view`, the Markdown reader | See decision 7 | `opens`, and the line, the colours and the file for notes |

7. **`ph-view`.** He asked for it as a plugin, and here I differ a little:
   - a. **It stays shipped with ph, and a plugin that says `opens = md` takes its place (recommended).** `ph view` hands it a line, colours and a file for notes, and reading Markdown should work without a plugin.
   - b. It becomes a plugin that comes with ph. One way for all kinds of file, but `plugin.conf` then needs words for the line, the colours and the notes, which only this reader uses.

## What the engines need from ph itself

These come from `engine-2d/PH-FEEDBACK.md` and from the answers of both engine sessions. They are for the phactory creation session to schedule, and nothing here waits for them.

| Need | Covered by plugins? | The case |
|---|---|---|
| State changes without the output of every pane | **Yes.** `ph feed` without a name only listens, and any number may | The map of agents asks `ph ls --json` once a second today |
| A word when nobody looks at a pane | **No.** The feed says which pane has the focus, not which are shown or whether he is away. engine-3d adds that it must reach any program in a pane, also one that does not know ph | Both engines draw for nobody. The 3D view stops after 10 minutes without a key for this reason alone. engine-2d wants "hidden" and "shown", since a pane can be seen without having the focus |
| A popup that can be zoomed, and that lives on when it is closed | No. A view that must live on takes a tab | A treemap wants the whole window, and a scan of a disk takes seconds to make again |
| Repeating the cells of a picture | No, this is drawing | 31 KB a picture at full size, about 5 with a repeat (worked out by engine-2d, not built) |
| One thing that floats over all panes, with a bubble, dragged by ph and never cut by the shader | No. Proposed as one more line of a feed, and not decided: `research/the-ghost-as-a-plugin.md` | The ghost, and nobody else so far |
| A drag that leaves the pane | No, this is input | Its release is lost or goes to another pane |

## What it changes on record

- `TODO.md`: "no plugin system" goes from the list of what we leave out.
- `adrs/client.md`: keys are still code, and a plugin may take one that is free. ph's own views are still not programs in panes, but a plugin's view is.
- `docs/protocol.md` gets the feed.

## What we give up

- A plugin runs with the rights of the person who put it there. It may take the focus or open a popup only after he has typed in its pane.
- A plugin cannot draw in ph's own frame. It gives words, and ph draws them.
- No list of plugins to browse, no updates, no versions.
