# Verification: workflows as the tests, and the program shape that makes them fast

Round 4 spike. Code: `research/spikes/verification/` (Go, built on the round 3 tui-client daemon). Everything marked **measured** was run on this machine on 2026-12-21 with the commands given; run them from that folder with `./build.sh test ...`.

**Summary.**

- One plain-text workflow file runs unchanged three ways: inside the test process with fake programs (way B), against the real daemon binary with real ptys (way A), and against tmux for the subset tmux can do (way C). **Measured:** 12 workflows (156 steps) take about 0.1 s in B, 0.6 to 0.9 s in A, about 4 s for the 4 tmux-comparable ones in C. Over 20 repeats (240 runs each) B and A had zero failures.
- On 19 seeded bugs, the 12 workflows caught 15, the same 15 in A and B. 26 narrow unit tests for three parts caught 10. Seven bugs were caught only by workflows (wiring between parts: shift-enter routed to the wrong pane, a paste losing its brackets, reattach losing the cursor, the program never told its new size, a dead or slow client). Two were caught only by unit tests, both because a workflow expectation was looser than it should have been; one extra workflow line fixes each. Three hold-out workflows caught all four bugs the visible set missed.
- A harmless rename and restructure of the layout code needed 0 changes to the workflows and broke 18 of 26 unit tests (in Go it stops the whole test package from compiling until they are fixed). This is the owner's "exploding complexity", measured.
- The program shape that allows this is small: all daemon logic behind one call, `Core.Do(request) -> reply`, used by both the socket server and the tests; a two-method seam for how a pane's program is started (real pty or fake); and key handling in the daemon, as tmux does, instead of in the client. No clock interface was needed and no event-recording framework. Anything beyond this is over-building for now.
- Invariants checked after every step (no pane outside the window, focus in the active tab, the program was told its real size, a pane in front of the owner is never "unseen") were the first thing to fail for 4 of the 15 bugs caught (one more was caught by the reattach step's own redraw check), with no expectation written for them, and they are what lets a recorded daily session become a test without anyone writing an expectation. **Measured end to end:** a session on a buggy build was logged, exported, replayed in process, and failed with "pane api is in front of the owner but still marked unseen done".

## 1. The verification layer, in one page

**What a test is.** A test is a short story in a text file: a few commands a person or agent would give, and after some of them, what must be true. Here is one of the twelve, in full (`workflows/w01-permission-roundtrip.wf`):

```
# Two agents side by side. The left one asks for a permission; the owner
# jumps to it with the next-needs-me key, approves, and the done mark of the
# other clears once he has looked at it.
ref: own
size 120 40
attach
newtab L fake agent --session-id S1
split L h R fake agent --session-id S2
expect tabs=1 focus=R L.state=idle R.state=idle
say L work
say R work
expect L.state=working R.state=working tab.1.mark=working
say L ask
expect L.state=blocked L.kind=permission tab.1.mark=blocked
keys C-a N
expect focus=L
say L y
expect L.state=working tab.1.mark=working
say L finish
expect L.state=done L.unseen=false
newtab T
say R finish
expect R.state=done R.unseen=true tab.1.mark=done
keys C-a N
expect focus=R active=1 R.unseen=false tab.1.mark=
```

`fake agent` is a tiny stand-in program that reports its state the way a real agent would (OSC 7501) when told a cue word (`work`, `ask`, `y`, `finish`). `keys C-a N` is exactly the bytes Ghostty sends when the owner presses ctrl-a then shift-n. `expect` waits until every condition holds, or fails.

**How it runs.** The runner reads the file, sends each command through the same request API the real client and the `ph` command line use, and reads one state snapshot (tabs, pane boxes, focus, each pane's status, whether it has been seen, its screen text and cursor). After every step it also checks a handful of invariants that must hold in any state. In way B the whole daemon runs inside the test process with fake programs, so every step is settled when the call returns and nothing ever sleeps. In way A the same file drives the real `ph daemon` binary over its socket, with fake programs running as real processes on real ptys, and `expect` polls the snapshot for up to 2 seconds.

**What a failure looks like.** This is the real output when the "done mark does not clear when the pane is looked at" bug is planted (**measured**, `seed/run.py done-not-cleared`):

```
workflow "w01-permission-roundtrip" failed at line 24: keys C-a N
  invariant broken after this step: pane R is in front of the owner but still marked unseen done
  steps before it:
    ...
    21: newtab T
    22: say R finish
    23: expect R.state=done R.unseen=true tab.1.mark=done
  state:
    R.state = done
    R.unseen = true
    R.text =
      | agent S2 ready
      | > work
      | working...
      | finish
      | all done
      | >
    focus = R
    tab.1.mark = done
    ...
```

It names the step, says what was expected and what was found, shows the steps that led there, and attaches the state and screen of the panes involved. An agent fixing the bug needs nothing else.

**The layers, fastest first.** An agent runs the first on every change; the factory gate runs all of them.

1. Workflows in process (way B): the whole visible set, about 0.1 s of running plus about 2.5 s to rebuild the Go test binary after an edit. Deterministic.
2. The same workflows against the real binary (way A): under a second for twelve. Catches timing and real-pty behaviour that B hides by construction (it found two such assumptions in the first run, see section 4).
3. The tmux-comparable workflows against tmux (way C): an outside reference for layout, focus and tab behaviour.
4. Hold-out workflows, run only by the gate.
5. A small set of pinned tests for things that are contracts with the outside world (section 7).
6. The round 2 oracle (keys through a real outer emulator, compared with tmux) and the owner's own eyes, for looks and feel, rarely.

## 2. The workflow catalogue

Written before the harness, from a list of what tmux does and the ADR-001 first-version list. "Ref" says whether tmux does the same thing and can serve as an outside reference (**tmux**), or whether only our stated expectation judges it (**own**). "Built" marks the 12 implemented here plus the 3 hold-outs; the rest need features the spike code does not have yet (popup, sessions, copy mode).

| # | Story: steps, and the state that must hold | Ref | Built |
|---|---|---|---|
| 1 | Open a tab, split it, start an agent in each pane. Left asks for a permission: tab shows blocked. Press next-needs-me: focus lands on it. Approve: working, then done. Open another tab, the right agent finishes there: its tab shows done and it is unseen. Next-needs-me lands on it and the mark clears. | own | w01 |
| 2 | Split right, split the right one down, resize the window: every pane has the box tmux would give it, and each program is told that size. | tmux | w02 |
| 3 | Shell on the left, a program asking for the kitty keyboard protocol on the right. Shift-enter reaches the right one as CSI 13;2u; switch panes with C-a C-a and plain typing reaches the shell. | own (tmux 3.4 drops shift-enter) | w03 |
| 4 | Paste three lines into a program with bracketed paste: one bracketed block arrives. Paste into a plain shell: the lines run. | own | w04 |
| 5 | Three panes; focus the middle one and close it: its neighbour takes the space and the focus. Close again: the last pane fills the tab. | tmux | w05 |
| 6 | Detach and reattach with a pane in an editor on the alternate screen: every pane redraws cell for cell, cursor included, also after the window changed size. | tmux | w06 |
| 7 | Two tabs, four panes, three agents. The daemon is killed without warning. Restart: same tabs, boxes and focus, and each agent resumed by its session id. | own | w07 |
| 8 | An agent started from the shell dies without saying so (ctrl-c, crash). When the shell prompt is back the pane is no longer "working". | own | w08 |
| 9 | Three panes want the owner: two blocked, one done. Next-needs-me visits the one blocked longest, then the other, then the done one, then stops. | own | w09 |
| 10 | One client stops reading, another vanishes. A pane prints 20,000 lines: the daemon stays responsive, drops both clients, the pane keeps working. | own | w10 |
| 11 | The outer terminal's answers to the client's own questions arrive mixed with typing: none of them reach the pane. A program asking the terminal a question gets exactly one answer. | own | w11, h02 |
| 12 | Tabs and panes from the prefix table: C-a 1, C-a n, C-a p, C-a c, C-a s, C-a x behave as in tmux. | tmux | w12 |
| 13 | Crash while working in the second tab; after restore keep working there: close a pane, split again. | own | h01 |
| 14 | A tab with a working, a done and a blocked pane shows blocked; approving shows done. | own | h03 |
| 15 | Twenty-two panes over eight tabs: open, switch through every tab, every pane box valid, typing reaches the right pane. | tmux | |
| 16 | Resize a divider with C-a and arrow keys, holding to repeat: sizes move by the step, programs told, clamped at the edges. | tmux | |
| 17 | Rename a tab and a pane; detach, reattach, restart: names kept. | tmux | |
| 18 | Mouse: click a pane to focus it, drag a divider, scroll a program that asked for mouse reports and one that did not. | tmux | |
| 19 | Scroll back through 10,000 lines of output with the keyboard, search for a word, copy a selection, paste it in another pane. | tmux | |
| 20 | Copy mode while the program keeps printing: the view stays put, and leaving copy mode returns to the bottom. | tmux | |
| 21 | An agent uses the command line: `ph list --json`, starts a pane next to itself, types into it, waits until it is idle, reads its screen. Every reply is what the next step needs. | own | |
| 22 | An agent may type only into its own pane and panes it started; typing into another is refused with a clear error. | own | |
| 23 | An agent waits on another pane's state (`ph wait p3 idle`) and is woken when it happens, not by polling. | own | |
| 24 | Open the popup, type part of a session's first prompt, pick it: its project opens in a new tab and the agent resumes. | own | |
| 25 | Popup: reach a project by a few letters of its name; it opens in a new tab in that folder. | own | |
| 26 | Start a throwaway session, do a little work, promote it into a project: folder moved, the agent's session id still resumes, it is found later by a phrase from its prompt. | own | |
| 27 | Start a throwaway session inside an existing project: it is wiped on close, the project is untouched. | own | |
| 28 | Hide a session from search; it no longer appears; unhide brings it back. | own | |
| 29 | Ten notifications in a minute from agents in tabs he is looking at: none interrupt him; one from a hidden tab blocked on a permission does. | own | |
| 30 | A program with a bad escape sequence, a very long line, wide characters and emoji: the pane and its neighbours stay intact. | tmux | |
| 31 | Ctrl-c, ctrl-d, ctrl-z, alt-arrow and the other keys in the key table reach a pane exactly as a bare Ghostty would send them. | tmux | (round 2 oracle) |
| 32 | The machine reboots. On first `ph`, the layout comes back and agents resume; panes that ran plain commands show where they were. | own | |
| 33 | Two clients attached at different sizes: the layout follows the most recent one, the other shows it without breaking. | tmux | |
| 34 | A pane's program exits: the pane closes as in tmux, focus moves to the neighbour, and an agent pane that exits with an error shows error first. | tmux | |
| 35 | Open a tab in a project folder; the tab is named after the folder and a split opens in the same folder as the program running next to it. | tmux | |

Fifteen of the thirty-five have tmux as a trustworthy reference. The rest are the reason this tool exists (attention, agents, sessions), and only our own stated expectations and the invariants judge them.

## 3. The single interface that makes a workflow runner-independent

The main design question was what a workflow talks to so that it runs unchanged everywhere. The answer that worked is small:

- **Commands in:** the same request the socket protocol carries (`newtab`, `split`, `kill`, `focus`, `tab`, `ui-size`, `attach`, `detach`, `send` text to a pane, and `input`: raw bytes from the outer terminal, which is how keys and pastes arrive).
- **State out:** one snapshot of everything a person or agent can observe: tabs with their mark, every pane's box, the size its terminal and its program were given, status, seen or unseen, screen text and cursor, which pane has focus, how many clients are attached. Flattened to `name.key=value` pairs, which is what `expect` compares and what failure messages print.
- **Three lifecycle steps** that only some runners can do: crash the daemon, a client that stops reading, a client that vanishes.
- **Waiting on state, never on time:** `expect` re-reads the snapshot until it holds. In process it holds at the first read; outside it polls every 2 ms for up to 2 s.

What the program had to expose for this, beyond what it needs anyway: nothing new on the wire. The snapshot is the `ph list --json` an agent needs (research/control-surface.md), with screen text and cursor added. Panes are addressed by name, which is a feature anyway. The one deliberate addition is a redraw check (replay a pane's redraw into a fresh emulator and compare cell by cell), used by the `reattach` step.

An event stream was not needed by any workflow. Waiting on the snapshot covered every case, including the order in which panes asked for attention (kept as a counter in the state, not as timestamps).

## 4. The ways of running workflows, compared

All numbers **measured** on 2026-12-21 (`PH_REPEAT=20 ./build.sh test -count=1 -run 'TestWorkflows(B|R|A)$' -v .`, `./build.sh test -run TestDiffC -v .`). Fake programs everywhere, so A is a lower bound for the same workflows with real shells.

| Way | What runs | 12 workflows, warm | Per workflow | 240 runs: failures | Harness lines | Production code it needs |
|---|---|---|---|---|---|---|
| B in process | core in the test process, fake programs as functions | 0.10 s | 8.5 ms | 0 | shared (below) | Core.Do, the Proc seam, keys in the daemon |
| R in process, real ptys | core in the test process, fake programs as real processes | 0.5 s | 44 ms | 0 | +10 | Core.Do |
| A outside | real `ph daemon` binary, socket, real ptys | 0.6 to 0.9 s | 54 ms | 0 | +152 (targets) | nothing beyond the socket |
| C tmux | private tmux server, prefix keys translated to tmux commands | 3.9 s for the 4 tmux-ref ones | about 1 s | not repeated | +213 | none |
| Round 2 oracle | keys through a real outer emulator into a client in a pty | not rerun; seconds per scenario per oracle.md (**read**) | | | | |

Shared harness (**measured** with `grep -cvE '^\s*(//|$)'`): the workflow runner and invariants 442 code lines, the fake programs 175, the test entry 66. A workflow averages 13 steps, so about 13 lines of test per workflow. Cold start (empty Go build cache, including compiling the libghostty binding) 12 s; after editing one file, 2.7 s from edit to result, of which the workflows are 0.1 s.

What the numbers say:

- **The speed comes from fake programs running in the same process, not from the in-process API alone.** R (core in process, real ptys) is 44 ms per workflow against A's 54 ms; B is 8.5 ms. So a seam for "how a program is started" is what buys the 5x, and it is two methods.
- **B is deterministic, and that is also its blind spot.** In the first A run two workflows failed that passed in B: a paste was sent before the program had switched its terminal to raw mode (the kernel echoed the paste in cooked mode), and two panes' "blocked" reports arrived in the other order. Both were wrong assumptions in the workflows, not bugs in the daemon, and the fix was to wait for readiness (`expect K.text~="keys ready"`, `expect B.state=blocked`). This is the reason to keep running A on the same files: it is the check that the real world matches the in-process model.
- **C is a real outside reference for a subset.** Split sizes, resize, close focus, reattach text and the tab keys matched tmux exactly. The one difference: tmux keeps a border row under a lone pane (120x38), ours gives it back (120x39). That is precisely ADR-002's open "lone pane" question, surfaced automatically, and the kind of thing C is for: it either confirms we match tmux or forces a deliberate decision where we do not. tmux 3.4 also crashed at start with `window-size manual` in its config (**measured**; left out).
- **A failure in A costs time:** every failing `expect` waits its full 2 s patience, so a run with a seeded bug took 2.5 to 14 s instead of 0.7 s. Fine for a gate; another reason B is the inner loop.

Way D, other ideas. The plain-text format is the "written once, run by all three" idea, and it worked. Replaying recorded real agent sessions as fake programs was done in a cheaper form: the daily-use log records the states a real agent reported, and the export replays them through a fake agent (section 8). Replaying recorded pane output byte for byte was not built; it would hold secrets (section 8).

## 5. Seeded bugs: what each kind of test catches

Nineteen bugs, each planted alone by a text substitution in a copy of the module (`seed/bugs.txt`, `seed/run.py`; raw output in `seed/results.txt` and `seed/holdout-results.txt`). **Measured.** "Visible" is the 12 workflows; "Hold-out" the 3 hidden ones; "Unit" the 26 narrow tests. Time is the run time of the suite with the bug, excluding the 1 to 3 s rebuild.

| Bug (what the owner would see) | Visible B | Visible A | Unit | Hold-out | How the failure reads (B) |
|---|---|---|---|---|---|
| Split mis-sizes the right pane by one column | yes, 65 ms | yes | yes | | invariant: pane R goes outside the window at 120,1 |
| Shift-enter encoded for the wrong pane in a split | yes | yes | no | | expected K.text~="got \x1b[13;2u", screen attached |
| Status stuck on working after the agent dies | yes | yes | yes | | expected A.state="none", got "working" |
| Done mark not cleared when looked at | yes | yes | yes | | invariant: pane R is in front of the owner but still marked unseen done |
| Reattach loses the cursor position | yes | yes | no | | pane E does not redraw the same: pane "cursor 3 2" client "cursor 18 4" |
| Wrong pane focused after a close | yes | yes | yes | | expected focus="C", got "A" |
| Paste loses its brackets, runs line by line | yes | yes | no | | expected the bracketed block, screen attached |
| Restore lands on the first tab, not the one in use | no | no | no | yes | |
| Restore forgets the split tree's links (a later close breaks) | no | no | no | yes | |
| Next-needs-me goes to the newest, not the oldest | yes | yes | yes | | expected focus="B", got "A" |
| Outer terminal's reply leaks into the pane as typing | no | no | yes | yes | |
| A vanished client is never removed | yes | yes | no | | expected subs="0", got "1" |
| A slow client stalls the daemon | yes, as a hang | yes | no | | workflow hung: no step finished in 10 s |
| Program not told its new size | yes | yes | no | | invariant: pane L has a 60x38 box but its program was told 120x39 |
| Keys always legacy, kitty mode ignored | yes | yes | yes | | expected K.text~="got \x1b[13;2u" |
| Tab shows working although a pane is blocked | no | no | yes | yes | |
| Split puts the new pane on the left | yes | yes | yes | | expected A.pos="0,1", got "61,1" (and three more) |
| Restore starts agents fresh instead of resuming | yes | yes | no | | expected A.text~="resumed S1", screen attached |
| A done in the pane in front of the owner is marked unseen | yes | yes | yes | | invariant: pane L is in front of the owner but still marked unseen done |
| **Caught** | **15 of 19** | **15 of 19** | **10 of 19** | **4 of 4 missed** | |

**Also found, not planted:** the very first B run caught a real bug in this spike's own core: switching tabs did not save the layout, so a crash restored the wrong active tab. Two of the unit tests were wrong when first written (they pinned a guess: legacy shift-enter is `CSI 27;2;13~` in libghostty, not `\r`; a 12-cell resize gives 71 columns, not 72) and had to be changed to whatever the code did, which is the "input = output" pattern the owner wants to avoid.

**Unit tests against workflows, honestly.**

- Workflows only (7): shift-enter to the wrong pane, paste brackets, reattach cursor, dead client, slow client, size not sent, agents not resumed. All are wiring between parts: each part alone is right and the way they are connected is wrong. A unit test of a part cannot see these, and they are the bugs the owner actually hits (shift-enter in a split and paste were both round 3 complaints).
- Unit only (2): the reply leak and the tab-mark priority. Neither is something a workflow cannot see. In both the workflow looked in the wrong place: w11 checked that the reply text was absent, but the leak shows up as an extra NUL key; w01's panes happened to be in an order where the wrong priority gave the same mark. One more line in a workflow (h02, h03) catches each.
- Neither (2): the two restore bugs, because no visible workflow switched tabs or closed a pane after a restore. One hold-out (h01) catches both.
- Cost: 26 unit tests in 242 lines for three parts, against 12 workflows in about 200 lines (156 steps plus comments) for the whole tool.

**Harmless refactor.** Renamed seven layout names (`splitPane`, `removePane`, `tabRects`, `Rect` and others) and renamed the box fields, with no change in behaviour (**measured**, copy in `tmp/refactor`). Workflows: 0 lines changed, 12 of 12 pass in A and B. Unit tests: 18 of 26 reference the renamed names (all 10 layout tests and all 8 status tests, through a shared helper), and because Go compiles a package's tests together, the whole test package, workflows included, does not build until every one is fixed. This is the cost the owner predicted, now measured: narrow tests are bound to names and shapes, workflows to behaviour.

## 6. Program shape

Three variations of the round 3 Go daemon were looked at.

**(i) As it is in round 3.** Daemon state in package globals with one lock per pane plus a layout lock, a goroutine per pane, and the key bindings and input re-encoding inside the client (`ui.go`, 835 code lines). The only way to test a key is to run the real client in a pty with an outer emulator around it (the round 2 oracle): seconds per scenario. Nothing in the daemon can be started twice in one process. Cost to change: none. Cost to test: way A plus the oracle only, and keys only through the slowest path.

**(ii) One in-process API, a seam for programs, keys in the daemon.** What `research/spikes/verification/` is:

- All state in one `Core` value, all of it changed through `Core.Do(request) -> reply`. The socket server became 20 lines that decode a request and call `Do`. The layout code is the round 3 arithmetic unchanged, with its globals moved onto `Core` (154 code lines, down from 281, partly because the spike dropped the cgo calls for a pane's working folder).
- One lock for everything instead of per-pane locks plus a layout lock. Simpler and fast enough: a pane's output takes the lock for the time libghostty needs to parse it.
- A seam for programs: `Proc` (write, resize, kill) and a `Spawner` function. The real one opens a pty; the test one runs a fake program in the same process and queues its output so it is fed before `Do` returns. About 25 lines in the core, including the small queue.
- Key handling moved into the daemon: the client sends the raw bytes from the outer terminal (`input`), and the daemon decodes them, runs the prefix bindings and re-encodes for the focused pane with that pane's modes. This is how tmux works (the client sends keys, the server owns the key tables) and it is what lets keys be tested in milliseconds. The client becomes draw and forward only. About 60 lines moved.
- No clock. Nothing in the attention logic needs time: "waited longest" is a counter. The only time-dependent input behaviour, a lone Escape, was not handled in this spike (noted below).

Measured effect: the 12 workflows in 0.1 s, deterministic, plus the same files through the real binary in under a second.

**(iii) Simpler or richer alternatives.** Simpler than (ii): keep (i) and test only from outside. That saves the refactor but leaves every key test on the slow path, and R shows that even with the core in process, real ptys cost 5x. There is nothing simpler that keeps the inner loop under a second. Richer than (ii): an event-recorded core with a virtual clock and exact replay (the "deterministic core" proposed earlier). Not needed: (ii) is already deterministic in process (0 failures in 240 runs), already waits on state rather than time, and the daily-use replay in section 8 works without recording every input. It would add a framework to build and maintain before the tool does anything.

**Recommendation.** (ii), and stop there. It is ordinary code, it is roughly what a careful daemon looks like anyway, and the parts that exist only for tests (fake programs, runner) live in test files. The one design decision with real reach is keys-in-the-daemon, because it also settles how thin the client is (ADR-002 section 3).

## 7. What deserves a pinned narrow test

From the evidence, very little, and only where the outside world depends on exact bytes or files:

1. **The key encoding table.** Programs depend on the exact bytes for each key in each mode. Pin it as one data-driven test over a table (the round 2 oracle's key table against bare Ghostty), not as one test per key function. When it changes, it changes on purpose.
2. **The state and control protocol that agents read.** `ph list --json` and the command replies are a contract with agents and skills. Pin a few saved transcripts (herdr does this with frozen protocol fixtures, research/codebases/herdr.md section 12).
3. **The saved layout file.** An old saved file must still restore after an upgrade. One test that loads a checked-in old file.

Not layout arithmetic, not the status state machine, not input decoding: workflows with invariants caught the same bugs there, tmux is the reference for layout, and those are the tests that broke on a harmless refactor.

## 8. Signal from daily use

**Built, smallest version.** The daemon appends one line per command and per state change to a log file: which command, which pane, the status an agent reported, layout changes, pane exits. What the owner types and what panes print are never written; a typed or pasted chunk is logged as its length only. `ph export <log>` turns the log into a workflow: every program becomes a fake agent with the same session id, every reported status becomes a `status` step that makes the fake report the same, every command becomes the matching step. No expectations are written; the invariants judge the replay.

**Shown end to end (measured).** A build with the "done mark not cleared" bug was run as a real daemon. A short session through `ph do`: two agents, one works and finishes while the other tab is in front, then the owner switches to it. The snapshot showed the bug (`api done unseen=True` while focused). `ph export` produced a workflow of 8 steps. Replayed in process on the buggy build it failed in 5 ms with "pane api is in front of the owner but still marked unseen done"; on the fixed build it passed.

**Cost.** About 30 lines in the core for the log, 71 for the export, 6 for the `status` step. The log grows by about 150 bytes per command or state change.

**Not built, proposed next, in order.** A `ph bug "what went wrong"` command that writes a marker into the log and exports the last few minutes into a folder the factory picks up, so a bug the owner notices becomes a workflow without a ticket. Counters for sequences the input decoder did not understand and prefix keys that did nothing (the `unhandled` counter exists in the snapshot; nothing reads it yet). A one-pane, opt-in raw output recording for bugs that only show with a particular program's output, off by default because pane output holds secrets.

**Limit.** The replay only reproduces bugs in what the daemon does with commands and states. A bug that depends on a program's exact output (an escape sequence libghostty mishandles) needs the opt-in output recording.

## 9. Hold-out and gaming

**Split.** The visible workflows live in the repo (`workflows/`), where the building agents read and run them. The hold-out workflows live where the building agents cannot read them: a separate private repository or the factory gate's own storage, mounted only for the gate run. In this spike they sit in `seed/holdout/` only to be runnable.

**What builders see when a hold-out fails.** Only that a hidden workflow failed and which invariant or which pane property was wrong, not the steps. The full message goes to the owner and the slow brain. Otherwise the hold-out becomes a visible test with extra steps (research on this in research-wiki `sinks/gaming-the-check.md`, **read** as background).

**Tracking the false-pass rate.** The seeded bug list grows: every real bug found becomes a new entry in `seed/bugs.txt` (as text substitutions against the code where it was found, re-anchored when the code moves). On a schedule, the gate plants each one against the current code and runs the visible set. False-pass rate = bugs the visible set misses / all bugs. Today it is 4 of 19 (21 %), **measured**. Each bug the hold-outs catch and the visible set misses is a candidate for a new visible workflow, and the hold-out that caught it is then replaced by a fresh one. A rising rate means the visible workflows are being fitted to the code rather than to the behaviour.

**Caveat.** The three hold-outs here were written after seeing what the visible set missed. They show the mechanism works and how cheap it is (each under 15 lines), not an unbiased hold-out rate.

## 10. What this means for the design

- Make workflows the tests, written in a plain-text file format that runs unchanged in process, against the real binary and, where tmux does the same, against tmux. The format, runner, invariants and fake programs exist in about 850 code lines; adopt them as the start.
- Shape the daemon as one `Core.Do` API with a two-method seam for starting programs. Put key bindings and input re-encoding in the daemon, not the client. Do not build a virtual clock or an event-recording core.
- Run the in-process set on every change (under 3 s including the rebuild); run the same files through the real binary and the tmux subset at the gate. Always run both A and B on the same files: B for speed, A to catch the timing assumptions B hides.
- Check invariants after every step. They were the first check to fail for 4 of the 15 caught bugs without anyone writing an expectation for them, and they are what turns a logged daily session into a test.
- Pin only three things with narrow tests: the key table, the agent-facing protocol, and the saved layout file format.
- Log commands and states, never output or typed text. Build `ph bug` next so a bug the owner sees becomes a workflow without a ticket.

## 11. Not done / could not read

- The real composing client (`ui.go`) was not moved onto the new input path; the workflows send outer-terminal bytes to the daemon directly. Drawing (borders, tab bar, what the owner actually sees) is not covered by these workflows; that remains the round 2 oracle's and the owner's job. Not measured here.
- Lone Escape (a single ESC byte that may be the start of a sequence) is not handled; it is the one input behaviour that needs time, and would need a small clock seam if handled in the daemon.
- Workflows 15 to 35 of the catalogue are not built: popup, sessions, promote, copy mode, mouse, scrollback, notifications and the agent command line do not exist in the spike code. Their stories are written so they can be built as the features land.
- Way A used fake programs as real processes, not real shells or real agents. With zsh and Claude Code the A timings would be higher; not measured.
- The round 2 oracle (outer emulator through a real pty) was not rerun or wired to the workflow format.
- C translates prefix keys to tmux commands instead of sending them through a tmux client, so it compares the resulting state, not tmux's key handling.
- Flakiness of C was not measured over 20 runs.
- The seeded bugs were written by the same agent that wrote the workflows, before seeing the bugs' effect but knowing the code. An independent agent seeding bugs would give a fairer number.

## The two decisions for the owner

**Decision 1: how the tool is tested.**

- (a) Only from outside: the real program in a real terminal, as the spikes did. Most realistic. About 50 ms per workflow with fake programs and more with real ones, keys only through the slowest path, and a failure says what is wrong but little about where.
- (b) Workflows as the tests, one text format run in process on every change and through the real program and tmux at the gate, plus three pinned contract tests and a growing hold-out set. Measured: 0.1 s for twelve workflows in process, under a second outside, 15 of 19 seeded bugs caught by the visible set and the rest by three hold-outs, nothing to fix after a harmless refactor.
- (c) (b) plus narrow unit tests for each part. Caught 2 bugs the workflows missed, both fixable with one workflow line, and broke 18 of 26 tests on a harmless refactor.

Recommended: (b).

**Decision 2: the shape of the program, so that (b) is fast.**

- (i) Keep the round 3 shape: global state, key handling in the client. No change, but keys can only be tested through a real terminal and nothing runs in process.
- (ii) All daemon logic behind one call that the socket server and the tests both use, a two-method seam for starting a pane's program, and key handling in the daemon as tmux does, which leaves the client drawing and forwarding only. A few hundred lines of ordinary restructuring of the round 3 code; measured above.
- (iii) (ii) plus a recorded core with a virtual clock and exact replay. No bug in this round needed it; it is a framework to build before the tool does anything.

Recommended: (ii). It is the least machinery that runs the whole workflow set in a fraction of a second, and anything beyond it is over-building for now.
