# Verification

Scope: `tests/workflows/`, `tools/runner/src/bin/runner`, `tools/runner/src/bin/phfake`, `tools/shadercheck.py`, the `test`, `test-quick`, `lint`, `battery`, `bench`, `bench-update`, `bench-drive`, `answers`, `answers-broken` and `shader-check` targets in `Makefile`, and the two unit tests, at the end of `src/vt.rs` and of `src/notify.rs`. `make skill-eval` (a model that has only the skill, `agents.md`) is a check of its own.

We know phactory works by driving the real `ph` binary the way the owner and his agents do and checking what it does and how its state changes across many steps, then by abusing it with the battery. The runner talks to the daemon only through its socket and looks at it only from outside. The reasoning is in ADR-002 ("How we know it is right") in the design record, and in its `research/spikes/verification.md`.

## Tests are workflows against the real binary

A test is a plain-text `.wf` file in `tests/workflows/`: a list of steps (open a tab, split, type keys, let a fake agent say something, crash the daemon, restart it) and `expect` lines on the daemon's state snapshot, flattened into `pane.key=value` pairs. The step language is listed at the top of `tools/runner/src/bin/runner/wf.rs`. An `expect` waits up to five seconds for the state to match (`expect@N` waits N), so workflows do not sleep. For a timer of ph's own (a notification, lights that rest, the power) a step `advance MS` sends the daemon's clock ahead (`src/clock.rs`, the request `advance`): everything due in that time happens at once, each at its time, and the runner goes on when every window has what came of it. What an `advance` took is taken from the patience of the `expect@N` after it, down to five seconds. `sleep` is left for what another program times. A check ends as soon as it holds, so the patience costs a passing workflow nothing; it was two seconds, too little on a machine with five programs waiting for each processor. How fast a thing happens is the bench's to judge. A `ref:` line names what the expected behaviour is checked against: `own` for our own rules, `tmux` where tmux does the same thing. `make test-all` builds `ph` and the tools and runs every workflow, plus the two unit tests, and writes a JSON summary to `tmp/test.json`; `make test` is the same without what passed before (below).

Why: a multi-step workflow catches the bugs that live between features (a restart after a move, a paste after a resize), and it cannot be written against internals that change.

## The suite runs several workflows at once

`make test-quick` plays a ph that is built without optimisation (`[profile.dev]`, `build-quick`): it is there 3 to 4 s after a change, where the finished one takes about 40. What only the optimised program would do wrong is seen by `make test-all`, which plays the finished one, and only that is installed.

`make test-all` runs every workflow, 10 at a time (`JOBS` in the `Makefile`), in half a minute on a calm Mac and in about two on a busy one; one after the other, waiting for ph's timers, they took 10 to 11. The longest go first, by the times that the last run left in `tmp/test.json`, so that a run does not end on one of them alone. `make test-quick ONLY=q` runs only those whose names start with `q` (`ONLY=q,p0` for more). An `ONLY` that fits none is an error. Each workflow runs in a runner process of its own (`runner one`, started by `run_workflows` in `main.rs`), so it has its own `~/.ph-run-<pid>`, its own tmux to compare with, and its own clients. A workflow whose pane signals a client (`d19`, `d24`, `w13`) reads its pid from the file `T.pid`, which the runner writes beside the state.

`tmp/test.json` says of each workflow how long it took, its processor time, how much of it went to which part of the runner, and which steps took a quarter of a second and more.

A suite, battery or bench that begins with more than 2 programs for each processor says so in its last line, since its times then say little. It neither waits nor refuses.

Why: a workflow used to wait for most of its time, so more at once was the way to be faster, up to 16. Now a run needs every processor from its first second to its last: 100 s of processor time are our programs, and nearly as much again goes to starting some 10,000 of them, which macOS looks at one by one. So one for each processor is as fast as 28, which only makes programs late. Under 15 to 20 s the suite cannot go on 10 processors without starting fewer programs. Threads in one runner were the smaller change, but then workflows share the things above, and a pty or socket of one leaks into programs that another starts at that moment.

A workflow that fails only when others run beside it has found something: two that share what they should not, or an order of events that was luck. Find which. Never raise its patience for it.

