# Disputes

## D1. f4a line 19: `stuck.closed=true` never becomes true, though the daemon has closed the stalled client

What the workflow says: after `say A flood 100000`, the stalled stream client `stuck` must be closed by the daemon (`stuck.closed=true drops>=1`).

What the daemon does (measured 2026-12-21, my feature 4 commit): when a pane stream's unsent bytes pass `PH_CLIENT_BUFFER`, it closes the connection and adds one to `drops`. In the runner's own f4a run, a debug print showed the drop at 11:47:58.342, 1.6 s after the two subscribes (pending 8,389,337 bytes, 8,152 frames queued), and the runner then waited the full 30 s and reported `stuck.closed=false`, `stuck.bytes=0`, `drops=1`, `subs=1` (only `late` left).

Evidence that the connection really is closed from the daemon's side:

- `lsof -p <runner pid> -a -U` at 8 s into f4a lists two unix sockets: the `late` stream (connected) and one whose peer is `->(none)`, the stalled client's socket with its peer gone.
- A hand-made stalled client (python, subscribe to a pane, never read, then `flood 150000`, socket `~/.r5-go-man.sock`) sees, after the drop: `poll()` returns POLLIN|POLLHUP, `send()` fails with EPIPE, and a non-blocking read returns the 7,371 bytes left in its receive buffer and then EOF. `lsof` on the daemon shows only its listening socket.

So any check that looks at the socket (poll, a write, lsof, or reading to the end) sees it closed. My reading is that the runner's `stall` client never looks at its connection at all, or looks only through a read it never makes, so `closed` cannot become true for any daemon. I did not read the runner's source (not allowed), so this is an inference from its outputs. I left the daemon as specified and did not try to game the check.

Everything else in f4a passes in the same run: `late` gets the R frame first, all 40,000 and then all 100,000 lines with no gaps within a flood, is never closed, and `responsive 250` holds.

## D2. f5c expects `g` to land on `line 000000`, but the oldest line kept is the prompt line above it

What the workflow says: in a 100x10 window (a 100x9 pane), `say A flood 50`, then `C-a [ g 0 v $ y` must copy a buffer containing `line 000000 xxxxxxxxxx` and not `line 000001`. protocol.md section 9: "`g` goes to the oldest line kept in the scrollback".

What the pane holds (measured with `read` and `history: true`, socket `~/.r5-go-man.sock`, a hand-run copy of f5c that waits 0.3 s after `newtab`): `$ flood 50`, then `line 000000` to `line 000049`, `END`, `$`. That is 53 rows and the scrollback cap is 4 MiB, so nothing has been dropped and the oldest line kept is `$ flood 50`. `g 0 v $ y` copies exactly that, as the spec says. For `line 000000` to be the oldest line, the prompt row above it would have to be gone, which no rule in protocol.md does. Under the runner, the result is the same: `got "$ flood 50"`.

(Before I added the input hold in D3, the runner run copied `flood 50`: the pty's own echo of the typed line, see D3.)

I believe the workflow's expectation is wrong, or `g` was meant to be something else (for example "the first line of the last command's output"). I kept `g` as specified.

## D3. Input sent to a pane before its program is ready is echoed by the pty (f5b, and any workflow that types right after `newtab`)

Not a dispute against the daemon contract but a note for the referee, because I changed behaviour to deal with it and you should judge whether that is fair.

The runner sends `say` straight after `newtab`. At that moment the pane's program has not started, so the pty is still in its default cooked mode and the kernel echoes the typed line; the program then switches to raw mode, reads the line and echoes it again. Measured: `newtab` then at once `send "flood 3\r"` gives a pane reading `flood 3`, `$ flood 3`, then the output. In f5b, `expect A.text~="0123"` then matched the kernel's echo `echo abcdefghijklmnopqrstuvwxyz0123` before the program had printed anything, `C-a [` entered copy mode at that early cursor, and the copy came out as `echo abcdefghijklmnopqrstuvwxyz0123` (5 of 5 runs).

tmux has the same race (`new-window` followed at once by `send-keys` is a known annoyance that people paper over with sleeps), and agents do exactly this all the time. So I added a general rule in `ptyProc`: input for a new pane is held until its program first prints something, or for at most one second, then delivered in one write. It applies to every program and every input path (`send`, `key`, `input`), and nothing in it looks at what the program is. With it, f5b passes 5 of 5. If the referee considers this tuning to the runner, it is one small function (`setReady` in host.go) to remove, and f5b would fail again for the reason above.

## D4. battery termfuzz: two hostile panes "after reset" show `KNOWN 2` to `HOSTILE DONE`

The quick battery after feature 4 reported panes h3 and h4 showing `KNOWN 2\nKNOWN 3\nKNOWN 4\nKNOWN 5\nHOSTILE DONE` instead of starting at `KNOWN 1`. The round 4 core passed this only because its `text` was the whole scrollback (bugs.md B4). The fake program prints six lines after its reset; if a pane is five rows high (the termfuzz panes are split and resized during the flood), the visible screen cannot show `KNOWN 1`, and protocol.md section 4 says `text` is the visible screen. Measured by hand afterwards (socket `~/.r5-go-man.sock`, four `phfake hostile N` panes split two by two, random window sizes, then a 40x14 window so the bottom panes are 5 rows high): the two 5-row panes show exactly `KNOWN 2` to `HOSTILE DONE` and the two 6-row panes show `KNOWN 1` to `HOSTILE DONE`; `read` with history shows all six lines in each; after growing the window to 120x40 all four show all six lines again (libghostty pulls the rows back out of the scrollback). The battery's pane sizes are an inference since I did not read battery.go, but the numbers match exactly. I think the check should read the pane with `read` and `history: true`, or keep the panes at least six rows high when it checks.
