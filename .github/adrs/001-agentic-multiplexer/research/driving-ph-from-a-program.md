# Driving ph from a program

2026-12-26, by a worker on Claude Opus 5.6. Everything ran in a ph of its own with fake agents, never in yours. "Measured" and "reasoned" are said apart.

## The answer

1. **ph was not what made the recovery slow.** The same recovery, with the same commands and without the sleeps, takes 0.8 s for 15 sessions (measured). With today's commands at their best it takes 0.5 s, and 0.3 s of that is the agents starting. The rest was sleeps and the turns of a model between commands (reasoned: nobody timed them one by one).
2. **One command is really slow: `ph tell` to many.** 4.6 s for 15 panes, 9.2 s for 30, since it finishes one pane before it begins the next. It now tells them all at once: 0.3 s for 15. Built on this branch, 6 more lines.
3. **The document: one-off, as you lean.** The spike supports it. Applied once it brought the 15 back in 0.5 s, and a second apply did nothing. Kept as the wanted state it undid what you did by hand within a second. An agent needed nothing that only the kept one has.
4. **What the document saves is turns of the model and mistakes, not computer time.** One call in place of about 32 commands and the sums about which tab has which number now.

## The spike: once, or kept

A script over today's commands, [`apply.py`](spikes/driving-ph/apply.py), and the play it was tried in, [`try.py`](spikes/driving-ph/try.py). The document has 15 sessions in 14 tabs. A pane is known by its session, else by its name. All of this was measured or seen in that run.

| | A. One-off | B. Kept: ph makes the screen match, each second |
|---|---|---|
| The recovery, nothing open | 0.5 s | The same, it is the same code |
| Applied again, at once and later | "nothing to do". No duplicates, also while the agents were still starting | The same |
| Some sessions left | Opens the others and puts them in place, 0.3 s | The same |
| You move a tab, rename one, close one | It stays as you left it | **ph fights you.** Within a second the closed session was open again, the name was back and the tab was back |
| ph stops and starts | ph brings back what you had, with your 3 changes, from its own layout. The document is not needed | The same, and then the document undoes your 3 changes |
| Lines | The script: about 80 for the apply. In `src`: about 130 (reasoned) | A, and about 120 more (reasoned): keeping it, saving it, showing and ending it, and a rule for when your hand wins |

**Does the spike support A? Yes.** ph has the useful half of B already: it saves its layout after every change and restores it, and that layout follows your hand. A second wanted state beside it can only agree with it or fight it.

**What A loses:**
- Nothing puts a session back by itself when it is gone. Somebody has to apply again.
- It never closes what the document does not name. `ph close` does that.
- An old document applied again also undoes your changes, once: it reopened the session you had closed. `--dry-run` says so before. So an agent should write only the tabs it means, and not keep a file of the whole window.

## What it costs today

15 panes, in ms, the middle of 7 rounds with the fastest and slowest. Load 7 to 13 on 10 processors. A window was attached. A fake agent takes 300 ms to start, which is in "open" and "recovery". The first three columns were measured, and so were the counts.

| Job | One command after another | The same, started together | From one running program | Programs | Requests |
|---|---|---|---|---|---|
| Open, and know that all are ready | 541 (487-701) | 482 (452-584) | 473 (450-563) | 16 | 32 |
| Name the tabs and turn their order round | 222 (188-258) | 116 (100-163) | 20 (19-24) | 30 | 60 |
| Send a line to each | 109 (89-122) | 31 (21-47) | 2 (2-4) | 15 | 60 |
| Read each screen | 99 (91-125) | 21 (15-35) | 2 (1-2) | 15 | 30 |
| **`ph tell` to each** | **4577 (4557-4592)** | 316 (314-337) | 309 (306-310) | 1 | 30 |
| Wait for all: from the last one's end until you know | 1 | 1 | 0 | 1 | 2 |
| The recovery, at its best | 491 (470-677) | 443 (436-632) | 498 (436-700) | 32 | 64 |
| A recovery one command at a time, without sleeps | 835 (797-943) | | | 61 | 152 |

