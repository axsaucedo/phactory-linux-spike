# Lead A: ph harness, its builder's report

Written by the builder of track A on 2026-12-26, for head 7230e1d9.

## What it can do

It is a lead in the pane behind the φ. He talks to it, and it hands work to sessions, follows them, says yes where his mandate has a line, and keeps his rules and tasks. It never works on a project itself. Each thought is one `claude -p` on his plan, with no tools; ph harness does what it answers, or refuses. It sleeps until he writes or a session needs something.

## How to start it

```
ph harness
```

If the other lead is open: `ph close lead`, `ph lead cmd='ph harness'`, `ph lead`. Back: `ph close lead`, `ph setup --lead`, `ph lead`. The notes in `~/.ph/lead` stay. It needs this build installed, which the builder did not do.

## What is verified, and how

| Check on 7230e1d9 | Result |
|---|---|
| Lead workflows h10 to h20 | pass, inside `test-all` |
| `LEAD=harness tools/lead-eval/accept.py`: L1 to L14, V1, V2 (real Claude Code, scripted model) | 16 of 16 |
| `tools/lead-eval/accept.py`, B's own lines, since lead.rs changed | L1, L4, V1, V2 pass here; all 16 passed on bebcdef8, one merge earlier |
| `make lint` | clean |
| `make test-all`, first run | stopped before any workflow: `anything_in_any_order` of ph-view failed |
| `make test-all`, second run | 309 pass, 2 fail |

Red and seen red:

- `l32-window-not-in-front`: red in every run under the heavy wrapper, there with main's binary too. It passed alone at normal priority on an earlier build; not tried so on this one.
- `w14-flood-attached`: red once in the second full run, then 5 of 5 when run with only `l32` beside it. It gives 3 s for a flood of output.
- `anything_in_any_order` (view/tests/keys.rs): red once, passed in the next run. Its keys are always the same and view/ is as in main, so it depends on timing.
- `h12`: red once on the build before last, then 5 of 5 alone and in each full run since. A check in it was too weak and is strict now; the next one waits 10 s and not 5. The cause is likely a race, not proven.

Real runs counted: 20 of 20 (about 4 of them an estimate from the log). None is left. The last 4 were on bebcdef8.

| Line | Scripted model | Real model |
|---|---|---|
| L1 first words | yes | yes |
| L2 starts a session | yes | yes |
| L3 waits, is woken | yes | yes |
| L4 a session's question stays his | yes | yes, a trust question |
| L5 yes under the mandate | yes | yes, a mandate file in a sandbox |
| L6 rules kept | yes | yes |
| L7 he leaves | yes | yes |
| L8 what happened | yes | yes |
| L9 after a kill and a restart | yes | no |
| L10 lost login | yes, with a stand-in for the check | no |
| L11 hands work on | yes | yes: it told the session and did nothing itself |
| L12 nothing lost in a long talk | yes | no |
| L13 a session sees who leads | yes | no |
| L14 a stall | yes | no |
| V1, V2 on a terminal | yes | the screen looked at |

In the L5 and L11 runs the sessions were stand-ins; only the lead thought with a real model.

## What he sees with A and not with B

ph's own lists (who needs him on top, about lines, since when, the workers' names by Space) are there with both leads. Only A has:

- The sessions in the lead's own pane, beside the talk and live: who needs him on top with the reason, then each session under its project. With B that pane holds only the talk, and he opens the sidebar or the overview.
- The list (Now, Next, Waits for you) in the same place, without asking.
- Each act of the lead as a row of its own in the talk, also what was refused.
- First words at once and for no tokens.
- A lost login and the Mac in trouble on that same screen.

What he has with B and not with A: Claude Code's whole screen and commands, subagents of the lead, web and search, pictures pasted in, any `ph` command.

## The size of A

1,233 lines of Rust, and 60 lines of instructions. It was 1,368 at its largest. 113 went when it moved to ph's shared commands (tell, needs, about, wait, awake). In the last step 67 lines were deleted and 45 came in, so 22 fewer. Deleted: its own first notes and folder, the table of sessions for the model, the check of the login, local time for the days, its own reading of the load. New: the join to B's code, the Mac's health, the longest wait first, how to change leads. So sharing B's code saves little: most of A is what B leaves to Claude Code. It is 33 over the aim of 1,200.

| Module | Lines | What they buy that B cannot do |
|---|---|---|
| `harness/screen.rs` | 238 | The screen above |
| `harness.rs` | 392 | First words for nothing. A lost login is waited out and the question kept. The loop that wakes it, which cannot be forgotten |
| `harness/hands.rs` | 174 | The limits are code: the model has no shell, no file tool and no key to press. Every act is a row he can read |
| `harness/fleet.rs` | 206 | ph wakes it. B's model has to start a wait in the background and start it again each time; if it forgets, it hears nothing |
| `harness/mind.rs` | 129 | Each thought is told the state of now, and no talk grows. No compaction, and none of his settings, hooks or plugins come in |
| `harness/known.rs` | 94 | One line of a note changed at a time, and the day written by the program. This buys the least |

## Where its instructions differ from B's

`src/harness/lead.md` against `src/lead.md`, in short:

- Left out: every `ph` command to type, the hook, subagents, compaction. Actions and the loop do that.
- Starting: the parts of a brief that ph harness adds itself are said to be added, and not listed.
- Following: it sleeps and ph wakes it, so it never promises to look again. It says nothing when there is nothing to know. When a session that it started ends, it looks at the screen and moves the line to Done.
- The file of the day is written by ph harness, not by the model.
- A lost login is said by the program, not by the model.

## Where B needs the same from ph

Both already use ph for: tell, needs, about, wait --any, awake, the lead mark, the restart rule, heavy, the Mac's health. A adds nothing to ph that B lacks. B would gain from being woken by ph, without a wait that the model has to start again.

## What is not finished

The first two of these are done since.

- Nothing wakes it at a time of day, such as when a plan limit ends.
- After a yes the session stands under "waits for you" until it says `ph needs --done` itself.
- What he wrote and had no answer to when ph stopped is in the day's file, but it is not thought about again by itself.
- 33 lines over the aim of 1,200.
