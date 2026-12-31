# Reopen what was open

A proposal of 2026-12-26. Nothing of it is built. After a kill from outside, panes can be opened again only by hand, with `ph new -n NAME -c DIR` and `claude --resume ID` for each, and that takes minutes.

## What he would type and see

```
$ ph reopen
Lost at 09:30, 12 panes. Not open now:
  lantern          ~/Programming/lantern    claude  "Voice rules"
  p1               ~/notes                  a shell
  another-project  ~/code/other             claude  "The index"
  ...
ph reopen --all opens them, ph reopen NAME... only some.
$ ph reopen --all
12 panes are back.
```

The words are an example. Panes that are open now stay as they are, and a session that is open in any pane is left out, so it can be typed twice.

## What ph already records

- **`layout.json.1` to `.5`**, since this branch: for each pane its tab, place, name, folder, program, agent session and the command that resumes it. This is all that a reopening needs.
- **`log.jsonl`**: the names of the panes in each tab after every request, and when each pane ended and how. No folders and no sessions.
- **The index** (`ph find`): each session's id, title and folder, and when it last changed. Not which were open, in which pane or tab, or under which name. So the index alone cannot answer "what was open", and the command should read the kept layouts.
- **`ph open ID`** already resumes one session of the index in a new tab.

## What it takes

About 80 to 120 lines of `src`, a guess from the code and not tried:

- The command: read the newest kept layout, take away what is open, print or ask for the rest. About 40 lines.
- `Core::restore` starts panes from a saved layout into an empty ph. The part that starts one pane (which program, which folder, the session's command) has to come out of it, so that both use it. Mostly moved lines.
- A request that puts them back into their tabs, or into new ones when the tab is gone. About 40 lines, and most of the risk: the tab may have been split in another way since.

If ph gets one document that says tabs, panes, folders and sessions and is applied in one call (the work on driving ph from a program), then this command is that document made from `layout.json.1`, and should not be built on its own.

## The simpler option

By hand, in `docs/guide.md`: `ph kill-server`, copy `layout.json.1` over `layout.json`, `ph`. It is there now and costs nothing. It is enough right after a start that lost panes. It is not enough when he has worked on since, because it ends every program that runs, and what was opened meanwhile is not in the copy.

**Recommendation:** leave it at that until the document above is decided, then build `ph reopen` on it.

## Restoring the larger layout by itself, at the start

Also asked for, and not built. The rule was: if the layout has far fewer panes than the newest kept one and the daemon did not end cleanly, restore the larger one.

- ph cannot tell panes that were lost from panes that he closed. Somebody closes many panes, the Mac stops, and at the next start the agents that they were done with are resumed.
- A limit on time makes that rarer, but nothing writes down when the daemon died, and a layout that does not change is not written.
- A kill from outside is covered without it: the layout is not saved for 10 s after a shell was ended by a signal.

A line instead of a guess would do: when ph starts after an end that was not clean and a kept layout has more panes, the status line says `12 panes fewer than at 09:30: ph reopen`. It belongs to the command above, about 15 lines.
