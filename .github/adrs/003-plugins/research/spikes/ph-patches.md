# Spike 6: the smallest changes to ph

**The hypothesis holds for four of the nine changes, and more strongly than expected.** The sidebar entry, rows without a pane, status text and the event stream are one thing: a program that stays connected (`ph feed NAME`), sends lines of JSON and hears what happens. The connection costs 159 lines with its first use. Status text on top of it is 15, events 43, rows 106. The other five (command, key, agent, variables, mark) share nothing with it and little with each other. All nine are 573 added lines in `src/`, and 9 workflows.

**What changes a design: a row without a pane can be a pane.** It is a pane in no tab whose program has not begun. So `C-a N`, the status line, `ph ls`, `ph wait`, the palette and notifications take it with almost no code. The price is a small waiting shell per row.

Base commit: `36338f423ce9036e09ff28347ff784d0674b45cd`. The patches in `ph-patches/` apply there in order, checked on a fresh clone. Run on 2026-12-25 on a shared, busy machine, in a sandbox. "Read" marks what I only read.

| Patch | Lines added in `src/`, files | First version |
|---|---|---|
| `01-command`: `ph NAME`, `ph help` | 68, 2 | Yes. Nothing feels built in without it |
| `02-key`: one prefix key, opens the view | 70, 5 | Yes |
| `03-entry`: `ph feed`, entry with a count | 159, 9 | Yes, for the connection |
| `04-rows`: rows without a pane | 106, 9 | Second. The most useful for detached sessions, and the one with most to decide |
| `05-status-line` | 15, 2 | Yes |
| `06-events` | 43, 3 | Yes |
| `07-agent`: name and session | 43, 9 | The name yes (it is already in the report). `ph session` when a real agent needs it |
| `08-variables`: `--env`, kept over a restart | 43, 8 | Yes, also without plugins |
| `09-mark`: who asks is a plugin | 26, 7 | Yes, with 01 and 02 |

With the plugins of spike 5 unchanged but for one line `key = t`, and `ph-patches/feeders` (42 lines) for the four that had no place:

```
│ #  Projects                    ││
│ :  todo                      2 ││
│ ────────────────────────────── ││
│  › fix the cart ← shop le… now ││
│    question: which shop?       ││
 branch feat/cart                                              ▲ 1 blocked
```

`C-a t` opened `todo`. `C-a N` went to the row, which became tab 2 and said `attached to cart as /two`, so its `CLAUDE_CONFIG_DIR` arrived. The diary had `blocked cart question: which shop?`.

## The questions

**What does the author write?** The same `plugin.conf`, with `key`. For the sidebar and status line, one program that prints lines such as `{"op":"entry","text":"3"}` into `ph feed`.

**Install, update, pin, turn off, remove?** Install is a folder, remove is `rm`. There is no more than that. An approval by hash belongs in `Plugin::run` before the `exec` and in `Core::open_plugin`, the only two places that start a plugin. Hashing every file with SHA-256: all plugins of spike 5 (19 files, 0.02 MB) 8 ms, 28 MB in 39 files 18 to 35 ms, 49 MB 32 to 63 ms. Cheap enough for each start, but not in the core thread for a large folder.

**Drawing.** Unchanged: a pane or popup. In ph's own frame a plugin gives words only, without control characters, and ph draws them.

**Talking to the host.** `ph feed` for what lasts, commands for the rest. A new feed hears of each pane there is, with its state but not its question. What happened before it connected is lost.

**Another version.** Unknown keys in a manifest are ignored. An unknown op gets `a feed has no op "nonsense"` and the connection goes on.

**A bad plugin.** After `kill -9` its entry and text are gone, and its rows said `unknown` and `... is gone` after 26 and 74 ms. A second feeder of the same name is refused. When the first is gone, a new one has the rows back by their keys.

**What the author sees.** Each refused line is answered on the same connection. A key it did not get is in `ph help`: `no key: C-a s is ph's (split right)`.

**Is a name and a session id enough for a new agent?** No, one more thing: the command that goes back to the session, since that differs in each. The name needs no new request. OSC 7501 has `app` and `title`, and ph dropped both. With `ph session mine s-42 COMMAND` an unknown agent came back in its session after a crash. Not covered: a logo, the list of old sessions, and finding a session the agent does not tell.

## Rows: what is decided in the patch and may be wrong

- Nothing can be typed into a row before it is open: `cart is not open; ph focus cart opens it`.
- Rows are not saved, **also not one he has opened**: after a restart it is gone until the feeder says it again.
- Rows of a dead feeder stay and count towards the 100, until he closes them or the feeder is back.
- After a row is open, its state is still what the feeder said last, unless its program reports.
- **Children** are only words here ("2 children"). `main` now has `children` for each pane, a list of `{id, name, state, question, since}`. It fits as it is: a field `children` in the op `row`, put into the pane's own list, with `since` set by ph. The sidebar and `ph ls --json` would then show both alike. Read, not built.

## What ph should take

- `ph feed` as the one way in for anything that lasts. One connection, back-pressure from the core, all of it gone or `unknown` when it ends.
- A row as a pane that has not begun. The alternative, a list of rows beside the panes, needs a case in about ten functions (read).
- The mark, before any plugin can open a popup.

## What ph should avoid

- One request per feature with its own lifetime rules.
- Values in `--env` that are secrets.
- Reading `ph session` as an adapter. It is one command to type, no more.

**Open:** who starts a feeder. Here a person or a script does. A manifest line `feed = COMMAND` run by the daemon would be the next thing to decide, with what happens when it dies. Plugin keys are also not in `C-a ?`.

## Against `main` (`7f5903d0`)

01 and 02 apply cleanly in order. From 03 on they clash. All nine merged at once conflict in six source files: `core.rs`, `core/pane.rs`, `core/requests.rs`, `main.rs`, `rows.rs` and `vt.rs`, and in the generated `SKILL.md`. The largest is 07, since `main` now reads `title` too, for the children.

## Not run

- The full `make test`, `make battery` and `make bench`. But I ran 220 of the 269 workflows at once with the runner, which is closer to the full suite than the brief wanted. 219 passed. `d32-restart-old-and-path` fails in `tmp/ph-spike` with the unpatched binary too, so it depends on the length of the path. `j03-agent-quits` failed twice under load in earlier runs and passed each time when run again; I did not find out why.
- A real agent, a real detached session, `worktree-tool` with `--env`, a restart with `ph restart` (only a crash and restore), and a light terminal theme.