An `expect` waits at least 15 s, also as `expect@5`, so that a red run is not the load's fault. Nothing goes unseen by that: one that needed longer than its own number passes, and the end of the run names it, as in `late: at02 line 29, 7.2 s for 5`. On a calm Mac that list is empty, and a line in it there is looked into like a failure. Where the number is what ph promises, or where a longer wait would let a wrong ph pass, the step is `within@2` and fails after its 2 s: ph answers while a feed floods it (`pl16`) or while the index is held (`n07`, `n08`), and a light is at rest sooner than it would be by itself (`l32`, `l41`).

What made single workflows fail once in a while, and how each is written now: an `advance` right after a `say` can overtake the answer of the program, so the state it brings is waited for first (`a15`). Something that is there for a moment cannot be waited for, only what it leaves behind: a line in the log or in a file (`q10`, `a11`). An age to the minute holds on a busy Mac, since `advance` moves the daemon's clock by exactly its time, and what the step itself takes counts as a part of it (`wl01`: 80 s for its hours had made each age a minute more), and a long one goes in jumps of 10 minutes but for its last 10 s, since the daemon runs what is due in between by itself. What a timer of ph does by itself is brought about with `advance` where nothing else happens, or it lands between any two later steps (`a09`). A limit on speed is a count or a comparison with the same work done a moment ago on the same machine, never seconds, since macOS gives a program of low priority a fraction of the processor and makes its sleeps ten times as long (`l32`, `w14`). Longer patience is only for work of a known size, like 34 MB of pictures or three programs started one after the other, and then in parts where it can be (`g03`, `u03`).

## What passed before and is unchanged is not run again

`make test` leaves out a workflow that passed with this very ph, and says how many it left out. `tmp/passed.txt` has a line for each that passed: the checksum of its text, of everything it runs with (`INPUTS` in the `Makefile`: ph, the runner, the fakes, the helper, md-editor, the `Makefile`, tmux and fzf) and the build of macOS. Any change to ph is another checksum, so all of them run; a change to one workflow runs that one. A workflow that fails is taken out, and nothing is kept of a run during which one of those files changed. The binding's tests run beside the workflows, left out by the same rule, over their sources.

`make test-all` asks nobody what passed before and runs everything. It is the check before a merge.

Why: he waits for the tests many times a day, and most of those times little has changed. The rule knows only contents and never guesses which tests a change touches. What it can hide is a workflow that passes only most of the time: it is run once for a build and not again. That is why a merge needs `make test-all`.

## While one works: the workflows that a change touches

`make fast` (`tools/fast`) builds ph without optimizing, chooses workflows by itself and plays them. After a real change of one line it is about 3 s of compiling, half a second of choosing and 2 to 3 s for some 6 workflows. It plays two waves: first those that took up to 4 s in the whole run, with their answer, then the slower ones. After 5 s the first wave says for whom it still waits.

**One program that forks itself.** ph, `phfake` and the runner are one program there. macOS looks at each program that is started, which takes 20 to 130 ms on a busy Mac, and a run of all starts some 10,000; a fork takes 2 ms. So where Rust would start one of the three, the child becomes it after the fork: a process of its own as before, with its own pid, terminal, signals and environment. The workflows and the runner are the same. ph has one seam for it, behind the feature `forks`, which the ph that people get does not have: macOS does not know whom such a process stands for, so each writes it down and ph looks there. A program under a name that is not surely one of the three is not started, and the run is red: two workflows had passed with a stand-in in the place of ph. Those that ask macOS itself what runs are really started, by name (`start_one`).

**The choice** (`tools/fast/choose.py`) comes from `make fast-map`: all workflows with a ph whose compiler has marked each line (`-C instrument-coverage`), one file of counts for each workflow, which all its processes write into, also those that are killed. A change is compared with the sources as they were when that run began, so what is edited while it runs counts as changed. Each changed line gets one workflow at least, then come those that run the fewest other lines, up to 30. Where more than 30 run a line, the lines say too little, and up to 15 are added by the words of the changed function against the name and the opening comment of a workflow. It says how many are left for the background, and names a changed line that no workflow runs. What is no source of ph but is built into it or run by workflows (`ALL` there: the shader, the plugins, the tapes, the Makefile) has no counts. A change of that is said, and is red if nothing else has changed, since nothing was played. The map is refused if a workflow has not counted the start of ph.

