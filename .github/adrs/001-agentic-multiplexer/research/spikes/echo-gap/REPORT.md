# What is left between our typing echo and tmux's

2026-12-23, Apple M1 Max (8 fast and 2 slow cores), macOS, tmux 3.4. Other workers were building and testing the whole time: the load average went from 8 to about 200, so everything was measured in short bursts with ph and tmux in turns. Gains are differences of medians with a 90% bootstrap interval.

## Verdict

1. We were missing one easy thing, and it is fixed on this branch (`84f7b83`, 15 added lines in `src/`). After each frame the core asked macOS at once what runs in the pane, and that held up the client's write of the same frame to its terminal, by about 0.1 ms for a third of all keys. It now asks 8 ms later. The median echo falls by 21 to 33 us in five of seven runs, by 91 with 22 panes, and by 8, which is within the noise, with every processor busy.
2. After it, a key takes 1.3 to 1.65 times as long as in tmux at the fast tenth and 1.4 to 1.7 times at the median.
3. The rest is our shape. A key wakes 6 threads or processes of ours and 1 of tmux's, and we make a whole frame where tmux writes one character. No other small change gave more than about 10 us.
4. The one change that closes most of the gap is letting the daemon read and write the client's terminal itself, as tmux does: 31 to 38 us more, or 43 to 64 with the core also reading the panes' ptys. That is a change of the engine, not a tweak.
5. With every processor busy, real-time scheduling for the threads on a key's way takes the median from about 360 to 220 to 245 us, below tmux's. It is about ten lines, but its risks are not tested, so it is not kept.

## How it was measured

- `echo.c` times a key as `make bench` does, for several builds and tmux, with the order drawn anew each round. `-t` reads the terminal in a thread of its own, as Ghostty does; `-r` types into a program that echoes by itself, as a shell or an agent does; `-b 21` opens 21 more tabs.
- `trace.c` is loaded into ph and tmux and notes the start and end of each system call and thread hand-off, so neither program is changed. `account.py` turns that into the table below, and `frame.py` does the same for the core's frame (with `patches/marks.patch`).
- `hops.c` times single hand-offs. `busy.sh 12` keeps 12 processes spinning, for "every processor busy".
- `build.sh` builds all of it into `./tmp`.

**A mistake worth knowing.** The first round of trials was wrong twice, and those numbers are thrown away. The trial build looked for its switches as substrings, so "part" (send only the changed part of a row) also switched on "rt" (real-time scheduling) and seemed to gain 50 us; a clean build of the same change gained nothing. And the builds took turns in a fixed order, which made the one after tmux look 10 to 25 us slower than itself. The switches are now compared whole, the order is random, and most runs have the same build in twice, which shows how large a gain has to be to mean anything.

## Where each microsecond goes

Medians of one run (one pane running `cat`, load 75). "p75" is the slowest quarter's edge. The tracing adds under 1 us a call. Steps are medians on their own, so they do not add up exactly. Keys whose calls overlapped in another order are left out (51 of 200 before the fix, 43 after, none for tmux).

| ph | before, p50 (p75) | after, p50 (p75) |
|---|---|---|
| **client wakes up** (the key was written to its terminal) | 39 (45) | 37 (46) |
| client reads the key and sends it | 12 (13) | 12 (14) |
| **connection thread wakes up** | 8 (9) | 8 (9) |
| it reads the frame (2 reads, 2 `setsockopt`) and tells the core | 13 (14) | 14 (15) |
| **core wakes up** | 3 (4) | 4 (5) |
| core decodes the key | 10 (10) | 9 (10) |
| core writes the key to the pane's pty | 20 (24) | 20 (23) |
| **pane's reader thread wakes up** | 8 (10) | 9 (11) |
| reader tells the core, **core wakes up** | 4 (8) | 5 (10) |
| core makes the frame | 40 (43) | 42 (45) |
| core sends the frame | 6 (7) | 6 (8) |
| **client wakes up** | 13 (27) | 7 (9) |
| client reads the frame and writes it to its terminal | 27 (**102**) | 19 (**23**) |
| terminal wakes up | 7 (9) | 6 (9) |
| the whole trip | 228 (316) | 207 (239) |

