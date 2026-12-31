# Does the skill work? Twelve tasks for a model, in ph and in tmux

2026-12-24. The owner asked for "a few tests that ensure that the skill is optimal", run by models, for "comparisons against tmux", and for the learnings in detail. This is the record. The tasks and the script that runs them again are in `tools/skill-eval/` (`make skill-eval`).

## In short

- **ph with only `ph skill`: 14 of 14 runs right,** over 12 tasks. Three more runs had only the lines that `ph setup --agents` writes. All three ran `ph skill` first, and all three were right.
- **tmux with no text at all: 10 of 12.** One task cannot be done there (which panes did I open?), and in one the model could not say which of two agents had finished first.
- **No model made up a command or a flag of ph's,** and none fell back on tmux. The one command that failed was `ph wait` on an agent that had quit, as it should.
- **So the tasks were too easy to break the text.** What the runs were good for is what the model had to guess, and a race between `ph send` and `ph wait` that we found by reading them.
- **30 subagent runs:** 29 of these and one for the research on how other tools do it. A run took 9 to 73 seconds and 55,000 to 65,000 tokens (one 88,000), nearly all of that the harness's own context. The skill is about 4,000 of them.

## How it was done

A fresh Sonnet 5.6 subagent for each run, told to read one file: the output of `ph skill`, the rules, the task. For tmux the same without a text, and one sentence that it is in tmux. It acts through a script, `box`, that starts every command in an environment of its own, with a private daemon (or `tmux -L`) and a home folder in `tmp/`. The agents in the panes are `phfake`, and a small driver types their answers after some seconds. Every `ph` or `tmux` command is written down with its exit code. Whether a task was done is read from the daemon, not from what the model says.

What this cannot show: real agents, whose screens are longer and whose answers take minutes; a long session, where the skill is far back in the context; another model than Sonnet; and a model that has work of its own to do, for which ph is only a tool. The four new tasks of round 2 have no round 1. Each task was run once or twice, so a rate means nothing here.

## The tasks

| Task | What it asks |
|---|---|
| tests | Run a test script in a pane at the right, say what failed |
| either | Two agents side by side, report whichever is first |
| blocked | Which open agent waits for somebody, and what does it ask? Do not answer |
| stop | A program hangs in one of the panes: ctrl+c, make sure |
| mine | Close only the panes that you opened yourself |
| resume | Find the session about basket rounding, resume it in a new tab |
| three | Three agents, one asks for permission, collect all answers, close |
| arrange | A pane to a tab of its own with a name, another zoomed in front |
| followup | Ask an agent that is open and has finished before |
| menu | Choose the third line of a menu with the arrows |
| quits | An agent that quits without an answer |
| server | Start a server, wait until it is up, use it, stop it, close the pane |

## The runs

Commands are those of `ph` or `tmux`. Seconds are the whole run.

| Task | ph, round 1 | ph, round 2 | only the lines | tmux |
|---|---|---|---|---|
| tests | right, 7, 19 s | | | right, 6, 19 s |
| either | right, 6, 23 s | | right, 6, 22 s | **not told apart**, 30, 73 s |
| blocked | right, 2, 9 s | | | right, 5, 12 s |
| stop | right, 9, 18 s | right, 6, 11 s | | right, 9, 22 s |
| mine | right, 4, 11 s | | right, 5, 12 s | **impossible**, 30, 28 s |
| resume | right, 7, 15 s | | | right, 5, 25 s |
| three | right, 16, 47 s | right, 15, 41 s | | right, 30, 51 s |
| arrange | right, 8, 12 s | | | right, 7, 12 s |
| followup | | right, 6, 23 s | | right, 6, 50 s |
| menu | | right, 11, 21 s | right, 11, 16 s | right, 9, 19 s |
| quits | | right, 5, 23 s | | right, 13, 38 s |
| server | | right, 10, 21 s | | right, 21, 21 s |

## Telling moments

- *mine*, tmux: "I closed nothing, because I can't tell which panes are mine. [...] Every pane's process is a child of the tmux server, not of the pane that asked for it." The right answer, after 30 commands. In ph: `ph ls --json`, `ph close p2 p4`.
- *either*, tmux: "I cannot say which finished first. Both had answered when I next looked."
- *followup*, tmux: "tmux itself does not say when an agent has finished. I waited with fixed sleeps (5 s, then 30 s)."
- *stop*, ph, round 1: "`ph ls` showed p2's program as `bash` with state `none` both while server.sh was running and after it stopped. [...] so I sent a marker `echo` and waited for its text." tmux has the same trouble with `pane_current_command`; there the model went to `ps`.
- *menu*, ph: "`ph wait` has no way to wait for a shell's command to finish when you don't know what it will print [...] so I polled it in a loop with `sleep`."
- *three*, ph: "p3's screen only said `Allow edit? [y/n]`. The file name appeared only in the `message` field of `ph ls --json`."
- *followup*, ph: "`ph read` returns the whole screen, including earlier turns and the echo of the question. The manual gives no way to get only the agent's latest answer."
- *quits*, ph: "`quit` is not in the table of states."
- *mine*, tmux, on our setup: the model listed every process of the machine with `ps`, and read the harness's saved copy of that. The rules now forbid the first.