All of them run in the background and before a merge, with the real programs: `make test-all`. By forks the whole run was no quicker, 116 s against 118, since it waits for what the scripts of the workflows do and hardly for a start.

Why: somebody who works needs the answer in seconds. All of them cannot give it: a run costs some 500 s of processor time and waits mostly for the scripts of the workflows. Rejected: ph's core inside the runner, without processes; 7 workflows took 0.2 s that way, but only 49 of 547 fit it, and starting, signals and real terminals went unchecked. Rejected: a clock that jumps over pauses; ph's own pauses are about 12 s of 3,300 in such a run, and `advance` does that already.

What it can miss: a change that breaks something in lines that the chosen ones do not look at. Fourteen faults were planted, and the choice found all of them, six by one workflow only.

## The real agents are recorded and played again

`make record` runs the real Claude Code, Codex and Copilot as `make agents-real` does, with a scripted model, and ph writes down what each draws and gets (`src/tape.rs`, feature `forks`). `phfake play` draws the same again and goes on only when ph has sent the very keys that the real one got (`rp01` to `rp03`, `tests/recorded`). It takes 2 to 7 s where the real ones take half a minute each. A tape with the name of a user, of a Mac or of a home in it is not kept.

## Invariants are checked after every step

After each step the runner checks rules that must always hold (`invariants` in `wf.rs`): every box stays between the tab bar and the status line, boxes do not overlap and cover the area (a zoomed pane and a popup float over the others), exactly one tab is active, the focus is in it or in the popup, every terminal and program has its pane's size, and a focused pane with a client attached is never unseen. With a real client that shows the whole window at the layout's size it also checks what the client drew (`drawn_invariants` in `term.rs`): that every cell shows what the daemon thinks it shows and has the link it should (the request `frames`), that nothing but printable ASCII was sent in a link, that the letters and lines are at the same places in a terminal that counts the columns of emoji in another way, and that the tab bar and the focused border are there.

A client is looked at again only when it wrote something or the daemon sent another frame, and what waits for its frame is drawn before `frames` answers. In cells the light of the focus fades over for 0.2 s; the guard sends the clock over that.

Why: most layout bugs break one of these somewhere in the middle of a workflow, long before an `expect` would notice. The comparison of cells is there because a row that was moved by an emoji went unseen for days: two clients that are both wrong show the same, and the emulator that read them back counted as ph did and not as Ghostty does. `d29` makes hundreds of repaints like Claude Code's with such characters, and `phfake tui` is the program that does.

## Fake programs stand in for agents and editors

`phfake` (`tools/runner/src/bin/phfake`) is one small executable with many roles: a line shell with prompt marks, an agent that reports OSC 7501 states on cue, a Neovim with two splits and vim-tmux-navigator's logic, programs that ask for kitty keys, the mouse or colours, one that ignores SIGHUP, a soak agent and a hostile-output writer. `phfake transcript` writes a past session as Claude Code or Codex keeps it, for the finder's workflows; the runner sets `PH_STORES` for every daemon and command, so that no test ever indexes the owner's own. `fake:NAME` in a workflow runs it under a hard link called NAME (`claude`, `codex`, `copilot`, `nvim`), and those names come first on the daemon's `PATH`, so the daemon sees real process names. The daemon contains no fake programs and never special-cases them.

Why: real agents are slow, cost money and change every week; a fake that speaks the same protocol on a real pty is deterministic. Hard links, not symlinks, because macOS names a process after a symlink's target.

## The real client is tested in a real pty, read back through the real emulator

`term` steps (`tools/runner/src/bin/runner/term.rs`) start `ph` itself in a pty as the owner runs it, send what his terminal would send for keys, pastes, the mouse and focus, and read what the client drew by feeding its bytes to the hidden `ph screen-text`, a fresh libghostty-vt terminal that prints every cell, style and mode. One runs beside each client and is given what is new; a client that gets another size gets a new one, fed from the start. The `ph` commands are run the same way, as an agent would. A `term` step ends when the client has drawn its first whole frame, and the steps after it check its screen.