| tmux | p50 (p75) |
|---|---|
| **server wakes up** (the key was written to the terminal) | 39 (45) |
| server reads the key | 12 (12) |
| server decodes the key, one `select` | 23 (24) |
| server writes the key to the pane's pty | 15 (17) |
| server reads the echo (the `select` does not sleep: it is there already) | 5 (6) |
| server makes the drawing, one `select` | 8 (9) |
| server writes it to the terminal | 10 (12) |
| terminal wakes up | 7 (8) |
| the whole trip | 122 (134) |

About 45 us are the same in both: waking up the first process and the terminal at the end.

The core's frame, step by step (median of a traced build with marks, which cost a little themselves): reading the changed row from the library 7.5, tab bar and what each pane's box says 14.5, drawing the row into the grid 4, status line 2.5, comparing with the last frame and writing the bytes 7.5, framing it for the socket 3.5. The emulator itself takes 2.5.

## The differences, and what each costs

| We have, tmux has not | Costs |
|---|---|
| The client process on the way in: it wakes up in the server's place, then reads and sends, and the connection thread wakes up and reads two times | about 35 us |
| The core as a thread of its own, and the pane's reader thread | about 15 us in hops |
| A frame composed and compared whole, where tmux writes the character | about 35 us |
| The client on the way out: send, wake up, read, and 252 bytes to the terminal | about 20 us after the fix, 35 at the median and over 100 at p75 before |
| tmux spends more on | decoding the key and its `select` calls, about 15 us |

System calls on the way: 15 of ours, plus 2 semaphore signals and 3 waits, against 10 of tmux's. Wake-ups before the terminal's: 6 against 1.

Single hand-offs after 15 ms of quiet (`hops.c`, on the loaded machine, p10 / p50): a thread through a semaphore 11 / 40 us, a socket 20 / 32, a pipe 25 / 157, a key into a terminal 38 / 56. In the trip itself they are cheaper, because the processors have just been in use. A `poll` that finds something costs 4 to 5 us, and one that finds nothing 17 to 22.

## The ideas

Gain in us at the median, all but the fix itself measured on a build with the look-up switched off altogether, which stands for the fix. "Quiet" is `cat` in one pane, "raw" a program that echoes by itself, "22" is 22 panes, "busy" is 12 spinning processes. The same build against itself read -4, -4, -1, and -4 and -30 in the two busy runs, so anything under about 10 (quiet) or 35 (busy) is nothing. One quiet run is left out: the load changed under it and the same build read 34 (-12 to 70) against itself.

| Idea | Quiet | Raw | 22 | Busy | Lines | Kind |
|---|---|---|---|---|---|---|
| **Look processes up 8 ms after the frame** (kept) | 27 (8 to 46), 28, 21; 31 with 100 ms between keys | 33 (18 to 50) | 91 (32 to 148) | 8 (-8 to 29) | 15 | easy, done |
| Read a client's frame with one `read`, no `setsockopt`; keep the tab bar between frames | 3 (-13 to 16) | 11 (1 to 27) | 18 (10 to 30) | 5 (-21 to 38) | about 45 | easy, little gain |
| Send only the changed part of a row (49 bytes, not 252) | 2 (-10 to 17) | -9 (-27 to 8) | not measured | not measured | 12 | no gain |
| QoS class "user interactive" on every thread | not measured | not measured | 4 (-6 to 14) | 7 (-10 to 39) | 5 | no gain, as found before |
| Real-time scheduling on every thread of the way | 14 (0 to 25) | 18 (6 to 32) | 5 (-1 to 16) | **126 (106 to 152), 137** | 10 | easy to write, risky |
| Core reads the client's socket and the panes' ptys itself | 21 (7 to 34) | 14 (0 to 32) | 3 (-8 to 12) | 12 (-12 to 41) | about 110 | redesign |
| Daemon writes the drawing to the client's terminal | 19 (9 to 31) | 13 (1 to 28) | 14 (2 to 27) | 30 (8 to 59) | about 50 | medium |
| Daemon reads and writes the client's terminal | 36 (22 to 48) | 38 (26 to 55) | 31 (24 to 45) | 60 (36 to 94) | about 130 | redesign |
| The same, the core reads the ptys, the tab bar is kept | 58 (46 to 70) | 64 (50 to 79) | 43 (37 to 53) | 102 (75 to 134) | about 200 | redesign |
| tmux, for comparison | 67 (54 to 79) | 83 (71 to 98) | 41 (36 to 52) | 101 (85 to 129) | | |

