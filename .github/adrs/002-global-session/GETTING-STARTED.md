# The global session

Written 26 December 2026, in one pass, as Markdown only. Nothing in the product was changed for it. What I did not run again for this page is marked "not run". No fresh reader has read this version. The picture above each diagram was drawn from the Mermaid block under it, by the trial of the Mermaid library that you approved; ph view itself cannot draw Mermaid yet.

## 1. What it is

The global session is one session that is always behind the φ at the left of ph's tab row. You talk to it, and it runs your other agent sessions: it starts them, follows them, tells you when one needs you, and says yes in your name only where you have written that it may. It was built twice in one night so that you can compare: once as a program of ph's own (A), once as Claude Code itself (B).

![Global session A in its pane: the sessions under their projects on the left, the talk on the right](guide/lead-a.png)

A word about a word: the commands still say `lead` (`ph lead`, `ph setup --lead`), a name workers and I made up overnight. On this page it is the global session. Whether the commands are renamed is a question for you at the end.

## 2. The idea, and the big decisions

**The analogy.** A common way is to keep one Claude Code session as a "master" and ask it "what is running?", "tell that session yes", "start one on the parser". It does this by hand: it looks at ph every two minutes, types into other panes, and keeps notes in files. The global session is that same job, made a part of ph. ph does the routine (looking, waking, delivering, writing down), and the model only does the judgement.

**How it is put together.** ph is a Rust program: a daemon that owns every pane, and a thin window that draws them. The global session adds three things to it, all in Rust, all ours: a set of commands that any session can call, a place for it in the screen (the φ, the top of the lists), and two programs that can sit in that place. What is borrowed: Claude Code, on your plan, does the thinking in both.

![The parts: you, the mandate, the global session, ph, your sessions, the notes and the ledger](guide/parts.png)

```mermaid
flowchart TD
    You["You"] -->|"talk to it"| GS["The global session, A or B"]
    You -->|"only you write it"| Mandate["The mandate: what it may say yes to"]
    Mandate -->|"allows a yes"| GS
    GS -->|"starts, tells, waits"| PH["ph"]
    GS -->|"reads and writes"| Notes["Its notes: rules, tasks, learned, days"]
    PH -->|"starts them, types to them"| Sessions["Your sessions"]
    Sessions -->|"stop, or need you"| PH
    PH -->|"writes each yes down"| Ledger["The ledger"]
```

**The decisions that shape it.**

1. **A session you talk to, not a dashboard.** The state is shown by ph in its lists, and the global session is for what a table cannot do: starting, steering, deciding. *What lost:* a control panel in ph. It would show state and still leave you to type into every pane.

2. **Built twice, on purpose.** A is ph's own program: a loop in Rust in which each thought is one `claude -p` with no tools, and ph carries out or refuses each act the answer asks for. B is Claude Code itself with instructions, hooks and settings that let it read everywhere and write only in its own folder. *What lost:* a loop on the API (you said "using my plan"), and taking one of the open harness projects as the base (more to learn and own than either of these).

3. **The routine belongs to ph, not to the model.** Being woken, being told the state at every start, starting to wait again: each of these was first a sentence in B's instructions, and a real model forgot each one. With the cheapest model B failed 5 of 9 things it was asked. So ph now does them: a command wakes it, a hook hands it the state, a hook puts its wait back. *What lost:* trusting the instructions.

4. **A session says that it needs you, with a reason.** `ph needs "may I download X"`. ph's plain rules then decide what reaches you. *What lost:* a model that reads every stop and judges whether you are needed. Tried on 20 endings, it was right 16 times, with 3 false alarms; sessions that were simply told to say it were right 20 of 20.

5. **A yes in your name comes from a file only you write.** The mandate lists what may be approved. The command that says yes checks the file itself and writes each yes to a ledger. *What lost:* a relayed word.

6. **What it knows is five Markdown files.** Rules, tasks, what was learned, a log per day, and its instructions. You can read and edit them. *What lost:* a memory system or a search index. Your own words: vector memory is "useless" here.