Why: drawing, input encoding and restoring the owner's terminal on exit can only be judged from the bytes his terminal receives.

## tmux is the reference wherever it can do the same thing

`tmuxcopy` (`tools/runner/src/bin/runner/tmuxref.rs`) runs tmux on a private server with no config, sends it the same copy-mode keys over the same file and keeps what it copied, so a workflow compares our buffer with tmux's (`c02`).

Why: the owner's habits are tmux's behaviour, details included, and asking tmux is cheaper and more exact than describing it.

## The runner is a crate of its own that shares no code with ph

The runner and the fakes are in Rust, like the daemon, in `tools/runner/` with their own `Cargo.toml` and lock file. The crate never imports or copies code from `ph`: no `proto.rs`, no `vt.rs`, no path dependency. It has its own copy of the wire format, written from `docs/protocol.md`, and knows the daemon only through the socket and the binary.

Why: one language keeps the project easier to hold in mind, and separate code means one bug cannot hide in both the daemon and its tests.

## Workflows only, with two documented exceptions

There are no unit tests of one function or module, except where something must be pinned as a design decision, with the reason in a comment above it. `terminal_life` at the end of `src/vt.rs` is one: the binding's ownership rules cannot be seen through the socket, and breaking one is memory corruption that a workflow could pass by luck. `the_rule` at the end of `src/notify.rs` is the other: the owner's rule for notifications as one table, which twenty workflows would only hide. How a page of `ph view` looks is tested in md-editor, with pictures, and not here: ph pins a commit of it that passed. The engine for diagrams has tests of its own (`micro-mermaid/tests/`), since it is a crate of its own: what must hold for every layout, on random diagrams too, and what it passes over and what it refuses. A new feature arrives with workflows that fail before it and pass after, and a workflow is never weakened or deleted to make it pass.

Why: tests of internals freeze the design and pass while the tool is broken. The exceptions are a rule whose failure is invisible from outside, and one that is a table and best read as such.

## The battery abuses a daemon before every merge

`make battery` runs seven parts (`ALL_PARTS` in `tools/runner/src/bin/runner/battery.rs`), each against its own daemon (an eighth, `crash`, runs only as `make crash`, ten ph side by side with ten rounds each: 22 fake agents, a random victim at a random moment, and after each kill every pane back, each cut turn told to go on exactly once, nothing left over and the layout readable): a soak of 2,200 changes of a state with their bursts of rows, churn of 32 panes and a hundred clients opened and closed, faults (killed programs, stalled and half-open clients, an unwritable state file, a second daemon on a live socket), protocol fuzzing, hostile program output, input fuzzing and a restart loop. Each part passes or fails on a rule written next to it, and a watchdog kills a daemon that grows past 3 GB. One run opens about a hundred panes. A run told to repeat (`--for-seconds`) starts no new round after 3,000 (`MAX_OPENS`), and churn ends the run when the program of a closed pane is still there after 10 s (`MUST_END`).

The seven parts run side by side and are through in seconds. The soak plays its changes back to back in five rounds of the same size, and takes the memory between two rounds: a leak goes with what happens and not with the time. Its ph waits 0.3 s in place of 5 for somebody who stops in the middle at the socket (`PH_PATIENCE_MS`, for tests alone), and for keys that break off its clock is sent ahead (`advance`). Each run has a seed of its own, which it prints; `make battery SEED=N` plays it again, and `--for-seconds` goes on with new ones, as for a night. It does not see a leak of less than about 1.2 kB for each change, nor what goes wrong with time alone. Ten minutes of the same soak found nothing in ph since it is in Rust, and gave false alarms, so it is gone (2026-12-29). The battery starts as few programs as it can and never copies one: macOS looks at each new copy of a program again, and at a file that got a hard link.

Why: ph is meant to run twenty or more panes for weeks; leaks, hangs and crashes show up only under time and abuse. The limit on panes is there because macOS can get stuck removing a terminal, and then no new one works until a restart. It happened once, after about 900,000 panes (`research/spikes/overnight-soak/PTY-HANG.md` in the design record). A leak a pane shows after a few hundred.

## The speed bench compares us with tmux, in the same run

