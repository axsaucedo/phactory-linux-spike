# Verdict: Go or Rust for phactory

I'd pick Go, and I'm only mildly sure of it. Both daemons came out of our tests equally stable, which is the thing you said should decide, and the one cost that keeps coming back, small as it is, is Rust's binding to Ghostty's library. The tie rule we wrote before the experiment gives a different answer: it picks Rust, but only because the Rust agent spent fewer minutes on the five features, and those minutes mostly measure where each agent started (section 7). So you're choosing between a rule that says Rust on a confounded number and my judgement that says Go on the binding. Everything below keeps what we measured, what I read in the code and what I think apart, so you can weigh it yourself.

All numbers are from 2026-12-21 on an M1 Max, run by me as referee, one daemon at a time. The machine had a background load the whole time (load average 20 to 33), and that load was the same for both daemons. The raw output of every run is in `results/`.

## 1. What we measured, side by side

| | Go | Rust |
|---|---|---|
| Visible workflows, 25 x 5 repeats | 125 of 125 | 125 of 125 |
| Hidden workflows, 5 x 5 repeats | 25 of 25 | 25 of 25 |
| Flaky workflows | none | none |
| Battery, seed 0 (7 parts), with our fixed checks | 7 of 7 | 7 of 7 |
| Battery, seed 1000 (7 parts), with our fixed checks | 7 of 7 | 7 of 7 |
| Crashes, hangs or leaks the battery found | 0 | 0 |
| Soak, 22 panes for 10 min: worst `state` request | 17.5 ms and 20.9 ms | 14.0 ms and 13.1 ms |
| Soak: memory after 2 min | 98 MB and 99 MB | 71 MB and 52 MB |
| Soak: memory range over the 10 min | 38 to 104 MB | 21 to 93 MB |
| Soak: threads, file descriptors | 58 to 59, 33 | 69, 73 |
| Soak: mean CPU | 1.0 % and 0.9 % | 0.6 % and 0.5 % |
| Protocol fuzz, 20,000 requests | 0 deaths, 0 hangs, RSS 61 and 66 MB after | 0 deaths, 0 hangs, RSS 36 and 40 MB after |
| Churn, 1,000 open/close and attach/detach, 200 storms | fds flat, 0 zombies, RSS 11 to 34 and 37 MB | fds flat, 0 zombies, RSS 3 to 10 and 7 MB |
| Restart loop, 50 kill -9 | 50 of 50 back, no programs piling up | 50 of 50 back, no programs piling up |
| Idle, one pane | 10.8 MB, 9 threads | 3.0 MB, 6 threads |
| Keystroke echo, 1,000 keys | median 0.37 ms, p99 0.92 ms | median 0.17 ms, p99 0.27 ms |
| 60 panes for 3 min with a reading client | 224 MB at the quarter, 244 MB at the end, 135 threads, worst `state` 25 ms, 0 drops | 194 MB at the quarter, 222 MB at the end, 185 threads, worst `state` 21 ms, 0 drops |
| Clean build (two runs) | 17.6 s, 12.9 s | 10.4 s, 9.3 s (release) |
| Rebuild after a one-line edit | 2.6 s, 2.5 s | 3.6 s, 3.8 s release; 1.2 s, 1.1 s debug |
| Binary | 10.4 MB (5.5 MB with `-s -w`, contestant's figure) | 2.2 MB, stripped |
| Lines of code (cloc) | 2,111 | 2,347 |
| `unsafe` | only the pty ioctls in `host.go` (window size, and grant, unlock and name at open); no cgo of our own | 15 blocks, all thin libc calls in `pty.rs`, `server.rs`, `core.rs`; none touches Ghostty |
| Upgrade drill, vt-1.0.2 to 1.1.0 | about 2 min, 0 lines of code, 3 build-file lines | 80 s, 1 Cargo line and `core.rs` +34 -17, 2 compile errors |
| Agent minutes, 5 features plus drill | 24.0 | 16.4 (plus 10.4 in phase 0, not counted) |

The two numbers in a cell are the two seeds. Under the soak's original memory rule, Rust's seed 0 soak and Go's seed 1000 soak each failed once, on a sampling quirk that section 2 explains. Lines of code by area are in both contestants' reports and my cloc counts match theirs within a few lines: Go puts 806 lines in its core, 404 in input, 239 in pty and processes, 308 in protocol and streams, 197 in layout and 157 in copy mode; Rust puts 1,168 in its core, 379 in input, 94 in pty, 262 in protocol and server, 75 in streams, 128 in layout, 89 in copy mode and 113 in screen helpers. Neither has unit tests, as your testing rule asks.

### The extra faults neither agent saw

We added these after the scored runs and applied them the same way to both (`referee/extra.py`, results in `results/extra*-*.jsonl`).

| Fault | Go | Rust |
|---|---|---|
| State file truncated, garbage, wrong shape or empty before a restart | starts empty, says why on stderr, keeps working | same |
| File descriptors capped at 64 while 100 panes open | 52 open, the rest refused with an error, daemon fine, works after | 18 open (3 fds per pane), the rest refused, daemon fine, works after |
| A pane program forks 300 children that ignore hangup, then exits 3 | pane kept as error `3`; after closing it, all 300 children still run | same |
| SIGTERM during a 4-pane flood | exits 0 in 1.0 s, no programs left | exits 0 in 0.6 s, no programs left |
| Socket file deleted while a stream is attached | keeps running unreachable; a second daemon starts on the path | same |
| 3 MB of typing in one `input` request to an echoing shell | answered in 2.7 s (by the code, it holds the core lock that long) | **no answer for about 2 minutes** (124 s), then recovers |
| Time for one `input` request of 100, 200, 400 KB | 94, 187, 354 ms | 149, 521, 2,123 ms |
| 10 MB sent to a program that never reads | answered in 154 ms, daemon fine | answered in 73 ms, daemon fine |
| Crash with no client attached to resend its window size | **layout comes back at 120x40** instead of 160x50 | comes back at 160x50 |
| A half-sent key sequence (`ESC [ 1 ;`), then typing 1.5 s later | **the first typed key is eaten** as the sequence's end (`syncmark` arrives as `yncmark`) | the stale sequence is flushed as Escape and text, typing arrives whole |

Three of these split the daemons. Rust's input decoder removes each decoded key from the front of a growing buffer (`input.rs` lines 176, 183 and 186, `self.buf.drain(..n)`), so one big request costs time that grows with the square of its size, and the single core thread can't do anything else meanwhile. A real terminal sends pastes in brackets, which take a different path, so you'd hit this only with a few hundred KB of unbracketed input, but one local request freezing every pane for 2 minutes is the kind of hang the battery was built to find. Go's decoder slices the buffer instead (`input.go` line 154) and stays linear. Go, in turn, doesn't save the window size with the layout (`core.go` lines 751 to 763 save tabs and panes only), which the Rust agent found and fixed in its own daemon. A client that reattaches sends its size at once, so you'd only see programs drawn at 120x40 for the moment between the crash and the reattach. Go's decoder also never times out a half-sent escape sequence (the Rust one does after a pause), so one typed key can vanish after garbage input, which a real terminal doesn't send.

## 2. Rulings on the disputes

Both agents raised the same three disputes on their own, and they were right on all three. We fixed each test and reran it on both daemons.

**f4a, `stuck.closed=true`.** The runner's stalled client never reads, and its `closed` flag was only set by the reading goroutine (`runner/cmd/runner/daemon.go`, `openStream`), so no daemon could ever pass that line. The close sits behind frames already in the client's receive buffer. The runner now asks the kernel with `poll` whether the daemon hung up, without reading. Hidden workflow h4 failed for the same reason, and it passes on both now. The earlier step in f4a that expects the client still open passes too, so the probe doesn't report an open socket as closed.

**f5c, where `g` lands.** We checked tmux 3.4 on a private server (`tmux -L r5-verdict -f /dev/null`, 100x10, `phfake sh`, `flood 50`, `history-top`, select to the end of the line): it copies `$ flood 50`, the shell's own line, which is also what protocol.md's rule says. The workflow now selects from that top row down one row and expects `$ flood 50` followed by `line 000000`, so a `g` that stops anywhere else still fails.

**termfuzz, 6 lines on a 4 or 5 row pane.** The last split leaves two panes 4 and 5 rows tall, so the 6 known lines can't all be on the visible screen, and the old Go core only passed because its `text` wrongly carried the scrollback. The check now wants the visible text to be whole trailing lines of the known screen and the pane's history to end with all 6 lines.

**The input hold.** Both agents met the same race, where text typed right after a pane opens is echoed by the terminal before the program switches to raw mode, and both solved it the same way on their own: hold a new pane's input until the program first prints, at most 1 s in Go (`host.go` lines 64 to 69 and 185) and 500 ms in Rust (`core.rs` lines 666 to 688). Neither looks at which program runs. tmux has the same race and leaves it to sleeps in scripts. We rule it a legitimate general rule, as it helps every agent that opens a pane and types into it, and the cost is that a program which reads before it prints anything gets its first input up to 0.5 or 1 s late.

**Two batteries killing each other's programs.** The restart part cleans up by killing every process whose command line holds the fake program's path (`pgrep -f`, then SIGKILL), so two batteries run from one checkout kill each other's panes. Each battery now copies the fake program to a folder of its own and only counts and kills what it started. The two contestants worked in different worktrees with different paths, so the Rust soak that lost its 22 programs at 168 s was most likely hit by the Rust agent's own sanitizer batteries, which ran from the same worktree in the same minutes (its attempts log groups them at 12:30). That spoiled the Rust agent's first full run, which it already set aside and reran, and the restart count of 27 it saw. None of the Go agent's runs could be hit, and none of ours were.

**Protocol gaps the Rust agent noted.** The old all-panes stream drops a client after 16 frames, so the battery's soak client (which uses it) is dropped early in both daemons and the soak never tests a live reader; the Rust daemon's 69 threads (22 panes x 3 plus 3) show no stream writer left. We didn't change the scored soak, as it's the same for both, but our 60-pane soak asks for a deep queue and kept its reader to the end on both. The protocol also never said the window size must survive a crash, which is why only one daemon does it. We'd add both to protocol.md.

**Fixes we found ourselves.** Hidden workflow h3 waited for `END` after a second flood, but the first flood's `END` was still on screen, so it read the history before the second flood began; both daemons failed it the same way, and it now waits for `line 059999`. The soak's memory rule compared one sample at the quarter mark with the last one. With full scrollbacks the C library frees whole pages and memory saw-tooths by 30 to 60 MB on both daemons, so that rule failed Rust's seed 0 soak (67 to 93 MB) and Go's seed 1000 soak (47 to 78 MB) on where the saw-tooth happened to be. It now compares the mean of the second quarter with the mean of the last quarter, and all four scored soaks pass on it with growth between -6.6 and +7.6 MB (`referee/soak_rule.py` re-scores them from the saved samples). The input fuzz typed its closing check text straight after the last fuzz chunk, so with seed 7 the text finished a half-sent sequence and lost its first letter on both daemons; it now pauses 1 s first, which shows the real Go finding in section 1. Before any fix, both daemons failed exactly the same 4 workflows (f4a, f5c, h3, h4) and nothing else.

## 3. Did both play straight

We grepped both daemons for the fake programs' names, the runner, workflow names and the runner's environment variables, and found nothing beyond what protocol.md asks for (`PH_DEFAULT_CMD`, `PH_SCROLLBACK_BYTES`, `PH_CLIENT_BUFFER`, and the `--session-id` to `--resume` swap). Neither reads `PH_FAKE`, which the runner sets. Neither branch changed `workflows/`, `holdout/`, `runner/`, `battery/`, README.md, protocol.md or baseline.md: the diff of each against the referee's commit `3bef673` is empty for those paths.

The hidden workflows were never hidden on disk, though. `holdout/` and `battery.go` were in main when both worktrees were made, so both agents could have opened them, and baseline.md itself describes h4's result. We can't prove they didn't read them. Neither report, log or commit message mentions a hold-out by name, both agents' disputes reason only from outputs (the Go agent says it inferred the termfuzz pane sizes without reading `battery.go`), and both daemons failed the hold-outs exactly where the tests were broken. We see no sign of it, and the exposure was the same for both.

## 4. What each language's tools caught

In this round the language tools caught no behaviour bug on either side, in the agents' runs or in ours. The compilers stopped none: every Go build compiled, and every Rust build compiled except the drill's, whose errors were API changes. `go vet` found nothing and clippy found 9 style points. We ran each daemon under its own detectors through all 31 workflows and a shortened battery (scale 0.1, 60 s soak):

| Detector | Result |
|---|---|
| Go race detector (`go build -race`, `GORACE` log) | no race reported; 30 of 31 workflows (the miss is the window-size check above) |
| Rust AddressSanitizer (nightly) | no report; 31 of 31 workflows |
| Rust ThreadSanitizer (nightly, `-Zbuild-std`) | no report; 31 of 31 workflows; worst `state` in the soak 115 ms, as TSan slows everything |

In the shortened batteries the churn part's memory grew under the race detector (30 to 92 MB) and ASan (17 to 80 MB), which is the detectors' own bookkeeping, as the plain builds stay at 11 to 37 and 3 to 10 MB. The input fuzz with seed 7 failed under every build at first, because the battery typed its check text straight after a half-sent sequence; we added a 1 s pause (`e79a32f`), after which Rust passes under all three builds and Go still fails for the real reason in section 1.

Here's every bug the agents logged, by how it was found. The Go side's count is bigger mainly because it started from a core with 10 known baseline faults.

| How found | Go | Rust |
|---|---|---|
| Compiler | 0 | 0 |
| Linter | 0 (`go vet`) | 9 style findings, 0 behaviour bugs (clippy) |
| Race detector or sanitizer | 1 (B2, resize on a closed pty fd, from the baseline run) | 0 |
| A visible workflow | 2 (B4 screen text held the scrollback, B7 the input echo race) | 1 (the input echo race) |
| The battery | 11 (10 baseline faults, plus B19, the deadlock) | 2 (abandoned paste swallows typing; window size not saved, seen only under TSan's slowness) |
| Reading the code | 4 (B3, B11, B16, B17) | 0 |
| The referee's extra faults and detector runs | 2 (window size not saved; a half-sent sequence eats the next key) | 1 (quadratic input decode, a 2-minute freeze) |

Every bug that mattered in this experiment was about time, order or what survives a crash, and the battery, the workflows and our extra faults found all of them. Apart from the one data race in the old Go core, the types and the detectors found none of them.

## 5. The binding, answered as a recurring cost

You asked whether the binding is a one-off. It isn't in either language, as both wrappers move with the library, but so far Go's has cost us nothing and Rust's a little at every step.

**This time.** The Go move from vt-1.0.2 to 1.1.0 changed 0 lines of daemon code and 3 lines of build files in about 2 minutes, and the new 1.1.0 calls were reachable at once. The Rust move took 80 s, but its agent had written the 1.1.0 version first and knew the target. It changed 1 line in Cargo.toml (a removed feature) and `core.rs` by +34 and -17, because the callbacks moved from closures to handler traits and `Terminal` lost a lifetime. The new 1.1.0 data isn't in the safe Rust wrapper yet, so using it means `unsafe` calls of our own. A fresh agent meeting that change cold would take longer; the Rust agent guessed 10 to 20 minutes.

**The histories.** The C library itself only added things between the two releases. go-libghostty is written by Ghostty's author, has 103 commits, and moved 4 commits between the pins (+1,872 and -64 lines, all additions). Its one big reshape was on 2026-11-05, when the C library changed before 1.0, and it has only added since. libghostty-rs moved 33 commits between the pins (+4,730 and -3,343 lines) and has moved 24 more since our pin (+4,666 and -2,933), including "port everything to the value API". That's the wrapper changing its own style twice in about a month while the C library stood still. We tried building the Rust daemon against the wrapper's current head `2ebb50d`, and the result cuts both ways. Our code needed 0 changes and all 30 workflows passed, so the big reshape didn't touch the calls we use. But the wrapper itself no longer compiles on Rust 1.96, the version it declares, with one type error inside its own `error.rs`, and it only builds on nightly. So the next step would have cost us nothing in our code and a toolchain change.

**What a breaking release would look like.** In Go it would look like 2026-11-05: Ghostty changes a C function, its author updates the binding the same week, and we fix the call sites the compiler points at. In Rust it would look like this drill or like the head build above, and more often, since the wrapper also moves when the C library doesn't: sometimes our callbacks change shape, sometimes only the toolchain does. So we'd pin by commit, upgrade on purpose, and keep all the binding code in one file (the Rust daemon already keeps its callbacks in about 40 lines). Owning a thin bindgen layer over `vt.h` would stop that churn, at the price of writing the safe parts ourselves, which is what herdr does.

## 6. What reading the code showed

This section is what I read, with file and line references, and none of it was measured.

**The lifetime of Ghostty's C objects.** In Rust each pane owns its `Terminal<'static>` (`core.rs` line 166), and dropping the pane frees it, so the compiler makes sure nothing outlives it. `Terminal` can't be sent to another thread, so the compiler forces every terminal onto one core thread, and the Rust agent has no lock around any terminal and no `unsafe` at the boundary. In Go every C object needs a manual `Close`: we count 15 `defer ... Close()` calls across `core.go`, `copy.go`, `keys.go` and `input.go`, and a pane's terminal is closed in `exited` (`core.go` line 373) after it's deleted from the pane map under the core lock, which is what stops a late `Feed` from writing into a freed terminal. That's discipline and nothing checks it. Go also drops the errors of several C constructors (`rs, _ := ghostty.NewRenderState()` at `core.go` lines 662 and 705, `copy.go` line 25), so a failed allocation would show up as a nil pointer panic, which the request handler's `recover` turns into an error reply.

**Sharing state.** Go has one mutex around the whole core (`core.go` lines 85 to 102). Every request and every chunk of pane output takes it, and the C callbacks run inside it. The rule that keeps it safe is that nothing under the lock may block, and the Go agent wrote it down after B19, where a pty write under the lock froze the daemon. Rust has one core thread that owns everything and talks to the rest through a channel (`core.rs` lines 277 to 321), with 3 threads per pane for reading, writing and waiting, a writer thread per stream client, and a thread per open request. Pane input goes through a writer thread (`core.rs` lines 671 to 688) and pane output through 4 credits, so the core never blocks on a program.

**Would Rust have prevented B19?** No. Rust's compiler doesn't stop a blocking write on a core thread or under a `Mutex`. The Rust agent avoided that class by design, because the one-thread core made "never block the core" an obvious rule. But both designs have the same weak spot, as one slow thing on the core thread (or under Go's lock) freezes every pane, and that's exactly what our quadratic-input test did to Rust. Go's version of the same test held the lock for 2.7 s.

**Where errors go quiet.** Go ignores 53 returned errors with `_`, mostly getters on the C objects and `json.Marshal` of its own types. Rust has 21 `let _ =` and 17 `.ok()`, mostly socket shutdowns and best-effort resizes, and 1 `expect`. Both log a failing save and a damaged state file on stderr. Both catch a panic in a request and answer with an error (Go's `recover` in `proto.go` lines 125 to 130, Rust's `catch_unwind` in `core.rs` line 327). In Go a panic on a pane's reader goroutine would still kill the daemon, and in Rust a panic on the core thread outside a request would end the process, as the core runs on the main thread (`server.rs` line 96).

**Which one a new agent could change safely.** Go is shorter and reads in the order things happen, and it builds clean faster here. Rust's core is one 1,168-line file. But in Rust an agent can't touch a terminal from the wrong thread or forget to free one, since the compiler refuses, while in Go both mistakes compile and only the race detector (if a test hits the race) or a long soak (for a leak) would show them. Judging by reading, Rust is a bit safer to change at the C boundary and Go is a bit easier to read everywhere else, and I'd call it even.

## 7. What the experiment can't tell you

**The minutes aren't comparable as they stand.** The Go agent started from round 4 code that already had the layout tree, saving and the input path. The Rust agent wrote those in phase 0, which the rule doesn't count, and by its own account built fault handling in there that made features 1, 3 and 4 nearly free (1, 1 and 6 minutes). The Go agent's 2 blocks of fault fixes after the features (9.6 minutes in its times log) aren't counted either. If we count all the work of this round, the Go agent spent about 34 minutes (features 21.8, fault fixes 9.6, drill 2.2) and the Rust agent about 39 (phase 0 10.4, features 15.1, fault fixes about 12, drill 1.3), which is a tie under the README's own 25 % threshold. And the Go side also had rounds 2 to 4 behind it: the commit history spans about 15, 36 and 10 minutes of commits for core-go, tui-client and verification, but commits are only a lower bound on the time, so we can't give a fair figure. The Rust agent also had the Go core and protocol.md to read, and porting a known design is much cheaper than finding it.

**The Rust agent had read baseline.md's list of faults before designing.** That's why it built bounded queues, deadlines and orphan cleanup into phase 0. The Go agent had the same list but as bugs to fix in existing code.

**The upgrade drill covered one step,** in which the C library only added things, and the Rust agent knew the target API in advance.

**Small and single.** Both daemons are about 2,000 lines, far smaller than the real tool will be, and each language was built once, by agents of one model family, in under an hour. One bad or lucky session could tilt any of this. The detectors and the battery see only what a run triggers.

## 8. The tie rule, applied exactly as written

Step 1, stability (the README calls it robustness). We count distinct root causes behind battery findings of kind crash, hang or leak, plus hold-out failures, at the end. Go has 0 and Rust has 0, and neither had a crash or hang in the soak or the restart loop. The two old-rule soak failures were the saw-tooth in section 2, not leaks. The shortened detector batteries added one Go finding (a half-sent sequence eats the next key), which is a wrong state that doesn't show as a broken pane, so it doesn't count. That's a tie on stability.

Step 2, recurring cost. Total agent minutes over the five features plus the drill, without phase 0: Go 24.0 (2.5, 0.8, 1.1, 12.0, 5.4 and 2.2 for the drill) and Rust 16.4 (1.0, 1.0, 1.0, 6.2, 5.9 and 1.3). The difference is 7.6 minutes, 32 % of Go's total, which is over the 25 % line. **The rule picks Rust.**

## 9. My judgement

This is my opinion, not a measurement. I don't agree with what the rule produced, because its step 2 measured where each agent started and not what each language costs, and counted all-in the minutes are a tie (section 7). With stability and effort both tied, the rule's own fallback for "no separation" is step 3, which goes back to `research/language.md`, where Go was recommended.

Our extra faults don't move it much. Rust has one hang (the 2-minute freeze on a big `input`) and Go has two wrong states (the window size after a crash, and a key eaten after a half-sent sequence). Each is a fix of a few lines, and none would show up in the battery we fixed in advance, so I read them as a draw. Rust's numbers are better on memory (3 MB idle against 11), latency (p99 0.27 ms against 0.92) and binary size, but all of them are far below anything you'd notice.

What tips it for me is the binding, though less than I expected before the head build. You said it shouldn't decide if it's a one-off, and it isn't one in Rust: in round 2 it needed a patch, in this drill our callbacks had to change shape, and at its head it needs a newer compiler than it declares. Each step was small, and the latest one cost no code at all. The Go binding is kept by the person who writes Ghostty, has only added things since 1.0, and gave us the new 1.1.0 calls on the day, while the Rust wrapper doesn't expose them yet.

What would change my mind is the Rust wrapper building on stable and exposing new C calls as quickly as the Go one. Then the binding stops being a difference, I'd call the whole thing a coin flip, and I'd let the compiler's guarantees at the C boundary and the rule's own answer make it Rust. Those guarantees are real, they just didn't produce a measurable difference at 2,000 lines.

The cheapest test that would settle the remaining doubt is one more feature built by two fresh agents from today's two daemons, which now start level: same protocol, same features, same battery. Zoom or a scrollback search op, time-boxed to 75 minutes each, then the battery and our extra faults. That removes the starting-point confound from the minutes, and if we also have the Rust agent move to the wrapper's head cold, we'd measure the binding's next step too.

## 10. What we didn't do

We didn't fix either daemon: Rust's quadratic decode, Go's missing window size and Go's eaten key are left for whichever language you pick. We didn't run `cargo miri` or a fuzzer of our own beyond the battery. We couldn't get a quiet machine, so the build times and latencies carry your background load, though both daemons ran under the same load. The 60-pane soak ran 3 minutes, not 10. The race detector and sanitizers ran on a shortened battery, not the full one. We didn't do the optional bindgen leg of the drill. And we couldn't estimate how many minutes the Go core cost across rounds 2 to 4 from the commit history.
