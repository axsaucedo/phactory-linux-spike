# Go contestant report

The Go daemon passes 23 of the 25 visible workflows. The two failures are f4a's last check (`stuck.closed`) and f5c (`g` lands on the prompt line). I believe both are problems in the workflows, not the daemon, and wrote them up with evidence in `log/disputes.md` (D1, D2). The five features took about 22 minutes of wall clock between them, plus 15 minutes for two robustness blocks and 2 for the scored upgrade drill. Not one build failed to compile in the whole run, `go vet` never found anything, and the race detector found no race in any run. Every bug I found came from a workflow, the battery, or reading the code against protocol.md. The upgrade from vt-1.0.2 to vt-1.1.0 cost no code change at all. On my own final full battery run (full scale, 10-minute soak) six of seven parts pass with no crash, hang or leak; the seventh, termfuzz, fails on two 5-row panes whose visible screen cannot hold the six lines the check expects (D4). My first full run also found a real deadlock that had been in the round 4 core all along (B19); it is fixed and the second run is the one reported here.

All numbers are **measured** on a Mac on 2026-12-21 unless labelled otherwise. Times are wall clock from `log/times.tsv`; every build and run is in `log/attempts.tsv`.

A caution about the times before anything else. They are short because the Go core already did most of what these features need: a layout tree, a save file, an emulator per pane, a stream path. Features 1 to 3 each landed on the first build and the first run. This says as much about the starting point as about Go. The Rust side starts from a smaller daemon and its phase 0 is not counted, which is the README's rule, but keep it in mind when you compare minutes.

## Per feature

| # | Feature | Minutes | Builds | Workflow runs to green | Result |
|---|---|---|---|---|---|
| 1 | How a program ends | 2.5 | 1 | 1 | f1a, f1b, f1c pass |
| 2 | Moving panes, reordering tabs | 0.8 | 1 | 1 | f2a, f2b, f2c pass |
| 3 | Scrollback capped in bytes | 1.1 | 1 | 1 | f3a, f3b pass |
| 4 | Per-pane streams with a byte budget | 12.0 | 5 (2 with debug prints) | not green: 6 runs, all failing only `stuck.closed` | f4b passes; f4a passes every check except `stuck.closed` (D1) |
| 5 | Copy mode | 5.4 | 4 | 2 implementations: the second (input hold) made f5b green, then 5 of 5 | f5a, f5b pass; f5c fails on D2 |
| R | Robustness block (baseline findings no feature touched) | 6.0 | 1 | 1 | quick battery: every part passes but termfuzz (D4) |
| R2 | Deadlock found by my first full battery run (B19) | 9 | 2 | 1 | full-scale inputfuzz passes |
| drill | vt-1.0.2 to vt-1.1.0 (scored half) | about 2 | 1 | 1 | same results as before the move |

The 12 core workflows passed in every run after every change, also against a `-race` build. After each feature I ran `go vet ./...` and the whole set against `go build -race` with `GORACE=log_path=...`; no race was ever reported. (I checked with a wrapper script that the runner passes `GORACE` through to the daemon, so a race would have been written to the log.)

For scale: the round 4 core I started from had 1,525 lines of daemon code in the six files I kept (cloc on core, host, input, keys, layout and proto in `research/spikes/verification/`), plus 1,366 lines of fake programs, an in-process test harness, unit tests and a log exporter, which I removed. The final daemon is 2,111 lines, so the five features and the robustness fixes added about 590 lines.

Feature 4 is where the time went. The stream code itself (stream.go, 115 lines) passed f4b and nearly all of f4a on the first build. The 12 minutes were spent proving to myself that the daemon really closes the stalled client: a debug build with timestamps (the drop happens 1.6 s into the second flood), `lsof` on the runner during the workflow (its stalled socket shows its peer gone), and a hand-written python client (it sees POLLHUP, EPIPE on write, and EOF after the 7,371 bytes in its buffer). I stopped there and wrote D1 instead of guessing at the runner's check.

