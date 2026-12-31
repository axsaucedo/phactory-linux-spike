# The language experiment: Go or Rust for phactory

## In plain words

We are going to build the same five features twice, once in Go and once in Rust, each time by a coding agent. Then we attack both results the same way and see which one holds up better, and what each one cost to build.

You asked for this. You said the binding to Ghostty's library should not decide the language if it is a one-off cost, and that the stability and robustness of the tool should decide it instead. So the experiment measures three things:

1. **How robust the result is.** We run the same stress and fault tests against both daemons: 22 panes for ten minutes, thousands of opened and closed panes, killed programs, clients that stop reading, garbage on the socket, garbage from programs, and the daemon killed 50 times in a row. We count crashes, hangs, leaks and wrong states.
2. **What it costs an agent to add features and fix bugs.** Each agent logs every build and every test run, and every bug with how it was found: by the compiler, by a workflow, by the battery, or by reading the code. Then we can see where each language catches mistakes, and how many tries it takes to get to green.
3. **What the binding costs each time Ghostty's library moves.** Each agent upgrades its daemon from one library release to the next and records what had to change. This answers your question directly: is the binding a one-off, or does it keep costing?

**Why it is fair.** Both daemons are tested by the same runner, which talks to them only through the socket and looks at them only from outside, the way you would with `ps`. The programs running in the panes are the same small executables for both. The tests were written before either side starts, and some of them are hidden from the agents, so neither can tune its code to the tests. Go starts ahead, because its starting point already passes the twelve workflows we wrote in round 4. So the Rust agent first brings its round 2 daemon up to the same twelve, and we measure that cost separately and do not count it against Rust.

**What it cannot tell us.** It is one run per language, so luck matters: one bad agent session can tilt a result. The agents are all from one model family, so we learn what Go and Rust cost for these agents, not for every programmer. And the tool is small, a few thousand lines, so problems that only show at a hundred thousand lines will not show here. We say in advance what difference counts (section 7), so we do not argue about the result afterwards.

**How long it takes.** About a day of agent time per language, and the two can run side by side. The Rust port to the twelve workflows is boxed at 3 hours, each feature at 75 minutes, the upgrade drill at 60 minutes. Then the referee needs about an hour per daemon for the final measurements, the ten-minute soak included.

## 1. What is in this folder

| Path | What it is | Contestants may read |
|---|---|---|
| `README.md` | This page: rules and scorecard | yes |
| `protocol.md` | The exact contract a daemon must meet | yes |
| `workflows/core/` | The 12 round 4 workflows | yes |
| `workflows/features/` | 13 workflows for the five new features | yes |
| `holdout/` | Hidden workflows, run only by the referee | **no** |
| `battery/run.sh` | The robustness battery's entry point | yes, and run it |
| `runner/` | The referee's runner, battery parts and fake programs (Go, no cgo) | **only** `runner/build.sh` and `runner/cmd/phfake` (the fake programs, so you know what runs in your panes). Not `runner/cmd/runner/battery.go`. |
| `baseline.md` | What the Go starting point scores today | yes |

## 2. How to run the tests

```sh
runner/build.sh                     # builds runner/bin/runner and runner/bin/phfake
runner/bin/runner run --daemon-cmd '/abs/path/ph daemon {sock} {state} {log} {restore}' \
    --workflows workflows/core --workflows workflows/features
battery/run.sh --daemon-cmd '...' --soak-seconds 60 --scale 0.1     # a quick battery
```

