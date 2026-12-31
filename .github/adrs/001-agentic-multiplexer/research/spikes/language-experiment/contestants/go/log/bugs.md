# Bugs found by the Go contestant

One entry per bug: what it was, how it was found, the commit that fixed it, and minutes from finding to fix. "Baseline" means the bug was listed in baseline.md before I started (found by the referee's battery or race run); I still say how I confirmed it.

## Feature 1

**B1. Programs that ignore SIGHUP survive closing and daemon crashes** (baseline finding 7). Closing sent SIGHUP and closed the pty, nothing more; after a kill -9 restore the old copy kept running and a new one was started. How found: battery (baseline), confirmed by reading `ptyProc.Kill`. Fix: SIGKILL the group after 1 s; save the pid in the state file and on restore kill a stale program that still leads its own group with the same command. Commit 3eae4d3. Minutes: 2 (part of feature 1).

**B2. Data race: resize on a closed pty fd** (baseline finding 10). `ptyProc.Resize` did an ioctl on the master fd while the exit path could have closed it. How found: race detector (baseline), confirmed by reading. Fix: a per-process mutex and closed flag around the master fd. Commit 3eae4d3. Minutes: 1.

**B3. Fake programs built into the daemon; PH_DEFAULT_CMD ignored** (baseline accident). The daemon re-executed itself as `ph fake sh` for the default program, so `exit 3` in a default pane could never return 3. How found: reading the code against protocol.md section 1. Fix: removed fake.go and the in-process harness; default argv from PH_DEFAULT_CMD, then $SHELL. Commit 3eae4d3. Minutes: 2.

## Feature 3

**B4. The snapshot's `text` was the whole scrollback, not the visible screen.** The plain formatter covers the history too, so every `state` call formatted up to 10,000 rows per pane, and `text` did not match protocol.md ("the visible screen"). No core workflow caught it because they only use `~=` matches. How found: reading the runner's failure output for f5c in the first baseline run (A.text held 50 flood lines in a 9-row pane). Fix: `paneText` restricts the formatter to a selection over the active area unless history is asked for. Commit in feature 3. Minutes: 3.

## Feature 4

**B5. Stream clients leaked: a client that hung up kept its fd and goroutine until output flowed; a dropped client that stopped reading was never disconnected; the queue counted frames, so a client reading normally was dropped in a flood and lost output** (baseline finding 3). How found: battery and h4/f4a (baseline), confirmed by reading `serve` and `broadcast`. Fix: stream.go. Each client has a byte-counted queue written by its own goroutine; going over budget closes the connection (which also unblocks a write stuck on a full socket); a reader goroutine closes the client as soon as it hangs up. Commit in feature 4. Minutes: about 8 for the whole of feature 4.

**B6 (not a daemon bug, a dispute). f4a's `stuck.closed` stays false although the daemon closed the stalled client 1.6 s into the second flood.** How found: workflow f4a, then a debug print, `lsof` on the runner and a hand-made python client. See disputes.md D1. Minutes: about 6 spent before writing it up.

## Feature 5

**B7. Input to a new pane was echoed twice** (the pty's own echo before the program switched to raw mode, then the program's). How found: workflow f5b (5 of 5 failures), then a hand-made python client. Fix: hold a new pane's input until its first output or one second (host.go `setReady`), see disputes.md D3. Commit in feature 5. Minutes: about 8 from the first f5b failure to green.

No other bugs in feature 5: copy mode passed f5a and the copy logic of f5b on the first build. f5c fails on what I believe is a wrong expectation (disputes.md D2).

## Robustness block (after feature 5)

These are the baseline findings that no feature touched, fixed in one commit after feature 5 and timed separately in times.tsv (row R). All were found by the referee's battery (baseline.md) unless said otherwise; I confirmed each by reading the code and then by my own quick battery run (scale 0.1, soak 30 s), which went from 4 failing parts (faults, protofuzz, termfuzz; churn had already passed after feature 4) to 1 (termfuzz, disputed as D4).

**B8. Crash: `key` or `redraw` with no pane dereferenced nil** (baseline 1). Fix: ops that act on a pane resolve it once at the top of `do`, falling back to the focused pane and replying "no pane" when there is none; plus a recover in `serve` that logs the stack and replies an error. Minutes: 3.

**B9. Frame length trusted, up to 4 GiB allocated from a 9-byte header** (baseline 2). Protofuzz before the fix: 47 daemon deaths (7 on lengths near 4 GiB, 40 on truncated frames) and 48 watchdog kills above 3 GB. Fix: refuse lengths over 16 MiB with an error reply; read the payload through a LimitReader so memory grows only with bytes received. After: 0 deaths, RSS 22 MB at the end. Minutes: 3.

**B10. Half-sent requests held forever** (baseline 4). Fix: 5 s read deadline on the request. After: 50 of 50 cut. Minutes: 1.

**B11. Silent close on bad frames** (protocol.md section 2). Fix: error replies for a non-J frame, bad JSON, and a too-large frame. Found by reading protocol.md. Minutes: 1.

**B12. Second daemon took over a live socket** (baseline 6). Fix: dial the socket first and exit 1 if a daemon answers, before reading state or touching any program. Minutes: 2.

**B13. Unwritable state was silent** (baseline 8). Fix: log on stderr when saving starts failing and when it recovers. Minutes: 2.

**B14. Duplicate pane names** (baseline 5's likely cause of the storms leak). Churn's storms already came back clean after feature 1 (the SIGKILL follow-up and the race fix may have been the real cause; I did not isolate it). Names are now unique anyway: `newtab`/`split` with an existing name is refused. Found also by my own hand test, which made two panes named A. Minutes: 1.

**B15. Unterminated paste swallowed all later keys** (baseline 9), and a partial escape sequence could grow the decoder's buffer without bound (found by reading). Fix: a paste with no end for 2 s is closed by force; a partial sequence past 4 KiB is dropped. Minutes: 3.

**B16. Restore returned half-built state when one pane failed to start, and a damaged state file with a broken tree would have crashed `tabRects`** (found by reading). Fix: broken trees dropped, failed panes removed with their sibling taking the space, active pane and tab clamped. Minutes: 4.

**B17. SIGTERM did not exit 0 and left pane programs to the hangup alone** (protocol.md section 1, found by reading). Fix: SIGTERM ends every pane (SIGKILL after a second) and exits 0; Accept errors other than shutdown back off instead of exiting. Minutes: 2.

**B18. ui-size had no upper bound** (baseline 2, second half). Fix: above 1000 x 1000 refused. Minutes: 1.

## Robustness block 2 (after my first full battery run)

**B19. Deadlock: typing a lot into a program that echoes hung the whole daemon.** The `input` handler wrote to the pane's pty while holding the core lock. When a program echoes its input (any shell does), a big enough chunk fills the pty's output queue; the program then blocks writing its echo, stops reading input, the daemon's input write blocks, and the daemon's output reader for that pane waits forever for the core lock the input write holds. From then on no request is answered. Latent in the round 4 core too; its baseline input fuzz ran 500 chunks and did not hit it. How found: battery, full-scale inputfuzz (5,000 chunks): "an input request got no reply in 2 s" and "typing never reached the pane again". Confirmed with a hand test (`tmp/man/bigin.py`: 300,000 typed bytes into `phfake sh`): the old build timed out on that request and on every later `state`; the fixed build answered in 0.27 s and `state` at once. Fix: pane input goes into a per-pane queue (at most 8 MiB, beyond that new input is dropped) written by the pane's own goroutine, never under the core lock; the input hold from B7 became the same queue's "not ready yet" state. Also: SIGTERM now exits within 3 s even if the core were stuck. Minutes from finding to fix: about 9. After: inputfuzz at full scale passes (5,000 chunks, typing reaches the pane).