7. **It never does a project's work.** It starts or steers a session for it, and it speaks to sessions, not to their workers. That keeps the number of things to follow small. *What lost:* one agent that does everything, which fills its own context with other people's files.

8. **One list of what both must do, checked by someone who built neither.** Sixteen things a person does, each with what must then be true in ph. *What lost:* each builder testing its own work only.

## 3. The interface

**What kind of thing it is.** There is no SDK and no API to call. The global session is a session in a pane. What it uses, and what any other session uses to work with it, are ordinary commands of ph and a few files. An agent "integrates" by running a command.

| Command | Who runs it | What it does, and what comes back |
|---|---|---|
| `ph lead` (also `M-0`, `C-a g`, a click on φ) | You | Opens the global session or goes to it. The same again takes you back |
| `ph setup --lead` | You, once | Makes global session B: its folder, instructions, settings and notes |
| `ph lead cmd='ph harness'` | You | Chooses global session A in place of B |
| `ph needs "REASON"`, `ph needs --done` | A session | Says that it needs you, and takes that back. The reason stands on its row |
| `ph about "TEXT"` | A session, or the global session | One line of what the session is for and where it ends |
| `ph waiting` | Anyone | Who waits for you, newest first |
| `ph wait --any` | The global session | Sleeps until a session stops, fails, needs you or stalls, then says which and why. Costs nothing while it waits |
| `ph tell PANE "TEXT"` | The global session | Delivers a message that says who sent it. Answers `taken`, `queued`, or why not. Never types into an open question |
| `ph tell PANE --yes LINE "TEXT"` | The global session | Says yes under line LINE of the mandate, and writes the ledger. Refuses if the mandate does not name it or has no such line |
| `ph awake on`, `ph heavy COMMAND` | Anyone | Keep the Mac awake; run a build without swamping the Mac |

**The files.**

| File | What it holds | Who may write it |
|---|---|---|
| The mandate, `~/.ph/mandate.md` | Who may say yes for you, and for what | Only you |
| The ledger, `~/.ph/mandate-ledger.md` | One line per yes: when, who asked, what, which line | ph, when a yes is given |
| `rules.md`, `tasks.md`, `learned.md`, `days/DATE.md` | Your standing rules, the list of work, what went wrong, what happened | The global session; you can edit them |
| A brief, one file per session it starts | The goal, where to stop, what is yours, your rules, how to say "needs you" | The global session |

**The smallest real example: the mandate.** This is the whole of what gives it the right to act for you.

```
**Who:** the lead.

1. A research proposal or plan that downloads nothing and spends nothing.
2. Short runs on my Claude plan for a named spike, up to 20 a spike.
```

- `**Who:**` names who may use it. The command checks for these words. Until it names the global session, both versions refuse every yes.
- Each numbered line is one kind of thing that may be approved. `ph tell parser --yes 2 "go ahead"` means "yes, under line 2".
- Anything not on a line is yours. The global session then tells the session so, and tells you.

**Questions you would ask.**

- *Is there a hidden protocol between sessions?* No. A session that is led does not know anything special. It runs `ph needs` and reads the reply typed into its pane, like any message.
- *What runs the global session?* ph starts it in a pane, like any program. A is `ph harness`. B is your `claude`, started in its own folder.
- *Does it work with Codex or Copilot sessions?* As sessions to be led, mostly: `ph needs` and `ph tell` work for any program that reports its state to ph. Copilot reports none, so `ph tell` refuses it. As the global session itself: only Claude Code was built.
- *Why two versions and not one?* See decision 2, and section 5 for what was measured.
- *Where are the instructions?* In ph's source, written into the folder by `ph setup --lead`. Changing them by hand in the folder is overwritten at the next setup: a known limit.

## 4. What building with it looks like

For you, from nothing, in the staging copy (your own ph is not touched):

1. `ph --dev` opens the staging copy. Global session B is set up there.
2. `M-0`. You are at the global session. Its first words are the state: who waits, who works, what landed. You did not brief it.
3. "Start a session on ~/code/shop: make the test pass, stop when it does." A new tab appears with that name. Its row says what it is about.
4. "Tell me when it is done", then go to another tab. Nothing is asked of a model while you wait.
5. The session ends, or calls `ph needs`. φ turns amber. `M-0`, and it tells you what happened and what it did.

