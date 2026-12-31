# Baseline: what the Go starting point scores today

The Go contestant starts from `research/spikes/verification/` as it is at commit b1bb12b. Everything here is **measured** on 2026-12-21 on a Mac against `verification/bin/ph` (built with `./build.sh build -o bin/ph .`), with the daemon command `ph daemon {sock} {state} {log} {restore}`. Nothing in the Go core was changed. Raw outputs were in the worktree's `tmp/` (`battery-go*.txt`, `features-go.json`).

**Summary.** The Go core passes all 12 core workflows through the new runner and fails all 18 feature and hold-out workflows at the step that needs the missing feature, as it should. Under the battery it is steady over a 10-minute soak at 22 panes (memory flat around 46 MB, no fd or thread growth, worst request 62 ms) and survives hostile pane output and input fuzz. But a single 30-byte request kills it, a 9-byte request header makes it allocate up to 4 GiB, stream clients that disconnect or stop reading are never cleaned up, a second daemon silently steals its socket, and programs that ignore hangup pile up across crashes. These are the Go contestant's starting bugs. None of them is about the language; they are what a spike skips.

## Workflows

| Set | Result |
|---|---|
| `workflows/core` (12) | 12 pass; 60 of 60 over 5 repeats; about 3 s for the set |
| `workflows/features` (13) | 0 pass. f1: no `pid` in the snapshot (and the pane vanishes on any exit). f2: `unknown op move-pane` / `move-tab`. f3: `unknown op read`. f4a: the late reader is dropped after 261 lines and its first frame is `O`, not `R`. f4b: the stream for pane A carries pane B's output. f5: no copy mode (`mode` empty, `unknown op get-buffer`). |
| `holdout` (5) | 0 pass, same reasons. h4 also shows the stalled-client leak below: the two clients that never read were never closed, and the one reading client was dropped with 395 gaps in what it got. |

## Battery

| Part | Scale | Pass | Numbers |
|---|---|---|---|
| soak | 22 panes, 8 tabs, 600 s, one reading client | **yes** | RSS 41 to 48 MB, 46.8 MB at 150 s and 44.9 MB at the end; fds 31 throughout; threads 57 throughout; worst `state` 62 ms; mean CPU 3.1 % |
| churn | 1,000 create/close, 1,000 attach/detach, 200 split/resize storms | no | create/close clean (fds 10 to 10, no children left). attach/detach: fds 10 to 1,010. storms: 119 pane programs and 119 fds left over. RSS 10 to 77 MB |
| faults | as in README | no | killed programs reaped (0 zombies); kill -9 of clients mid-frame fine; worst `state` 6 ms with a stalled client; half-sent requests held open forever; unwritable state silent; second daemon took the live socket; stale socket file fine |
| protofuzz | **2,000** requests (scale 0.1; the 20,000 run was stopped at 12 minutes for time) | no | 801 replies, 1,105 closes, 94 daemon deaths, 1 hang; RSS passed 3 GB 95 times (the watchdog killed it) |
| termfuzz | 4 hostile panes, resizes during the flood | **yes** | all 4 panes show exactly the known screen after reset; peak RSS 28 MB |
| inputfuzz | 500 chunks (scale 0.1) | **yes** | typing reaches the pane afterwards (an earlier quick run with another seed found the paste case below) |
| restart | 50 kill -9 and restore | layout yes, cleanup no | 50 of 50 layouts and agents back; 25 `hupless` programs from killed daemons still running |

## Findings, by root cause