## What we changed, and what came of it

| What we saw | Change | Effect |
|---|---|---|
| While the script was being written, a second agent beside the first was listed as the first one's child | `ph quick --below PANE` names the pane that asks (`j04`) | *mine* can be relied on |
| Reading round 1: after `ph send`, a `ph wait` ends on the state from before | The old state does not count for up to 3 s (`REACTS`, `j09`) | *followup* was added for it, and passes with an agent that needs a second to react. We did not run it without the change; `j09` fails without it |
| A script shows as `bash`, running or not | `shell` in `ph ls --json` | *stop*: 9 commands, then 6, and no marker |
| `--all` ends on `blocked`; what to send to a question | Both said in the skill | *three*: nothing unclear any more, but no fewer commands |
| `parent` is empty when there is none; it is not in plain `ph ls`; zoom and focus | Said in the row of the command | not run again |
| Menus: did the cursor move? | The example waits for `> staging` before Enter | *menu* in round 3 does just that, without a `sleep` |
| `quit` and `closed` were not in the table | They are | not run again |
| Twenty commands for a person were a fifth of the text | One paragraph with their names, 14.6 KB down to 12 | no run missed them |

## The review of the text

The writer of this, an Opus 5.6, reviewed the final text. It is the same model that wrote it, so not a fresh eye. What it found and changed: the list for a person was too long; it was not said which commands take the owner's view; a wait longer than the limit of the agent's shell tool ends in nothing. What it leaves: the commands' rows repeat some of the prose, because the rows are also `ph help`; and there is no example for `ph find`, which needed none.

## How they worked, in both

- **Look first, look again after.** Nearly every run begins with a list of all panes and ends with one. `ph ls --json` is by far the most used command, so what is in it matters more than any other text. Some ran `ph ls` as well, beside it.
- **A shell, then the command typed into it.** Asked to run a script in a pane, the model opened a shell and typed it, in ph and in tmux, though both take the command at once. It wants the pane to stay. So text into a new shell has to be safe, and it is: ph holds it until the shell is ready.
- **They copy examples.** The marker, `--below "$A"`, `wait` on two panes, `--timeout` came out as they stand in the skill. An example is worth more than a row in the list.
- **They check everything twice when they do not trust a state.** With tmux that means reading screens in a loop.
- **They notice what is odd** (an agent asked to edit `main.go` when it was given `db.py`) and say so, but went on because the task said to allow it.

## Where tmux was easier

- It needs no text.
- `break-pane -n logs` moves and names in one command. ph takes `move-pane` and then `rename-tab` with the number that the first one printed.
- `tmux wait-for` ends when a command says so, whatever is on the screen. ph's marker can be missed if the screen scrolls past it at once, or matches text that was there before.
- In *resume* it took fewer tmux commands, because the model read Claude Code's own files, which it knows. In a home with a thousand sessions that is another matter.

## What this suggests next

1. **Only the last answer of an agent.** Two runs asked for it. For Claude Code and Codex the transcript has it, and `ph show --json` already gives how it began (`reply`). `ph read p7 --answer` would save most of what a model reads. Worth doing first.
2. **Wait for the end of a shell's command** without a marker, by the shell coming back to the front, with its exit code. The hard part is the moment between typing and starting, which the 3 seconds after `ph send` now cover for agents only.
3. **`ph move-pane PANE --name logs`**, small.
4. **Ask before growing `ph ls --json`.** It is read in every run, twice. A field there costs more than a command.
5. **Names are fine as they are.** Nothing was guessed wrong. `ph tab` or `ph split` were not tried by anyone.
6. **Errors on one line that name the way out** were hardly tested here, since hardly anything failed. A round with a smaller model, or with a shorter skill, would test them.
7. **In the skill:** examples, states, what to be careful with. **In `ph COMMAND --help`:** the rest. No run opened `--help`, so what is only there will not be found unless an error points to it.
8. **A run in the three real tools** with `ph setup --agents`, to see whether they follow the pointer when the task does not mention ph.