Feature 5's copy logic was right on the first build (checked by hand, `tmp/man/copy.py`). f5b failed 5 of 5 because of something else: the runner types into a pane straight after `newtab`, before the program has switched its terminal to raw mode, so the pty echoes the text and the program echoes it again; the workflow's `expect A.text~="0123"` then matched the pty's echo and copy mode started too early. I fixed it in the daemon with a general rule (input to a new pane waits for its first output, at most a second). That is a real tmux annoyance for agents, not a test special case, but the referee should judge it: D3 explains it and says how to take it out.

## Bugs, by how they were found

Full entries with commits and minutes are in `log/bugs.md` (B1 to B18).

| How found | Count | Which |
|---|---|---|
| Compiler | 0 | No build failed to compile in the whole run, drill included. |
| `go vet` | 0 | |
| Race detector | 0 new | The baseline race (resize on a closed pty fd, B2) was fixed in feature 1 by design, before the detector could see it again. |
| Race detector (baseline run) | 1 | B2 resize on a closed pty fd |
| Workflow | 2 | B7 (input echoed twice, f5b), B4 (snapshot `text` was the whole scrollback, seen in a workflow failure's state dump) |
| Battery, baseline findings (confirmed by reading) | 10 | B1 hangup-ignoring programs survive, B5 stream leaks, B8 nil-pane crash, B9 trusted frame length, B10 half-sent requests held, B12 socket takeover, B13 silent save failure, B14 duplicate names, B15 unterminated paste, B18 unbounded ui-size |
| Battery, my own full run | 1 | B19 the whole daemon deadlocked when a lot of input went to a program that echoes |
| Reading the code against protocol.md | 4 | B3 fake programs in the daemon, B11 silent close on bad frames, B16 restore half-built on error, B17 SIGTERM (plus the decoder's unbounded partial-sequence buffer, folded into B15) |
| Disputed, not daemon bugs | 4 | D1 f4a `stuck.closed`, D2 f5c `g`, D3 the echo race (fixed anyway, see above), D4 termfuzz on 5-row panes |

The honest reading of that table: Go's tools caught nothing in my run, because nothing they check went wrong. The bugs that mattered were all about behaviour at the edges (what happens on garbage, on a full socket, on a dead peer, on a second daemon, on a program that stops reading), and only the battery and careful reading found those. The worst one, B19, is a lock-ordering deadlock that the race detector cannot see (no data race is involved) and that no visible workflow triggers: the whole daemon stopped answering after a big enough chunk of typing into a shell. It was in the round 4 core all along and survived its baseline battery at 1/10 scale. The race detector is still worth its run: the one real data race in the starting core was exactly its kind of bug.

## Battery, my own final run

Run with `./battery.sh --scale 1 --soak-seconds 600` on the final daemon (commit after B19), 2026-12-21, 12:27 to 12:41. Raw JSON was written to the worktree's `tmp/battery-final2.json` (not committed). The run before the B19 fix is in the last column for comparison.

| Part | Pass | Numbers | First full run (before B19) |
|---|---|---|---|
| soak, 22 panes, 600 s | yes | RSS 39 MB at the start, 107 MB peak, 95 MB at the end; fds 33 to 34; threads 57 to 59; worst `state` 21 ms; mean CPU 0.9 % | yes, worst `state` 16 ms |
| churn | yes | 1,000 create/close, 1,000 attach/detach, 200 split/resize storms: fds 12 to 12 in each, 1 child before and after, 0 zombies, 0 requests without reply; RSS 11 to 20 MB | yes |
| faults | yes | 50 of 50 half-sent requests cut; second daemon did not take the live socket; unwritable state survived and was reported; killed programs reaped, 0 zombies; stalled client cut off, worst `state` 11 ms meanwhile | yes |
| protofuzz, 20,000 requests | yes | 17,959 replies, 2,041 closed without a reply, 0 daemon deaths, 0 requests unanswered after 2 s, RSS 69 MB at the end, works after | yes |
| termfuzz | **no** | all 4 panes finished; 2 of 4 exact after reset; h3 and h4 show `KNOWN 2` to `HOSTILE DONE` (D4: they are 5 rows high) | same |
| inputfuzz, 5,000 chunks | yes | typing reaches the pane afterwards | **no**: an input request got no reply in 2 s and the daemon never answered again (B19) |
| restart, 50 kill -9 and restore | yes | 50 of 50 layouts back; hangup-ignoring programs 5 at the start and 5 at the end (none pile up) | yes |

Against the baseline (round 4 core): the crash on one request, the 4 GiB allocations, the 94 daemon deaths and the hang in protofuzz, the fd and program leaks in churn, the held half-requests, the socket takeover, the silent save failure and the 25 piled-up hangup-ignoring programs are all gone.

Two things to know when reading these numbers. Soak memory is about twice the baseline's (95 MB against 45 MB at the end): each pane now keeps 4 MiB of scrollback (the runner's `PH_SCROLLBACK_BYTES`) where the old core kept 10,000 lines, and 22 x 4 MiB is 88 MiB; the samples rise and fall rather than climb, so I read it as scrollback filling up to its cap, not a leak. And I cannot tell what the 2,041 "closed without a reply" fuzz requests were without the battery's source; protocol.md allows a close when no reply can be sent (a truncated frame, for example), and none of them hung or killed the daemon.

## The upgrade drill

Done on a branch (`r5/contest-go-drill`, merged back), exactly as section 6 says.

- **Before (unscored).** Pinned go-libghostty at `5bbe1d0` and the vt-1.0.2 prebuilt (checksum matched `SHA256SUMS`). It built on the first attempt with no change to the daemon and passed the same 23 of 25 workflows. 1.6 minutes.
- **Move (scored).** go-libghostty `cb560b3` and vt-1.1.0. Changed: 3 lines, all in build files (`build.sh` version and path, the `replace` line in `go.mod`). Daemon code changed: 0 lines. Compile errors: 0. Workflow failures after it compiled: none new (the same 23 of 25). `-race` and `go vet` clean. About 2 minutes, nearly all of it the build and the workflow run.
- **Is the new API reachable?** Yes. A throwaway program (`tmp/drillcheck`, not committed) called `ModifyOtherKeysState2`, `Mode(ModeWin32Input)` and `MouseShiftCapture` through the binding and got the right answers after feeding the matching escape sequences.
- **What could have broken silently:** nothing that I could see; I did not run the full battery on the drill branch separately because its source is identical to the final daemon's, whose battery run is above.

Why it was free: go-libghostty's four commits between the two pins only add things (Windows key data, an encoder option, a mode, two terminal-data getters, fewer allocations in the key path), and the daemon uses none of what changed shape. This is one step on one binding. It says the Go binding has been additive so far; it does not say it always will be.

## Lines of code by area

Counted with `cloc` on the final tree (code lines, no comments or blanks). There are no Go tests: I removed the round 4 in-process harness and its unit tests along with the fake programs (protocol.md says the daemon must not contain fake programs), and the referee's workflows and battery were the tests, as the owner's testing rule asks.

| Area | Files | Code lines |
|---|---|---|
| Protocol and streams | proto.go, stream.go | 308 |
| Core: requests, panes, status, snapshot, save and restore | core.go | 806 |
| Layout | layout.go | 197 |
| Input decoding and key encoding | input.go, keys.go | 404 |
| Pty and processes | host.go | 239 |
| Copy mode | copy.go | 157 |
| Tests | none | 0 |
| **Total** | | **2,111** |

The binding glue is spread rather than in one file: lines that call `ghostty.` are 56 in input.go, 36 in core.go, 23 each in copy.go and keys.go, and none in the other four files.

## cgo crossings and unsafe

The daemon has no `import "C"` of its own. Every crossing into C goes through go-libghostty, which makes one cgo call per method. The crossings, grouped by why:

- **One emulator per pane:** `NewTerminal` (with options for size, scrollback bytes, and three callbacks), `VTWrite` for every chunk of pane output, `Resize`, `Close`, `Mode` and `Title`. These are the hot path: one `VTWrite` per pty read, under the core lock.
- **Callbacks from C into Go during `VTWrite`:** write-to-pty (the emulator answering a program's query), program status (OSC 7501), title changed. They run under the core lock that `Feed` holds, which is safe only because they never take that lock again.
- **Reading the screen:** `NewFormatter` (plain or VT, with trim, unwrap and a selection) and `FormatString`/`Format` for the snapshot text, `read`, `redraw` and copy; `NewRenderState`, `Update` and the cursor getters for the cursor; the row and cell iterators for the redraw self-check (`state` with `a`=1).
- **Copy mode:** `GridRef` on a point, then `Cell`, `Wide` and `HasText`, to step over wide characters and find a row's last character; `Cols`, `TotalRows`, `ScrollbackRows`.
- **Input:** `NewKeyEvent`, `NewKeyEncoder` and their setters to re-encode a key for a pane's modes; `NewMouseEvent`/`NewMouseEncoder`; `PasteEncode`.

Every one of these objects must be closed by hand (`defer f.Close()` and so on), since the C side owns the memory. A missing `Close` is a leak no Go tool reports; I checked them by reading.

`unsafe` appears only in host.go, for three ioctls on the pty through `syscall.Syscall`: set the window size (TIOCSWINSZ), and grant, unlock and name the pty at open. Go's standard library has no pty support, so this is the price of not taking a dependency.

## Build and size

| What | Result |
|---|---|
| Clean build (fresh `GOCACHE`, go 1.26.0, cgo, linking the static libghostty-vt) | 15.6 s |
| Incremental build after a one-line edit to core.go | 2.4 s |
| Rebuild with no change | 0.4 s |
| Binary size | 10.4 MB (5.5 MB with `-ldflags="-s -w"`) |

The referee measures memory and keystroke latency; I did not, so as not to load the machine during the battery.

## What was hard in Go, and what Go made easy

**Easy.** The concurrency in feature 4, the part a multiplexer most often gets wrong, was short and boring to write in Go: one queue and one writer goroutine per client, `sync.Cond` to wake it, and closing the connection from any goroutine to unblock a write stuck on a full socket. That last property (a `Close` from elsewhere makes a blocked `Write` return) is exactly what a stalled client needs, and Go gives it for free. Process handling was also short: `exec.Cmd` with `Setsid`/`Setctty`, `Wait` for reaping, `WaitStatus` for the signal. A panic in one request turned into an error reply with one `recover`. Builds are fast and never failed.

**Hard, or at least easy to get wrong.** Nothing in Go stopped the original core from trusting a 4 GiB frame length, from holding a connection forever, from leaking a goroutine per vanished client, or from racing a resize against a close; all of those compiled and passed vet. Go's safety ends at memory safety, and the race detector only sees races that a run actually triggers. The C objects from the binding need manual `Close` calls and there is no tool to tell you about a missed one. The emulator callbacks run under whatever lock the Go caller holds, which is a deadlock waiting for the day someone adds a lock to a callback. And there is no pty package in the standard library, so the pty code is raw ioctl numbers behind `unsafe.Pointer`.

## What I would warn the owner about if phactory is built in Go

1. **Go will not catch the bugs that matter most for this tool.** All 18 bugs in bugs.md were behaviour at the edges, found by the battery, a workflow or reading; the compiler, vet and the race detector found none in my run. Keep the battery (and the hold-outs) as the real safety net, at full scale, and run it on every change that touches the socket, the streams or processes. The deadlock B19 only showed at full scale.
2. **The one-big-lock core is simple and fast enough** (worst `state` in the 10-minute soak was 16 ms, far under the 250 ms the workflows ask for), but nothing may block while holding it. B19 was exactly that: a pty write under the lock. Every C callback also runs inside it. Write the rule down where the code is: under the core lock, only memory work; every write to a pty or a socket goes through a queue with its own goroutine.
3. **Manual lifetimes at the C boundary.** Every formatter, render state, key event and grid ref must be closed. A missed `Close` is a slow leak that only the soak would show.
4. **Three of my four disputes are about the test kit, not the daemon** (D1, D2, D4), and D3 is a real-world race that tmux also has. The referee's rulings on those decide whether this daemon is 23 or 25 of 25.
5. **The binding upgrade was free this time** because go-libghostty only added things. That is one data point.