`make bench` (`tools/runner/src/bin/runner/bench.rs`, about a minute) measures what the owner feels: attaching, opening a pane, the echo of a key with 1 and with 22 panes, switching tabs and focus, the wheel, printing 200,000 lines with and without a client, memory and idle CPU. It does the same to tmux on a private server, turn by turn. ph runs there as the owner has it, with its own size of history and the clock of the Mac, and not with what the runner sets for workflows: a file for the time (`PH_NOW_FILE`) is looked for at every key, which took a sixth of an echo. It fails when a measure misses what the owner expects (next section) or got worse: its ratio to tmux may be 1.5 times the one in `tools/runner/bench-baseline.json` for times and 1.3 times for memory. It is run before we publish, on a calm machine; before a merge `make bench-quick` is enough. `make bench-update` rewrites the baseline with the middle of three runs, and the commit that does so says why.

For times the fast tenth of the samples is judged. On a busy machine the median moves by several times, for tmux as for us, while the ratio of the fast tenths stays put. What makes only some keys slow does not show in it, so the ratio of the medians may also be at most 1.75 times the baseline's; a slowdown of fewer than half of them still shows only in the table. A measure that misses is measured a second time and fails only if it misses again. With more than 8 programs waiting for each processor (`SWAMPED`) a time that misses is said but does not fail the bench: a key goes through more threads in ph than in tmux, so with every processor taken its echo is 2.5 to 3 times tmux's whatever the build. Run it again when the machine is quieter.

Memory is the physical footprint, which Activity Monitor shows. The resident size that `ps` shows leaves out what macOS has compressed, so it says anything from 14 to 160 MB for a daemon whose footprint is 156 MB. CPU is read once the daemon has been left alone for more than a second, because it looks at what a new pane runs a second after its output.

Why: features make a terminal slow a little at a time, and nobody notices the day it happens. A number in milliseconds depends on the machine and on what else it is doing; the ratio to a program that did the same work a moment ago does not.

## After each change, a bench that counts work

`make bench-quick` (`run_quick` in `bench.rs`) runs ph alone, without tmux, in four lanes side by side with a daemon each. It plays the same as `make bench`: a key, a new pane, tabs and focus, the wheel, 200,000 lines, attaching. What it judges is the work: the instructions that the processor ran for the daemon and for the client, the bytes that were drawn, memory, and the requests of each command that `bench-drive` knows, here with 3 panes. `tools/runner/quick-limits.json` has the limits, and a miss counts only when it shows twice.

**The limits stand still.** Each was set once: for work 1.3 times what ph took on 29 December 2026, and what the owner had approved before stays (0.5 ms for the echo of a key, 0.25 MB for a pane, 1% at rest). `runner quick-set` writes the file only where there is none. Only the owner changes a limit. If it moved along with ph, many small slowdowns would add up and nobody would see them.

Why: a time says how busy the Mac is. With 9 programs waiting for each processor, 18 runs of the same ph had times from 0.1 to 3.3 times their middle, and the daemon's instructions stayed below 1.3 times.

**Its ph has `motion=off`.** Without Ghostty's shader the light glides for 200 ms after a change of tab or focus, and how many of those frames fall into a try is up to the clock. So it doesn't measure what the glide costs.

**What it does not see.** A wait costs no instructions, so the fastest try of each has a limit too, 3 times its number and 1 ms: a short wait passes. A slowdown under 30 percent passes, and so does everything that needs more than one client or many panes. Whether ph is faster than tmux is said by `make bench`, which is run before we publish.

It is itself careful with programs: panes are opened by requests, since starting many slows every session on the Mac.

## Driving ph from a program has a bench of its own

`make bench` runs it after the comparison with tmux, whatever that says, so publishing needs both. `make bench-drive` (`tools/runner/src/bin/runner/drive.rs`, about half a minute) does what an agent does to a whole window, with 15 panes and fake agents that take 300 ms to start: open them and know that all are ready, name and order the tabs, `ph send`, `ph read` and `ph tell` to each, wait for all, and bring 15 stopped sessions back, once at its best, once as it was done on 26 December 2026 and once with one `ph apply`. It fails when a job starts more programs or makes more requests than `tools/runner/drive-baseline.json` has, which no load changes; when its fastest round of 7 takes more than 1.6 times the baseline's and 40 ms, without the 300 ms that are the same on any machine; and when it misses what is in `EXPECTED`. Those numbers are proposed and wait for the owner. A machine on which `ph version` starts slower than for the baseline gets as much more, and a job that misses is measured again before it fails. `make bench-drive-update` rewrites the baseline, and the commit says why. `make bench-drive-table` compares the commands one after another, the same started together, and the same requests from one running program, and judges nothing.

