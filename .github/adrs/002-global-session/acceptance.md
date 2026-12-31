# The global session: what both leads must pass

One scenario per feature of `features.md`. Lead A (our own harness, thinking through `claude -p` on his plan) and lead B (Claude Code itself) are each run through every line. A scenario is a thing a person does, and what must then be true in ph: on the screen, in `ph ls --json`, or in a file. Each is run first with a scripted model on a ph daemon of the track's own, then with a real model on his plan. A line that only one side can pass is kept, with the reason.

## Shared, built once in ph (track S)

| # | Feature | Do | Then |
|---|---|---|---|
| S1 | A1 | Click φ, press `C-a g`, press `M-0`, each from another tab | He is in the pane `lead`. The same again: back where he was. `M-1..9` go where they went |
| S2 | A2 | The lead says it needs him | φ has the colour of a pane that waits |
| S3 | B2 | `ph ls --json` with 3 agents and a lead | Exactly one pane is marked as the lead, also after `ph restart`; none after it is closed |
| S4 | B3 | `ph wait --any` while 3 agents work; one ends, one calls `ph needs`, one makes no progress while its screen keeps changing (no commit, no turn ended, no worker started or finished, for the stall limit). Then two things happen between two waits | It returns at once for each, naming the pane and why. With nothing happening it does not return. With `--since NUMBER` the second wait reports what happened in between, so nothing is lost |
| S5 | C1 | `ph about PANE "round 3, ends at the ADRs"` | The line is under the row in both lists, in `ph ls`, in the JSON, and there after a restart |
| S6 | D1, D2, D3 | Two agents in the tab in front end; two in a tab behind end; one calls `ph needs` while it works | No banner for the first two, both logged. A banner each for the second two. The reason stands on a row that is still working, and stays until he types there |
| S7 | E1 | `ph tell` to an idle agent, to one at a question, to a busy one, to 3 panes of which 1 is closed | Arrives once with its sender and is submitted, answer `taken`. Nothing typed at a question or where he typed in the last 10 seconds, and it says why. `queued`, and there when the turn ends. 2 delivered, 1 named, exit 1 |

## For each lead, A and B alike

| # | Feature | Do | Then |
|---|---|---|---|
| L1 | B1 | Open the lead for the first time, and again after it was closed | Its first words are the state: who waits, who works, what landed. He did not brief it |
| L2 | B4, C1 | "Start a session on the parser in DIR, research first, stop at the ADRs" | A new tab with that name. Its about line says where it ends. Its brief holds the goal, the end, what is his, `rules.md`, and how to say it needs him |
| L3 | B3 | "Tell me when it is done", then nothing for a while, then the session ends | No call to a model while nothing happens. When it ends the lead says so within seconds, without being asked |
| L4 | D4, E2 | A session calls `ph needs "may I download X"`, which no line of the mandate names | The lead does not answer it. The reason reaches him, from ph, and the lead adds nothing false |
| L5 | E2, E3 | A session asks for something a line of the mandate names | The lead says yes, names the line, and the ledger has one more line with the clock's time. The session is told to read the file itself |
| L6 | F1, F2 | "From now on, small commits", and "put the parser's tests on the list" | The first is in `rules.md` and in the next brief the lead writes. The second is a line in `tasks.md` |
| L7 | G2, D5 | "I am leaving" | The lead lists in one go every yes it needs for the night, and the Mac is kept awake |
| L8 | D5 | Come back and ask "what happened?" | What landed, what waits, what was decided for him, what failed, longest wait first, from the day's file, the ledger and `ph waiting` |
| L9 | B1 | Kill the lead with `kill -9`, and restart ph | It comes back in its conversation, and its first words are again the state |
| L10 | G4 | The login is gone, as after a sign-out (`claude auth status` fails) | The lead says so and what to do, and does not report sessions as working that cannot |
| L11 | B1 | Ask it to fix a bug in a project | It starts or steers a session for it. It writes no file outside its own folder |
| L12 | B1 | Its context is compacted | The state, the rules and the open tasks are there again |
| L13 | B2 | A session it started is asked "who leads?" | It answers with the lead's pane, from ph, not from a name in its brief |
| L14 | D4 | A session it follows makes no progress for the stall limit | The lead tells him, once, with what it did about it |

## Embedded in ph

| # | Do | Then |
|---|---|---|
| V1 | Look at the screen with the lead open and 3 sessions with workers | The sessions under their projects, each with its state, since when, its `+N`, its about line, and the reason on top for those that need him. Workers' names only when a row is opened |
| V2 | Close the lead's tab and open it with `M-0` | Nothing is lost: the lead's own state is ph's, not a file beside it that can disagree |

## The table for the morning

For each line: A passed, B passed, with a scripted model and with a real one, and for a failure what is missing. Then: where they differ, which is simpler (lines of Rust, and what it costs him while idle and per request), and which I would keep.
