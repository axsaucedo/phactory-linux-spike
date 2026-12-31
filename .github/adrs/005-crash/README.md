# ph goes on after a crash

The plan of 27 December 2026, to which the owner said yes, and what is built of it. The architecture is in [engine.md](../../../adrs/engine.md) and [agents.md](../../../adrs/agents.md).

**What it is for:** after ph, the terminal or the Mac has ended, every session is back in its own conversation, tab, level, model and hidden state, and each one that was in a turn goes on with its work.

## What ph does after an end

- **`ph restart` or an upgrade:** the windows stay and attach to the new ph by themselves.
- **The terminal app is quit:** ph stops as for a restart and starts itself again, with no window. `ph` typed in a new window shows it.
- **ph or the Mac ended in another way:** the next start of ph brings back the tabs, splits and names, and resumes each agent in its conversation. Other programs come back as a shell in their folder.

## The decisions

1. **Each session that was cut in a turn is told once by ph itself to go on,** four at a time and the phantom first. So it does not hang on the phantom being awake, and not all pay for their whole conversation in one second.
2. **A session that stands at any question 30 s after its resume is a row with a notification.** No message is typed into it before the question is answered, since the words would land in the dialog.
3. **The layout is forced to the disk about once a second, and the last good copy is kept.** The check: the layout cut to nothing, start, all panes back. A thread does it, so that typing never waits for the disk.
4. **The text to a session names the time at which ph stopped.** The file of who works is touched every 10 s while somebody does, since nobody can write a time down in a crash.
5. **When ph stops, its socket goes first.** What comes after that starts the next ph, which waits for the old one, so no request is answered as done and then lost.
6. **ph starts itself again when its terminal app is quit, and launchd does not hold it.** Under launchd macOS would ask again for each folder that the terminal is already allowed.

**The check:** `make crash` ends a ph with 22 fake agents again and again at random moments. After each round every pane is back with its conversation, level and model, each cut turn was told to go on exactly once and no other, nothing runs twice or is left over, and the layout can be read.
