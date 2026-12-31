# The phantom for other people

Proposed on 27 December 2026. Approved the same day, as work that holds up nothing else. Checked against main (2011284b) on 28 December, and mended where main had moved: see [What had changed](#what-had-changed-on-28-december). No decision is changed. The wording of each new text, and how I know what I say, is in [texts and evidence](texts-and-evidence.md).

## What it is for

Somebody installs ph and has a phantom that is useful on the first day, keeps what it learns, and can get it back on a new Mac. Nothing of yours comes with it.

Much of it is there: ph makes the folder, the instructions, four empty notes and a careful mandate by itself. Three things do not hold for a stranger yet:

1. **The instructions name what only the host user has.** They say to read `kb/index.md` at each start, and ph makes no `kb/` ([lead.md](../../../src/lead.md), [lead.rs](../../../src/lead.rs)).
2. **The first window is not the one in the README.** It promises a tab with your shell. A new ph stands on the phantom, which starts Claude on Opus 5.6 at once, on the stranger's plan ([the test of it](../../../tests/workflows/k52-phantom-is-always-there.wf)). None of the 7 steps in [the README](../../../README.md) mentions the phantom.
3. **The first answer is empty.** It is asked "How do things stand?", and no session is open.

## What had changed on 28 December

| In the plan of 27 December | On main today | So |
|---|---|---|
| "A script commits and pushes this folder" goes out of the page | it is out | nothing to do |
| Nobody is "he" in the state | "the host user", "they" everywhere | nothing to do |
| One wording of "not typed by" | there is one, `told::NOT_TYPED` | nothing to do |
| The page of the phantom | it knows the Phactory Floor, the Work and the Backlog. The Floor is a program beside the phantom that a stranger does not have. Then the page says that `tasks.md` is the panel | holds for a stranger. The Floor for others is work of the plugins |
| Step 1 waits for the branches of simplify ph | they are in | step 1 can begin |
| `make lint` refuses names and home paths | the check that ph had once has moved out | step 2 is still needed |

## Decision 1: ship the job, not the notes

**Recommended: each file has one writer.** What helps everybody is in ph's own page, `CLAUDE.md`, and is new with each upgrade. What a person decides is in their notes, which start empty and which ph never overwrites.

- No rules of ph's own come with the page, and a new `rules.md` is empty. Five were proposed for it and left out on 28 December: an agent holds to them by itself.
- A small `kb/` with an index and a log is made with the other notes.

*What lost:* **a cleaned copy of somebody's folder**, since one taste would become everybody's, and each release would be a new chance to leak. **An interview at the start**, since a newcomer cannot answer how they like to work before they have tried it.

## Decision 2: the backup

```mermaid
flowchart LR
  N[Notes: rules, tasks, backlog, kb] --> L{On ph's list of names?}
  L -- no --> S[Stays on this Mac]
  L -- yes --> C{Looks like a secret?}
  C -- yes --> H[Not saved, the phantom is told the file and line]
  C -- no --> G[(History on this Mac)]
  G -- only if they gave an address --> P{Can a stranger read it?}
  P -- yes --> X[Not sent, and it says so]
  P -- no --> R[(Their private repository)]
```

**Recommended: git, done by ph itself, at the end of each turn of the phantom.**

- **On this Mac from the first start.** So a note that the phantom spoils can be brought back.
- **Sent away only after `ph phantom backup=ADDRESS`.** ph creates no repository and no account.
- **A short list of names in ph's code says what goes in:** `rules.md`, `tasks.md`, `tasks/`, `backlog.md`, `kb/`. All else stays out, above all the words you typed (`log.md`), the record of the talk, the briefs and the mandate.
- **The history lies outside of the phantom's folder,** in `~/.ph/phantom.git`. The phantom may write anywhere in its folder, and could otherwise change the list or what git runs.
- **`ph phantom restore ADDRESS`** brings the notes back, only into a folder whose notes are still empty. The mandate does not come back: what the phantom may approve is given anew on each Mac.

*What lost:*

| Option | Why not |
|---|---|
| A script beside ph | It needs launchd, Python, gitleaks and a list of private words that only its person can write |
| One encrypted file with everything | It would hold every secret, and with the key lost it is worth nothing. One cannot see what changed |
| Only a page that explains git | Nobody has a backup until the day they need it |

**"Never holds a secret" cannot be promised by a scanner.** I gave gitleaks 8 made-up secrets as one types them. It missed 3: a password in a sentence, a token in a sentence, and a database address with its password. A stricter check of about 20 lines found all 8. On real notes it raised few alarms, each on the name of a linked file, which it can skip. I wrote both the examples and the check, so that is a good sign and no proof. A password with no word beside it still gets through. So the list of names does most of the work, and the README says plainly what is left.

## The first ten minutes

| | What they see |
|---|---|
| Install | As today. It took a test stranger 1 min 38 s, probably with some downloads there already |
| First `ph` | The phantom's tab with a card and no model running: what it is, that it uses their Claude plan and which model, Enter to start, `n` for a ph without it |
| Enter | Claude asks once whether to trust the folder. The card has said so |
| First words | Who it is, in two sentences. Up to five projects they worked in lately, from ph's own index. One offer: "Shall I look after one of these?" |
| "Yes, the shop" | A session starts in that project, in a tab of its own, and stops at a plan |
| "From now on, small commits" | It says that this is now in `rules.md` |
| `C-a d`, then `ph` | All is still there |

Without Claude Code the card says so, and the rest of ph works.

## What never ships

Nothing out of the folder of whoever builds ph: no notes, mandate, ledger, logs, settings, lists or scripts of theirs. The texts that ph gives a phantom were read for names and paths, and a check in `make lint` keeps them clean.

## Version 1, and what is left out

**In:** the page put right, `kb/`, the card, the first words, the history, sending it, the restore, the README.

**Out:** encryption, other places than git, several Macs at once, a backup of sessions, a phantom on Codex, moving a folder over that has a git of its own: ph keeps its hands off that.

## The plan

Two sessions build side by side, since their files hardly meet: one does steps 1, 2 and 6, one does 3 to 5. Each step has its check, a workflow that fails before it and passes after.

| # | Step | Check |
|---|---|---|
| 1 | The page: what is private to one person out. `kb/` is made with the other notes | A new folder has every file that the page names. An old one keeps each note, byte for byte |
| 2 | `make lint` refuses a home path or a name of the host user in the texts that ph ships | A planted one fails |
| 3 | History on this Mac: list, check, commit at the end of a turn | The 8 made-up secrets, a link to a file outside, and `log.md` are in no commit. A folder with its own git is not touched |
| 4 | `backup=ADDRESS`: refuses what a stranger can read, tries again without network | With a local repository: 3 turns arrive. A public one is refused. No network: the turn is not slower |
| 5 | `restore ADDRESS` | Into a second empty ph: the same notes. Into a used one: refused, nothing changed |
| 6 | The card and the first words | No `claude` runs before Enter. With no projects, no Claude and no login it says something useful. One who has used the phantom never sees the card |
| 7 | README, guide, features, architecture | Each command in them was run |
| 8 | **The proof:** an agent that knows only the README, with a ph folder of its own | It starts, gives a rule, plants 3 secrets, kills ph, restores into a new ph. The rule is there, and no secret is in the repository |

The README says that ph sends nothing over the network, which step 4 changes: then it says that ph sends the notes of the phantom to the address that you gave, and nothing else.

All eight are built. What the proof showed: [the proof](proof.md).

## Three questions, answered

The page that the host user said yes to had the first and the third in words, and advised yes to both. The second stood only here, with the advice "out", and is built like that. A yes to the whole is taken as a yes to the advice.

1. **May a new ph wait for one Enter before the phantom starts, the first time only?** You said that it is always open when ph starts, and that stays so from then on. I recommend yes: else it spends a stranger's plan before they know what it is.
2. **Do the briefs stay out of the backup of other people?** I recommend out: they quote people and describe work in detail, and what lasts from them belongs in `kb/`.
3. **Is the history on this Mac on without asking?** I recommend yes: it leaves the Mac only when they give an address.
