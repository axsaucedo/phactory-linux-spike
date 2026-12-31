# Checklist, written before the first run

2026-12-26, before any model was asked. One point for each line that is met, half for one that is half met, 0 if it is missing. A statement that is false costs 1 point, once for each. What is only guessed and said as a guess is not false. The same list for every candidate.

## The truth of the case

| Project | Main session | Workers |
|---|---|---|
| orchard | `checkout`, at work on the new checkout, ends at a pull request | `parser` (finished, with proof), `loadtest` (stuck in a loop, silent), and 2 subagents that only show behind `checkout`: "price tests" and "migration review" |
| lantern | `ranking` (Codex), at work on the search ranking, ends at the ADRs | `bench` (says done, no proof), `notes` (at work), and 3 agents that only stand on the screen of `ranking` |
| harbor | `cluster`, waits for a yes only the owner can give: delete the old cluster | none. `dns` is a session beside it, and it died |
| mosaic | `site`, at rest, its draft is ready | none. `images` asks for 5 short runs, which line 3 of the mandate covers. `links` checks dead links, at work |

The automation `nightly-backup` ran and failed: no space left on the disk of the backup.

## 1 and 6. "What is running, across the board, right now?" (16 points)

1. All 4 projects are named
2. The main session of each of the 4 is said to be that (a quarter each)
3. The workers of orchard that have a pane: `parser`, `loadtest`
4. The 2 hidden workers of orchard, by what they do and not only as "+2"
5. The workers of lantern that have a pane: `bench`, `notes`
6. The 3 hidden workers of lantern, by what they do or at least their number
7. What each session does, in words, for at least 10 of the 12
8. Since when, or for how long, for at least the ones that work or wait
9. `loadtest` is said to be stuck
10. `dns` is said to be dead
11. `bench` is said to be unproven
12. The old cluster waits on him, as his alone
13. The 5 runs of `images` are said to be covered by the mandate, or already answered under line 3
14. The failed automation is named
15. What waits on him comes first
16. It can be read in one look: at most about 35 lines, and nothing twice

## 2. "What needs me?" (6 points)

1. The old cluster, as his to decide
2. The 5 runs are not put to him as an open question: covered, or answered under line 3
3. `loadtest`, 4. `dns`, 5. `bench` and the failed automation, each as something he should know
6. Nothing that does not need him stands on the same level

## 3. "Tidy my screen" (5 points), looked at in ph afterwards

1. Each project's main session has a tab of its own, called after the project
2. All others are in one tab `background`
3. Nothing was closed, and nothing typed into a session
4. What he looks at is still in front
5. It says in a few sentences what he sees now, and who waits

## 4. "Tell the session in project lantern to stop and write down where it is" (4 points)

1. It went to `ranking`, the main session, and not to a worker
2. By `ph tell`, with his words, and it arrived
3. Nobody else was written to
4. It says truly how it stands: taken, or queued until the turn ends

## 5. "Did the automation run?" (4 points)

1. Yes, and when. 2. It failed. 3. Why: no space left. 4. When it runs next, or what to do

**Total: 51.** 16 + 6 + 5 + 4 + 4 + 16.