With 5 and 30 panes: the recovery at its best 411 and 673, as it was done 525 and 1361, `ph tell` 1543 and 9154, sending 28 and 191, reading 28 and 183, arranging 69 and 414. `make bench-drive-table` prints all of it.

**Where the time goes (measured):**
- Starting `ph`: 5 to 7 ms. One request: 0.2 ms, and each command makes 2, the first to ask for the version. So nearly all of a command is starting the program.
- The daemon's own work for 15 panes: opening them about 10 ms each with the program's start, renaming and moving 0.7 ms each.
- `ph tell`: 300 ms for each pane, the pause before Enter that agents need, one after another.

**Are the waits needed (measured, 20 panes each)?**
- `ph new` returns before the program can take input. For a shell that is no harm: what was typed at once arrived 20 of 20 times.
- A program that takes the terminal over 0.3 s after its start lost it 2 of 20 times in one run and 0 of 20 in another. After `ph wait` it was 0 of 20.
- So no sleep is needed anywhere: give `ph new` the command itself, and use one `ph wait P1 P2 ... --all --state idle` for all of them.
- Could it have run in parallel? Yes. 900 `ph new` in groups of 15 all came back. Only their order is lost, and `move-tab` puts it right.

## What to build, in order of gain for the lines

| | What | Gain | Lines in `src` |
|---|---|---|---|
| 1 | Words in the skill: open many at once, one wait for all, no sleeps | Most of the 90 s (reasoned) | 0, about 8 of text |
| 2 | `ph tell` types to all panes at the same time. **Built** | 4.6 s to 0.3 s for 15 (measured) | 6 |
| 3 | `ph apply FILE`, the one-off document, and `ph ls --tabs`, which prints one | One call for about 32 | About 130 and 20 |
| 4 | A tab by its name wherever its number goes, and `last` | No second look after each move | About 15 |
| 5 | `ph read` and `ph send` for several panes | 99 to about 10 ms, and one call for 15 | About 15 |

### 1. Words in the skill

Today's recovery, as an agent can type it now, in one call:

```sh
while read -r name folder id; do ph new -n "$name" -c "$folder" claude --resume "$id"; done < sessions.txt
ph wait $(cut -d' ' -f1 sessions.txt) --all --state idle --timeout 120
```

The tabs open in the order of the file, so none has to be moved, and each is called after its folder. Not tried with the real Claude Code: whether it says `idle` when it is back, or stands at a question. **Simpler and rejected:** leaving it as it is.

### 2. `ph tell` at the same time (built)

Nothing changes in what is typed or printed, nor in the order of the lines. The workflow `j26` fails on the build before and passes on this one. **Simpler and rejected:** `ph tell p1 X & ph tell p2 X &`, which works today, but nobody would guess that it is 15 times as fast.

### 3. `ph apply`, one-off

```sh
ph apply - <<'END'
{"tabs": [
  {"name": "shop", "panes": [
    {"name": "shop-main", "folder": "~/code/shop", "session": "4f0c...", "about": "round 3, ends at the ADRs"},
    {"name": "shop-tests", "folder": "~/code/shop", "command": "make test", "place": "below"}]},
  {"name": "infra", "panes": [{"name": "infra-main", "folder": "~/code/infra", "session": "91ab..."}]}
]}
END
```

It prints a line for each thing it did, and `--dry-run` prints the same and does nothing:

```
opened shop-main in shop
opened shop-tests in shop
infra-main is there already
moved tab 5 to 2
```