Lines are those of the trial, without the handling of errors a real one needs.

Before the fix was found, the core reading only the client's socket was tried by itself: -6 (-19 to 6), nothing. A larger buffer, `writev` and socket options were not tried: a key and its frame are one small write each way already, `TCP_NODELAY` does not exist on a Unix socket, and buffer sizes matter only when they are full. The frame limiter was left alone: it compares one time, and the first change after a pause goes out at once already.

## What the fix changes

`Core::render` used to call `look_up` right after sending the frame. Now it notes a time 8 ms ahead (`Core::look_due`) and `Core::tick` does it then. The name of a program that comes to the front shows 8 ms later. A burst of output still causes at most one look-up per 8 ms.

We know that the look-up is the cause because switching it off took the slow writes away (p80 of the client's write from 87 to 21 us), and so did moving it. That macOS makes the two wait on the same lock is our reading of it; we did not look inside the kernel.

It passed `make lint`, `make test` (144 of 144), `make bench` (15 of 15) and the full `make battery` (7 of 7).

## What is a redesign

**The daemon at the client's terminal.** The trial opens the terminal by its path, so the daemon has a descriptor of its own that does not block, and nothing the shell uses changes. The client then only holds the terminal's settings and waits. What it takes for real:

- Detach and exit need an order: the daemon must have stopped writing before the client restores the terminal. Today the socket closing is that signal.
- When a client is killed, the shell is back at once, and the daemon must not type a last frame over its prompt.
- Clients that only have a socket (the tests, `ph attach <pane>`, a daemon that cannot open the terminal) keep the old way, so there are two.
- The slow-client workflows (`f4a`, `w10`, `w13`, `w14`) and the battery's stalled clients must also run against a terminal nobody reads.
- `docs/protocol.md` and the "clients only draw and forward" decision in `adrs/engine.md` change.

Our estimate is 200 to 300 lines with its workflows. The one-core-thread rule stays.

**A single loop for the core.** The trial replaces the wait on the channel with a `poll` over a wake-up pipe, the clients and every pane's pty; about 75 of its lines are in `core.rs`. It gains 3 to 21 us by itself, so it is not what closes the gap. A real one would:

- take away the reader threads and their credits, since the core would read only when it has time;
- need a rule for how much of one pane is read per turn, or a flood delays typing in another;
- need every pty drained before its program's exit is handled, or the last output is lost. Today the channel keeps that order;
- give up reading a flood in one thread while the core parses the last piece, which is part of why we print 200,000 lines nine times faster than tmux;
- have to use `poll`: tmux tells libevent not to use kqueue on macOS terminals. Its cost grows with the number of panes, which fits the gain being 3 us with 22 of them.

Writers, requests and the accept loop could stay threads. We would put it at 300 to 400 changed lines in the most delicate part of the engine, for less than a fifth of what is left.

**Real-time scheduling.** macOS gives it to any process that asks (`THREAD_TIME_CONSTRAINT_POLICY`); it is meant for sound. All threads need it for the whole gain: the client alone gave 35 (-15 to 64), the core alone 36 (-7 to 64), both 78 (41 to 106). The core also parses floods, and a real-time thread that computes for a long time can starve others or be set back by the kernel. We did not measure either.

## Recommendation

1. Merge the fix.
2. Leave the limit at 2 times tmux for now. The bench judged 1.51 with one pane and 1.34 with 22 in one run after the fix, but the fast tenth moves by about 0.1 between runs. After three quiet runs with that result, 1.75 would hold.
3. If the owner wants to be closer still, build the daemon at the client's terminal, first only for drawing, then for typing. That should hold 1.5 times with one pane, and about the same as tmux with 22.
4. Do not build the single loop for speed. Try real-time scheduling only if typing feels slow while the machine is full.

## Not measured

- The share of the kernel in each wake-up, and which lock the look-up and the write share: `dtrace` needs privileges we do not have.
- A quiet machine. The load was never below 8, and mostly 20 to 100.
- Ghostty itself. The terminal here is a program that reads its pty the way Ghostty does, and it does not draw.