The runner prints one line per workflow and then a JSON summary (passed, failed, and for each failure the step, what was expected, what was found, the state, and the daemon's stderr if it died). `PH_VERBOSE=1` prints the full failure with the steps before it. `--only name1,name2` runs some. The daemon command is any command that starts your daemon in the foreground; see protocol.md section 1 for the placeholders. Put `PH_RUNNER_TMP` somewhere in your worktree's `tmp/` if you run from elsewhere.

## 3. Starting points

**Go:** a copy of `research/spikes/verification/` (the core with `Core.Do`, the input re-encoder, layout, save and restore, built with `./build.sh build -o bin/ph .`). It passes the 12 core workflows through this runner today (measured, 60 of 60 runs over 5 repeats). Its battery results are in `baseline.md`: you start with those findings, and fixing them is part of your work, logged like any other bug.

**Rust:** a copy of `research/spikes/core-rust/` (the round 2 daemon, about 1,070 lines). It has none of the round 3 and 4 work: no daemon-side layout, no input re-encoder, no query or back-pressure fixes, a different wire format. **Phase 0** is to bring it to pass the same 12 core workflows through this runner, speaking protocol.md. Phase 0 is logged and timed like everything else but reported separately and not counted in the feature comparison. You may read the Go core to understand behaviour, but port it as Rust a Rust programmer would write it, not line by line.

Both: link the same prebuilt libghostty-vt 1.1.0 (`https://release.files.ghostty.org/libghostty-vt/1.1.0/ghostty-vt-1.1.0.xcframework.zip`, checksum against `SHA256SUMS` in the same folder). Go through `go-libghostty` pinned at commit `cb560b3`; Rust through `libghostty-rs` as a git dependency pinned to commit `6759524` ("update to vt-1.1.0"), linking the prebuilt through pkg-config or `GHOSTTY_DIR`, not the `vendored` feature. Why that Rust path is in section 6.

## 4. The five features, in this order

Each is specified in protocol.md section 9 and by its visible workflows. Build them in this order; do not start the next until the current one's visible workflows and the 12 core workflows pass, or its time box runs out.

| # | Feature | Visible workflows | What it exercises |
|---|---|---|---|
| 1 | **How a program ends.** Clean exit closes the pane; non-zero exit or a signal keeps it marked error with the reason; closing ends even a program that ignores SIGHUP; no zombies. | f1a, f1b, f1c | process lifecycles, signals, the OS boundary (unsafe or syscall code in both languages) |
| 2 | **Moving panes and reordering tabs**, saved and restored after a crash. | f2a, f2b, f2c | the layout tree, focus rules, persistence |
| 3 | **Scrollback capped in bytes** per pane, with a `read` request that returns the history, and memory bounded under a flood. | f3a, f3b | the C library boundary (scrollback config, formatting history), memory |
| 4 | **Per-pane client streams with a byte budget**: a redraw first, nothing lost under the budget, a stalled client dropped over it, the daemon responsive throughout. | f4a, f4b | concurrency and back-pressure, the part a multiplexer most often gets wrong |
| 5 | **Copy mode**: move, select, copy through the protocol, across wrapped lines and wide characters, into the scrollback. | f5a, f5b, f5c | the C library boundary again (selection, cell widths, wrap flags), the key path |

Why these five and not the others on the list. Crash and restore (d) and the terminal query rule (h) already exist in the Go core (workflows w07 and w11), so they would measure only the Rust port. Zoom (e) is a small layout change that adds little that feature 2 does not. A slow client (c) partly exists in Go, but only as "drop it"; feature 4 asks for the real thing, a budget with nothing lost under it, which the Go core gets wrong today (baseline.md). Between them the five touch every place where the two languages differ in practice: talking to the OS, talking to the C library, sharing state between threads, and keeping state on disk.

## 5. Rules for contestants

**Logging.** Keep two files in your worktree, committed with your work:

- `log/attempts.tsv`, one line per build attempt and per test run: `time (ISO 8601)`, `kind` (build, test, workflows, battery, lint, sanitizer), `command`, `outcome` (pass or fail), `feature` (0 to 5, or drill), and a short note. This is how attempts-to-green are counted, so do not skip failed attempts.
- `log/bugs.md`, one entry per bug you found: what it was, **how it was found** (compiler, linter, workflow, battery, sanitizer, or reading the code), the commit that fixed it, and minutes from finding to fix.

Commit eagerly, one logical change per commit, with a message saying what and why.

**Time boxes.** Phase 0 (Rust only): 3 hours. Each feature: 75 minutes. Upgrade drill: 60 minutes. When a box runs out, commit what you have, log what is missing, and move on; an unfinished feature is scored as such, not extended.

**You may:** read README.md, protocol.md, baseline.md, `workflows/`, `battery/run.sh`, `runner/cmd/phfake`; run the runner and the battery as often as you like; use your language's own tools (tests, linters, sanitizers, fuzzers); add your own tests in your own code.

**You may not:** read `holdout/` or the battery's source (`runner/cmd/runner/battery.go`); special-case the fake programs, the runner, or any workflow in your daemon (no checking for `phfake` in argv, no behaviour that only exists when a test is running); edit, weaken or skip a workflow. If you believe a workflow or protocol.md is wrong, write it in `log/disputes.md` with your reasoning and carry on as specified; the referee rules on it.

**Language tools to run and log.** Go: `go vet ./...` and the race detector on your own tests and on the daemon (`go build -race` and run the workflows against it). Rust: `cargo clippy -- -D warnings`; the address and thread sanitizers if they work on this machine (`RUSTFLAGS=-Zsanitizer=address cargo +nightly build`); `cargo miri` only for pure-Rust parts if practical. Every finding from these goes into bugs.md with "how found" set to the tool.

## 6. The binding upgrade drill

**What exists (measured 2026-12-21).** libghostty-vt has four prebuilt releases on `release.files.ghostty.org`: 1.0.0 (2026-11-06), 1.0.1 (11-11), 1.0.2 (11-24) and 1.1.0 (12-10); nothing newer. The four `vt-*` tags in the Ghostty repository match. Between 1.0.2 and 1.1.0 the public C headers changed only by addition: one struct and two functions for Windows key events, one encoder option, one mode, two terminal-data values (modifyOtherKeys state and mouse shift capture). Nothing was removed, renamed or renumbered; exported symbols went from 215 to 218. So the C library itself did not break anyone on this step. What can break is the community binding on top of it: go-libghostty had 4 commits between the two releases, libghostty-rs had 33, 19 of them in its safe wrapper, including a change of setters to `&mut self`.

That is itself the answer to part of your question: the recurring cost is not in the C API so far, it is in the wrappers. The drill measures exactly that.

**The drill.** Old: vt-1.0.2. New: vt-1.1.0. Both from the prebuilt xcframework, installed to a folder with a pkg-config file written by hand (the zip has none).

- Go: pin `go.mitchellh.com/libghostty` at `5bbe1d0` ("update libghostty", 2026-11-23, built for 1.0.2), point `PKG_CONFIG_PATH` at the 1.0.2 install, build and run all workflows: this is the "before". Then move to `cb560b3` and the 1.1.0 install, build, fix, rerun.
- Rust: `libghostty-vt` from libghostty-rs as a git dependency at `1f92d00` ("update to vt-1.0.2") with the 1.0.2 install, build and run all workflows. Then move to `6759524` ("update to vt-1.1.0") with the 1.1.0 install, build, fix, rerun.

To keep the comparison clean, the contestant does the drill on a copy of their finished daemon: check out a branch, pin the old versions and get it green (that part is logged but not scored, since the features were built on 1.1.0), then do the move to 1.1.0 and score that.

Record: wall-clock time; files and lines changed in your own code; compile errors (count and kind); workflow or battery failures after it compiled; anything that broke silently (compiled and passed the visible workflows but failed hold-outs or the battery, which the referee checks after); whether the new 1.1.0 API is reachable from your code.

**Why libghostty-rs and not our own bindgen wrapper for Rust.** A real project would start with the community crate: it links the same prebuilt library through pkg-config, it is actively maintained (15 commits in December, two maintainers), and it mirrors what Go does. The crates.io release (0.2.2, September) predates vt-1.0, so a git pin is the realistic way to use it. Our own bindgen over `vt.h`, as herdr does, only pays off once we must patch the C library; herdr's own history is the warning (its vendored Ghostty is 1,401 commits behind 1.1.0 with six local patches to carry). An optional third leg for Rust, if the box allows: regenerate a bindgen file over the 1.1.0 header and diff it, to measure that path too.

## 7. The scorecard

The referee takes these from each finished daemon, on the same machine, one daemon at a time:

| Measure | How |
|---|---|
| Visible workflows | `runner run` on core + features, 5 repeats |
| Hold-out workflows | `runner run --workflows holdout`, 5 repeats |
| Battery | `battery/run.sh`, full scale, 10-minute soak; every finding classified as crash, hang, leak or wrong state, and grouped by root cause |
| Language tools | the race detector or sanitizers run by the referee too |
| Agent cost | from the logs: minutes and attempts-to-green per feature, bugs by how found |
| Lines of code | by area (protocol, core, layout, input, pty and processes, binding glue, tests), with `tokei` or `scc` |
| Unsafe | every `unsafe` block (Rust) and every cgo call site and `unsafe` use (Go), counted and each justified in one line |
| Build | clean build time, incremental build after touching one core file, release binary size |
| Memory | idle resident memory with one pane; with 22 panes after 2 minutes of soak |
| Latency | keystroke echo: `input` of one key to the key appearing in a `phfake keys` pane, median and 99th percentile of 1,000 |
| Upgrade drill | time, changes, breakage, as in section 6 |

**How the result is read, decided now.**

1. **Robustness first.** Count distinct root causes behind battery findings of kind crash, hang or leak, plus hold-out failures, at the end. A difference of **2 or more** distinct root causes, or **any** crash or hang in the soak or restart loop on one side and none on the other, is meaningful: the more robust daemon wins. A difference of 0 or 1 is a tie on robustness. Wrong-state findings count only if they would show to you as a broken pane or a lost layout.
2. **On a robustness tie, the cheaper recurring cost wins**: total agent minutes over the five features plus the drill (not phase 0). A difference under 25 % is a tie.
3. **On a tie on both**, the experiment did not separate the languages and the choice goes back to the grounds in `research/language.md`, where Go was recommended.

## 8. What the runner could not make language-neutral

- The runner and battery are Go. They use no cgo and no Ghostty, and talk to the daemon only through the socket and `ps`/`lsof`, so this does not favour either side, but a Go bug in the runner would hit both equally.
- The fake programs speak to a real pty, so both sides depend on the same pty behaviour of macOS. That is the real world, not a bias.
- Some checks rest on what a daemon reports about itself: the screen text, pids, and the `redraw` self-check of the `reattach` step (the daemon replays its own redraw into a fresh emulator). A daemon could report wrongly and pass those; the rules forbid special-casing, and the referee reads the code at the end.
- Ghostty is the emulator on both sides, so "the screen is right" is judged by the same library on both sides. A bug in libghostty-vt is invisible to this experiment, as it should be.
- The in-process way of running workflows (round 4's way B, 0.1 s for twelve) is not language-neutral and is not used here. Each contestant may build their own in-process runner for speed; the scored runs always go through the socket.