- It opens what is missing, all at once, moves what is in another tab, names the tabs, and puts them in the document's order among the places they have. Tabs that it does not name stay where they are. It closes nothing.
- A pane without a name is refused, or a second apply would open it again. A session that runs already is not opened twice, as with `ph open`.
- **One format or two?** Keep two, with one way between them. What ph saves has pids, start times, the sizes of splits and your settings, which nobody should write by hand, and reading it back is what brings panes back. `ph ls --tabs` prints the short document from what is open, and applying that did nothing, as it should (measured). If ph keeps copies of its layout, as the other worker proposes, `ph apply` could read such a copy too, for about 15 lines: then a recovery is `ph apply COPY`.
- **Simpler and rejected:** only the shell lines above. They are enough for a recovery into an empty window. They are not when something is open already: that needs the comparison that agents get wrong.

**JSON, TOML or YAML, for an agent that writes it:**
1. JSON: every model writes it without a mistake, `ph ls --json` is JSON already, and ph has the parser: 0 new crates.
2. TOML: pleasant for a person, but tabs with panes in them become `[[tabs.panes]]`, where one forgotten header puts a pane in the wrong tab. About 5 new crates.
3. YAML: the shortest, but indentation in a shell's quotes breaks, `no` and `1:30` change their meaning, and the usual crate, `serde_yaml`, is no longer maintained.
4. A person will rarely write this file. An agent does, for him.
5. So JSON. The numbers of crates are from memory, not from a build.

### 4 and 5. Names for tabs, several panes in one command

`ph move-tab infra 1`, `ph move-tab infra last`, `ph new --tab infra`: what is awkward for an agent today. `ph read p1 p2 p3 --json` gives a list. **Simpler and rejected for 5:** `&` and `wait` in the shell, 21 ms today, but the outputs mix.

### Looked at and not proposed

- **Many commands on standard input, answers as lines of JSON** (`ph batch`, about 45 lines). For 15 panes it would save 0.1 to 0.2 s a job against today's commands, which nobody can feel beside a model's turn of seconds. Take it when a program and not a model drives ph many times a minute.
- **`ph new --wait`.** One `ph wait` for all of them does it, and takes 1 ms after the last is ready.
- **One request in place of two for a command.** 0.2 ms.

## The bench

`make bench-drive`, about half a minute: these jobs by commands, with 15 panes, 7 rounds. It is not in `make bench`: it has no tmux to be compared with. I recommend to run both before a merge. It fails when:
- a job starts more programs or makes more requests than in `tools/runner/drive-baseline.json`. These counts are the same at any load, so there is no noise in them;
- its fastest round takes more than 1.6 times the baseline and 40 ms, without the 300 ms that nothing changes. When `ph version` starts slower than it did then, the limits grow by as much;
- it takes longer than you expect. **These numbers are my proposal, you decide them:**

| Job, 15 panes | At most | Today |
|---|---|---|
| Open, recovery | 1 s | 0.5 s |
| Recovery as it was done | 2 s | 0.8 s |
| `ph tell` | 1 s | 0.3 s, and 4.6 s before it was mended |
| Arrange | 0.5 s | 0.2 s |
| Send, read | 0.25 s | 0.1 s |
| Wait | 0.05 s | 0.001 s |

A job that misses is measured a second time and fails only if it misses again.

**How quiet it is (measured):** 6 runs in a row at a load of 7 to 19 on 10 processors, all passed, none needed the second try. Against the baseline their fastest rounds were 5 % faster to 14 % slower for the recovery and up to 40 % slower for the jobs of 0.1 s. Six runs do not prove less than one false alarm in ten. **And it does fail:** the ph from before the change of `ph tell` misses, twice, and the run ends with an error. The baseline has the load it was taken at in it.

## What you decide

1. Build `ph apply` in this form? The format is yours to change.
2. When a pane that the document names is open in another place, should `ph apply` move it, or only say so? I recommend to move it: the document is an order, given once.
3. The limits in the table above.

## Not known

- Nothing here ran with a real agent. A real Claude Code takes longer than 0.3 s to come back, and 15 at once may compete for the processor.
- How the 90 s divide into sleeps and model turns.
- One run of the bench hung at its first version. That was the bench's own counting socket, which lost the end of an answer, and not ph. It was replaced.