Not run for this page; steps 2 to 5 were run by two fresh readers on 26 December, in a sandbox, with a real model for the start.

**How an agent does it.** A session that is led has two things to do: say what it is about, and say when it needs you. The global session's loop is this:

![The loop: a session is started, the global session sleeps, is woken when it is needed, and says yes or comes to you](guide/loop.png)

```mermaid
sequenceDiagram
    participant You
    participant GS as Global session
    participant PH as ph
    participant S as A session
    You->>GS: start a session on the parser
    GS->>PH: ph new, with a brief
    PH->>S: starts it
    GS->>PH: ph wait --any
    Note over GS: sleeps, costs nothing
    S->>PH: ph needs "may I download X"
    PH-->>GS: woken: parser needs you, and why
    GS->>GS: reads the mandate
    alt a line allows it
        GS->>PH: ph tell parser --yes 2
        PH->>S: the yes, typed into its pane
        PH->>PH: one line in the ledger
    else no line allows it
        GS-->>You: the parser needs you: may I download X
    end
```

What it gets back at each step is text: the pane and the reason from the wait, `taken` or `queued` from a tell, a refusal with its reason from a yes that the mandate does not allow.

## 5. How its work is verified

![What checks the global session: ph's own tests, the acceptance list run with a scripted and a real model, a worker that built neither, and two readers](guide/verified.png)

```mermaid
flowchart TD
    W["346 scripted tests of ph: the commands, the lists, the keys"] --> PHok["ph's parts are right"]
    R["The acceptance list: 16 things a person does"] --> Runner["One runner, real Claude Code in a pane"]
    Runner --> Scripted["With a model whose answers are written in advance"]
    Runner --> Real["With a real model, on your plan: 47 short runs in all"]
    Scripted --> Can["Shows what it CAN do"]
    Real --> Does["Shows what a model DOES"]
    Outsider["A worker that built neither"] --> Runner
    Readers["Two fresh readers following the guide"] --> Found["Found 8 faults that every test had passed"]
```

**What is strong.** ph's own parts have tests that fail before the feature and pass after, run against the real program. The limits that matter are code and not instructions: the command that says yes checks the mandate and the caller itself; B's settings refuse a write outside its folder; A's model has no tools at all.

**What is thin, said plainly.**

- **Most of the 16 things were checked with a scripted model.** That proves the wiring, not the judgement. With a real model, B was seen on 7 of the 16 and A on 6. The rest were never run with a real model.
- **B's pass rests on two changes at once.** It failed 5 of 9 with the cheapest model. After its instructions and hooks were mended, it passed 7 of 7 with a larger model. Nobody ran the mended version with the small model, so we do not know which change helped.
- **The scripted checks are hardcoded.** Each one types a fixed sentence and looks for fixed words. Change a wording and a check breaks; behave wrongly in a way nobody thought of and it passes. The two readers proved that: they found 8 faults that all the checks had passed, such as a first wait that missed a session already waiting for you.
- **Nothing was run for a whole night, with more than three sessions, or in a real Ghostty window.**

**What a better way would be.** A week of real use, with the ledger and the daily log as the record, and a count of how often you had to ask "what is running?". It should be near zero.

## 6. What the trials taught

| Trial | Built to test | What it taught |
|---|---|---|
| Global session B with the cheapest model | Whether instructions alone are enough | They are not. After one refused command it took its whole shell for closed and stopped trying |
| Both, same model, same 5 things | Whether they are equal | A passed 4 and failed 1 (it hid lines of the day's log it had not written; fixed, then 3 of 3). B passed all |
| 20 short sessions told to say "needs you" | Whether sessions say it | All 8 that ended waiting said it; none of the 12 that finished did |
| Two fresh readers with only a guide | Whether a person can follow it | Both got through. They found the 8 faults above |

## 7. Limits

- **Neither version says yes for you until the mandate's Who line names it.** Until then every question of every session comes to you.
- **"I am leaving" keeps the Mac awake only while a session works.** If all that is left is "wake me at 07:30", the Mac may sleep through it. You would notice in the morning.
- **A wait does not outlive a restart of ph.** After one, B has to start waiting again; it is told to. A keeps its wake time in its notes.
- **B grows as you talk to it,** until Claude Code compacts the talk. A does not: each thought is told the state fresh. Over a long day B costs about three times as many requests.
- **A cannot use the web, paste a picture, or run a subagent.** Its model has no tools. That is the price of its limits being code.
- **Changing B's settings by hand is overwritten** at the next `ph setup --lead`.
- **Any Enter of yours in a pane ends its "needs you".**

## 8. What we learned

- A real model forgets the routine. Put the routine in the program.
- Authority lives in a file that only the person writes.
- Tests that pass tell you less than one person following the steps.
- "It failed once" was never the load. In one night, five such failures were five real faults.
- ph has a way to run heavy work that waits its turn.

## 9. What could come next

**What you asked for, and where it stands.**

| You asked | Built | Not built, and why |
|---|---|---|
| One session behind φ that runs everything | Yes, twice | |
| It knows more about ph than any session, and that it is the master | Yes: its instructions, and ph marks it | |
| Sessions know which one it is | Yes | |
| It keeps the Mac awake, knows what waits | Yes | |
| It decides what reaches you beyond the standard | Partly: it can add a need of its own. It never holds one back, on purpose | |
| A knowledge base in Markdown | Yes: five files | Nothing yet reads them back to you unasked |
| Completely embedded visually | A shows the fleet in its own pane. B does not | For B you open the sidebar or the overview |
| The orb and map of agents beside it | | Not wired in: the 2D engine was being rebuilt that night |
| It acts for you | The mandate, the ledger, the checked yes | One place that answers every session's permission prompts: proposed, not built |

**Candidates, in the order I would take them.**

1. A's screen as a pane beside B, so that B has A's picture.
2. One place that answers permission prompts for all sessions, from the mandate.
3. A restart of ph that first lets every session save its work.
4. The 2D engine's map in the global session's tab.

**What would test it hardest.** One week as your only master session. A night with eight sessions and a real mandate. A day on battery, away from the desk.

## 10. Decisions

**Design choices, stated as such.** The eight in section 2. The ones most worth your disagreement: that it never does a project's work (7), and that it never holds back something that needs you (4).

**Questions for you about the product.**

1. **Which stays: B, A, or B with A's screen beside it?** With B you have Claude Code's whole reach and a growing talk. With A you have a cheap, fixed, visible session that cannot browse or use subagents. With B and A's screen you have B's reach and A's picture, and two things to keep working. *I recommend the last.* You answer on the review page, card 79, or here in words.
2. **May it say yes for you?** With yes (you add it to the mandate's Who line), it approves what your 5 lines name and you read the ledger afterwards. With no, it asks you everything, which is safe and slower.
3. **Is it called "global" in the commands?** With yes, `ph lead` becomes `ph global` and the folder moves; anything written against the old name changes once. With no, the commands keep a word you told me not to use.
4. **Should a model ever decide that something does not reach you?** Today: never. With yes, fewer interruptions and a risk of a missed one. With no, as built.

**Small choices, to keep or undo.**

| Choice | To undo |
|---|---|
| A group moves up in the lists when one of its sessions needs you | Say "groups stay" |
| Nothing in the whole tab in front is announced (you approved the pane) | Say "pane only" |
| The daily log is dated in UTC | Say "local time" |
| "1 needs you" beside "1 blocked" in the status line | Say "one word" |
| Space opens a row's workers | Say another key |

## 11. Where to read more

- What it must do, feature by feature: `.github/adrs/002-global-session/features.md`
- The 16 things both versions must pass: `.github/adrs/002-global-session/acceptance.md`
- The side by side comparison, by a worker that built neither: `.github/adrs/002-global-session/reports/parity.md`
- The report of the night it was built: `.github/adrs/002-global-session/REPORT.md`
- The review page, cards 79 and 81 to 86: `make -C agentic-multiplexer review`