All of it is in `make bench` and not a chosen part. The counts have no noise at all and stand in every line, the times of 2 runs lay within 10 percent of the baseline, and choosing a part would only make it shorter. It adds 35 s.

**Never at low priority.** Both benches first time a few waits of 8 ms and stop with one line, and exit code 2, if those are stretched (`low_priority` in `bench.rs`). Under `ph heavy` or `taskpolicy -c utility` a wait of 8 ms takes about 40, which is ph's shortest time between two frames and not in tmux, so ph looks slow and is not (`004-publish/echo-2.md` in the design record; `mac5`).

Why: when an agent brings many sessions back, somebody has to be able to say how much of the time is ph (half a second; `research/driving-ph-from-a-program.md` in the design record). It has a table and a baseline of its own, since tmux is no measure for it: what matters is how many programs and waits a job needs, and those can be counted.

## Every action answers within 100 ms

`make answers` (`tools/runner/src/bin/runner/answers.rs`) plays each key, click, setting and page in the real client with 30 panes, sidebar off and on, and times it from the byte that the terminal sends to the first frame that shows something new. A median over 100 ms is red, and so is an action that shows nothing at all: a key with nothing to do says so on the status line. A frame counts only when it is neither the screen before the prefix nor the one after it, since that the prefix goes out is no answer. It runs by hand, after a change of what the keys do or of how a frame is made: 3 rounds take about 20 minutes. It is timed at normal priority, as the benches are, and the load stands beside each row. It builds nothing, since a build belongs into `ph heavy`: it stops and says so when ph is older than its sources.

`make answers-broken` does the same with ph held for 5 seconds, with files that cannot be written, with a session that is gone and with programs that do not start. It prints what was on the screen and when, for a person to read, and judges nothing. What must hold of that has workflows (`g29`, `g38`, `k60`, `v05`).

Why: the bench times a few things that are done all day, and was green while ten keys showed nothing and failures were not said. Silence cannot be seen in an average.

## What the owner expects of our speed

He approved these, and `make bench` fails on each. They are in `MEASURES` in `bench.rs`.

| What | At most | Why |
|---|---|---|
| Echo of a key, 1 pane | 2 times tmux, and 0.5 ms | Typing is what he does all day, and tmux is what he is used to. |
| Echo of a key, 22 panes | 2 times tmux, 0.5 ms, and no worse than with 1 pane | ph is meant for twenty and more panes, and one that nobody looks at must not cost anything. |
| Attach, switch tab, switch focus, wheel, print 200,000 lines with and without a client | tmux | phactory replaces tmux for him, so it must not feel slower. |
| Open a pane | 1.5 times tmux | Most of it is the program starting. |
| Memory for each extra pane | 0.25 MB | Twenty and more panes stay open for weeks. |
| CPU with 1 pane and with 22, and nothing happening | 1% | Panes that wait must not cost battery. |

"No worse than with 1 pane" is judged as: from 1 pane to 22 we lose no more than tmux does. The two are measured half a minute apart, and the machine may have got busier. A time in milliseconds is allowed to grow by as much as tmux's own time grew since the baseline, for the same reason; the ratio is not.

**When a change cannot meet one:** say so, with the number, and bring it to the owner before merging. Never raise a number here or in `bench.rs`, and never take a new baseline to make a change pass, without his word.

Why: a ratio to the last baseline alone lets us get a little worse every month. These do not move.

## The shader is checked off screen