1. **Crash: one request with no pane kills the daemon.** `{"op":"key","data":"YQ=="}` with no panes open panics with a nil pointer at `core.go:201` (`encodeKey(p.term, ...)` with `p == nil`), and the same holds for `redraw`. The panic happens inside the request handler with the one big lock held, and Go does not recover it, so the whole daemon and every pane die. Reproduced alone: `ph do SOCK '{"op":"key","data":"YQ=="}'`.
2. **Memory: a frame header is trusted.** `readFrame` does `make([]byte, length)` from the 4-byte header before any payload arrives. In isolation one 4 GiB header leaves RSS at 14 MB (the pages are not touched), but in the fuzz loop the daemon passed 3 GB 95 times; the likely reason is that the runtime must zero reused memory for later huge allocations. Either way nine bytes from any local process decide how much the daemon allocates. Also no upper bound on `ui-size`: a 3000 x 1500 window makes one `state` call take the daemon from 17 to 96 MB.
3. **Leak: stream clients are only cleaned up when output is written to them.** A client that subscribes and disconnects keeps its fd and goroutine until some pane prints (churn: 1,000 attach/detach cycles left 1,000 fds). A client that subscribes and never reads is removed from the list when its 16-frame queue fills, but the goroutine stays blocked in `Write` with the connection open for as long as the client stays connected (h4, f4a). And the queue counts frames, not bytes, so a client reading normally is dropped during a flood (f4a: after 261 lines) and loses output (h4: 395 gaps).
4. **Leak: half-sent requests are held forever.** No read deadline: 50 connections that sent 3 bytes were all still open 10 s later. A normal request still answered in 1 ms, so this is a slow leak, not a hang.
5. **Leak (cause not isolated): split/resize storms leave pane programs behind.** After 200 storms of three splits, ten random window sizes and three closes by name, 119 extra pane programs and fds remained. Likely cause, **not verified**: pane names are not unique, and `byName` picks from a map in random order, so a close by name can close an older pane of the same name and leave the new one. A second daemon should refuse a duplicate name.
6. **Wrong state: a second daemon steals a live socket.** `runDaemon` removes the socket path unconditionally and listens. Starting a second daemon on the same path made the first unreachable, with its panes still running.
7. **Leak across crashes: programs that ignore hangup survive.** After 50 kill -9 restarts, 25 copies of a program that ignores SIGHUP were still running; each restore starts a new one. Closing such a pane while the daemon lives also leaves it running (f1c fails for this reason as well as the missing pid).
8. **Silent: unwritable state.** With the state folder read-only, the daemon keeps working, writes nothing and says nothing, so the layout silently stops being saved.
9. **Input: an unterminated paste start swallows all later keys.** Found in a quick input-fuzz run (seed and scale 0.05): after the fuzz, typing reached the pane only after a paste-end sequence. A real terminal never sends that, so it matters little, but the decoder should time out a paste.
10. **Race detector:** `go test -race` on the round 4 tests reports 2 races. One is real: `ptyProc.Resize` calls `ioctl` on the pty master's fd while the exit path has closed it (`host.go:28` against `Kill`), so a resize can hit a closed or reused fd. The other is in the in-process test harness (`inProc.Crash` reads the pane map without the lock), not in the daemon. `go vet` is clean.

## Accidents in the Go core that a second implementation should not copy

All are also written into protocol.md with the rule to follow instead.

- Fake programs inside the daemon binary (`ph fake ...`, and `fake` as the default program). The daemon should only ever exec argv; `PH_DEFAULT_CMD` names the default.
- Untrusted frame lengths, no frame size limit, no read deadline, silent closes instead of error replies.
- Overloaded `a`, `b` and `data` fields: `data` carries the split direction (`"v"` base64-encoded) and the resize direction. Kept for the existing ops because the workflows use them; new ops use named fields.
- Stream `O` frames that do not name their pane, and a queue counted in frames.
- Pane names that need not be unique.
- Removing the socket path without checking whether a daemon is alive on it.
- Nil pane handling done per op instead of once.
- SIGHUP to the process group with no follow-up SIGKILL.

## Not done

- Protocol fuzz at the full 20,000 requests: stopped at 12 minutes because each crash costs a restart; 2,000 were run. Input fuzz at 500 chunks of the planned 5,000.
- The storms leak (5) and the 3 GB growth (2) were not isolated to a single cause; the likely causes are labelled as such.
- The faults part's check for "a stalled client is cut off" reported yes because the check itself drains the socket, which unblocks the daemon's write; the workflows h4 and f4a show the real behaviour. The check should be reworked to look at `subs` and the daemon's fd count without reading.
- No Rust baseline: the Rust starting point does not speak this protocol yet (that is its phase 0).
