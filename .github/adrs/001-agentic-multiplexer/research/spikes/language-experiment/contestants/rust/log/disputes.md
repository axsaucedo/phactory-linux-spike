# Disputes

## 1. termfuzz expects more lines than a small pane can show

The battery's termfuzz part fails two of four panes with findings like `pane h3 after reset shows "KNOWN 2\nKNOWN 3\nKNOWN 4\nKNOWN 5\nHOSTILE DONE"`. After its reset the hostile program prints six lines (`KNOWN 1` to `KNOWN 5`, then `HOSTILE DONE`). The two panes that fail are the ones below a vertical split, which end the run 4 or 5 rows tall, so `KNOWN 1` has scrolled into the scrollback. protocol.md section 4 says `text` is "the visible screen", which is what this daemon returns.

Reproduced by hand (2026-12-21, `ph do` against my daemon): four `phfake hostile` panes in a 2x2 split, window resized during the flood and left at 40x12. The panes are 20x5, 20x4, 19x5 and 19x4 and show `KNOWN 2`.. or `KNOWN 3`.. on screen, which is what any terminal of that size shows. At 120x40 all four show the full known screen.

My guess at why the Go core passes: its `screenText` formats the whole screen with the formatter's default range, which includes the scrollback (after the reset, that is just `KNOWN 1`). That is the accident; the protocol's rule is the visible screen. I did not change `text` to include history, since that would be tuning to the check rather than to the contract. Suggested fix for the check: compare against the last `h` lines of the known screen, or end the part at a window size where every pane has at least 6 rows.

## 2. f4a cannot see that the stalled client was closed

f4a fails every time at line 19 with `expected stuck.closed="true", got "false"`, while the same failure report shows `drops = 1` and `subs = 1` (only `late` left), `stuck.bytes = 0`, and the rest of the line holds (`late.last = 99999`, `late.closed = false`).

What I checked, 2026-12-21:

- `lsof` on the daemon and the runner 15 s into the workflow: the daemon holds no socket for the stalled client any more (only the listener and the three fds of `late`), and the runner's stalled socket shows its peer as `->(none)`. So the daemon did close it, at the kernel level.
- A small Go client (`tmp/goprobe` in my worktree, not committed) that subscribes, never reads, and floods 100,000 lines: after the drop, a one-byte write fails with `broken pipe`, but `recvfrom(MSG_PEEK|MSG_DONTWAIT)` returns 1 byte and a zero-length read returns `0, nil`. The client's receive buffer still holds the reply, the R frame and the first output frames, about 6 KB, and a close cannot be seen behind unread data without reading it.

So if the runner tells "closed" for a client that never reads by peeking or by a zero-length read, no daemon can pass this line, since protocol.md requires the reply and the R frame to be sent before any output. A write probe, or reading what is pending at check time, would see it. I could not confirm which method the runner uses, since its source is off limits. A private copy of f4a with only `stuck.closed=true` removed from line 19 passes, including the `back` stream's R frame with `END`.

## 3. f5c expects g to land below the oldest line

f5c floods 50 lines into a 100x10 pane, then `C-a [ g 0 v $ y` and expects the buffer to contain `line 000000` and not `line 000001`. protocol.md says `g` goes to "the oldest line kept in the scrollback". In this pane the oldest line kept is the shell's own line `$ flood 50`, with `line 000000` below it, and nothing has been dropped (the cap is 4 MiB). So the daemon copies `$ flood 50` and the check fails.

Checked against tmux 3.4 on 2026-12-21, on a private server (`tmux -L r5-rust-f5c -f /dev/null`, window 100x10, `phfake sh`, `flood 50`, then `copy-mode`, `history-top`, `start-of-line`, `begin-selection`, `end-of-line`, `copy-selection-and-cancel`, `show-buffer`): tmux's buffer is `$ flood 50` as well, and `capture-pane -S -` shows `$ flood 50` as the first history line. So the expectation matches neither the protocol nor tmux. Suggested fix: expect `buffer~="flood 50"`, or move down one line (`g j 0 v $ y`) to test `line 000000`.