Workflows check the numbers the daemon sends, by reading the palette a client leaves in its terminal (`fx_keys` in `term.rs`, written from `docs/protocol.md`). A `term` can say what it is: Ghostty with the shader, with the shader of another ph, or without one, or tmux. The picture itself needs a GPU, so `make shader-check` (`tools/shadercheck.py`) is a check of its own: it runs `shader/phactory.glsl` in OpenGL without a window on what a real daemon sends, and asks that the plain picture shows through for every way in which the numbers can be missing or wrong, and that the inside of a pane is never covered. It also measures what is easy to break and hard to see: that the colours of states stay in their range, that a working agent looks different from an idle one, and the logos, the waves, the cursor's light, neon, selections and popups. It takes 48 s, nearly all of it waiting for ph, so `make test-all` runs it beside the workflows, and says that it did not where its Python packages are missing (`tmp/venv`, which `make shader-check` makes). So a change of what the sidebar draws that forgets the check is found at once. It looks at what the sidebar has: 6 signs, with the 5 tabs, and a group's heading, which the shader has to leave as its cells are. The shader's folder and corner of a tab are drawn by no row, so they have no check. How it looks is judged by eye, from its `draw` pictures and in a real window.

Why: a shader that hides what it was not told of blacks out the whole window, and no test that reads cells can see that.

## A hidden set of workflows, which builders are trusted not to read

A few workflows are not for the agents that build. They are in the design record, in `research/spikes/language-experiment/holdout/`, so a builder's worktree of the private repository has them too; builders are trusted not to read them, and the orchestrator runs them against `main` after each merge (the runner takes more than one `--workflows` folder). They check behaviour relative to the window rather than pinned sizes, so a change to the chrome does not break them on numbers alone.

Why: an agent that fits its work to the tests it knows can miss the behaviour. Keeping them somewhere else would stop only an agent that cheats, and the owner decided against it: "we have to trust the agents to be honest, so let's not over-engineer".

## Nothing is stopped by its name

A test or tool stops a process only by the pid that was written down when it started: the shell's `$!`, the file `NAME.pid` of a client, the line `daemon pid` in `daemon.log`, or for the battery the file that each fake program leaves with its pid (`fakes_running` in `daemon.rs`). Two guards keep it so. `make lint` (`kill-check` in the `Makefile`) fails on a tracked file that has one of the commands which find processes by name, and says the file and the line; `tools/kills-allowed.txt` has the few lines of text that may. The runner refuses the whole run before it begins when a step of a workflow has such a command (`parse_workflow` in `wf.rs`). `n10` checks both.

Why: on 26 December 2026 a step typed a kill with a quoted pattern, the runner took the quotes off, and the three words that were left fitted every agent, window and test run on the Mac. A pattern that is right today is one quote away from that. The simpler guard, a rule in the instructions, was there already.

## Test daemons never touch the owner's

The runner starts each daemon with `--daemon-cmd`, filling `{sock}`, `{state}`, `{log}`, `{dir}` and `{restore}`. Each run of the runner has a folder of its own in the home, `~/.ph-run-<pid>/`, because macOS caps socket paths at 104 bytes: every socket and lock of the run goes in it, its daemons' and tmux's, and the workflows that start a daemon of their own find it as `PH_RUN_DIR`. The runner removes it when it ends, also when it is stopped by a signal, after stopping every process it started, and `make clean` removes those of runs that died, once their pid is gone. The runner passes on none of the `PH_` variables of the pane it was typed in, which lead to his session. Everything else goes under `tmp/runner` (`PH_RUNNER_TMP`). The runner sets `PH_DEFAULT_CMD` to the fake shell and a small budget for scrollback (4 MiB), and points the folders of Claude Code, Codex and Copilot into the test's own (`Daemon::start` in `daemon.rs`). What time it is for automations comes from the file `now` in the test's folder (`write now "2026-12-26 09:00"`, `PH_NOW_FILE`), so that a workflow can sleep for a week; while it is there the daemon looks five times a second instead of once a minute, and time stands still until it is written again. In place of `caffeinate` it gives ph a fake (`PH_CAFFEINATE`), which only writes to the file `awake` how it was called and stays as long as the real one would, so a test keeps no Mac awake. Every process a test starts is stopped by it. Notifications go to a file in the test's folder (`PH_NOTIFY_DRY`), never to his screen, and the app that shows them runs without its bundle, where it could not show one.

Why: tests run on the owner's own machine next to his real daemon, tmux and terminals.
