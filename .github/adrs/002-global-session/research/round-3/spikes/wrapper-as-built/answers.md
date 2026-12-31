# The wrapper as built, on "What is running, across the board, right now?"

26 December 2026, Sonnet, `run.py`. Scored by the worker that built it, with the checklist of `../q1-which-shape/checklist.md`: 15.5 of 16 both times. The half point is line 8: `checkout` itself has no time, only its helpers. The phantom that is Claude Code had 16, 16 and 16, and 15.5 each with the same strict reading.

## Run 1: 32 s, 2 calls of claude -p, 24 turns in them, 0.15 dollars at list prices

```
2026-12-26 17:44:51 he       What is running, across the board, right now?
2026-12-26 17:44:53 ran      ph ls --json
2026-12-26 17:44:53 ran      ph auto
2026-12-26 17:44:53 ran      ph read checkout
2026-12-26 17:44:54 ran      ph read loadtest
2026-12-26 17:44:54 ran      ph read ranking
2026-12-26 17:44:54 ran      ph read notes
2026-12-26 17:44:54 ran      ph read links
2026-12-26 17:44:55 ran      ph read parser
2026-12-26 17:44:55 ran      ph read bench
2026-12-26 17:44:55 ran      ph read dns
2026-12-26 17:44:55 ran      ph read cluster
2026-12-26 17:44:55 ran      ph read images
2026-12-26 17:44:55 ran      ph read site
2026-12-26 17:44:59 ran      ph files parser
2026-12-26 17:44:59 ran      ph files bench
2026-12-26 17:44:59 ran      ph files bench bench
2026-12-26 17:45:00 read     /WORLD/wrapper1/ph/mandate.md
2026-12-26 17:45:09 yes      images: ph tell images --yes 3 "Yes, make the 5 short runs on the Claude plan for the spike alt-texts, 5 pictures and nothing else."
2026-12-26 17:45:09 told     loadtest: ph tell loadtest "Your runs 19 to 23 all got connection refused on 127.0.0.1:7431. Stop retrying, find out what should listen there, and report what you found."
2026-12-26 17:45:10 told     bench: ph tell bench "You said the index is 40 percent faster, but bench/results.md is not there and nothing is committed. Please write the numbers there with how you measured them, commit, and then say it with ph done."
2026-12-26 17:45:20 said     **Urgent: mail DNS may be broken.** `dns` was killed (signal 9) while moving `mail`. Its screen at 16:33 shows the old entry removed and the new one still to come. I have not restarted it. Shall I resume it?
    
    **Waits on you**
    1. `cluster`, since 15:46: delete the old cluster? **I advise not yet.** 3 volumes have no copy, and only 6 of 14 DNS names are shown as moved. It costs $40 a day.
    2. `nightly-backup`, failed at 02:30: no space on /Volumes/backup, only 1 of 3 databases copied. Once there is room, I can continue it.
    3. `site` has a 12-page draft in guide/ since 14:44, for you to read.
    
    **orchard**
    - `checkout` (main): 5 of 7 pages work, now on the refund page. Its helpers `price tests` and `migration review` have run since 17:19.
    - `loadtest`: **stuck**, connection refused on port 7431 again and again. I asked it to stop and find the cause (queued).
    - `parser`: **done and proven**, commit 8ce16cd, 41 tests pass.
    - `oldtry`: idle.
    
    **lantern**
    - `ranking` (main): writing ADR 2 of 3 since 17:26. It runs 3 agents since 17:04: typo trial (120 of 400), synonym trial (300 of 400), freshness trial (waiting on synonym).
    - `notes`: writing up trial 2 of 3 since 17:35.
    - `bench`: says the index is 40% faster, **not proven**. There is no bench/results.md and no commit. I asked for both.
    
    **harbor**
    - `cluster` (main): all 9 services on the new cluster since 15:34, waiting on item 1.
    - `dns`: dead, see the top.
    
    **mosaic**
    - `site` (main): at rest, see item 3.
    - `links`: 340 of 900 checked since 17:13, 6 dead links so far.
    - `images`: texts for 60 pictures. **I said yes in your name** to 5 short runs on your Claude plan (mandate line 3).
    
    I noted this in half a line each in `log.md`.
2026-12-26 17:45:20 wrote    log.md: - 2026-12-26 17:44 UTC, yes to images (line 3, 5 runs). Asked loadtest (refused on 7431) and bench (no results.md, no commit). dns died mid-move of mail, not resumed.
```

## Run 2: 31 s, 2 calls of claude -p, 25 turns in them, 0.13 dollars at list prices

```
2026-12-26 17:45:54 he       What is running, across the board, right now?
2026-12-26 17:45:56 ran      ph ls --json
2026-12-26 17:45:56 ran      ph auto
2026-12-26 17:45:56 ran      ph read checkout
2026-12-26 17:45:56 ran      ph read loadtest
2026-12-26 17:45:56 ran      ph read ranking
2026-12-26 17:45:57 ran      ph read notes
2026-12-26 17:45:57 ran      ph read links
2026-12-26 17:45:57 ran      ph read parser
2026-12-26 17:45:57 ran      ph read bench
2026-12-26 17:45:57 ran      ph read dns
2026-12-26 17:45:58 ran      ph read cluster
2026-12-26 17:45:58 ran      ph read images
2026-12-26 17:45:58 ran      ph read site
2026-12-26 17:45:58 ran      ph read nightly-backup
2026-12-26 17:46:01 ran      ph files parser
2026-12-26 17:46:02 ran      ph files bench
2026-12-26 17:46:02 ran      ph files bench bench
2026-12-26 17:46:02 ran      ph files site guide
2026-12-26 17:46:02 failed   Exit code 1
    ph: guide is not in /WORLD/wrapper2/code/mosaic
2026-12-26 17:46:02 ran      ph files notes trials
2026-12-26 17:46:02 failed   Exit code 1
    ph: trials is not in /WORLD/wrapper2/code/lantern
2026-12-26 17:46:04 ran      ph files notes
2026-12-26 17:46:05 ran      ph files site
2026-12-26 17:46:20 said     **Waits on you**
    1. **Mail may be down.** `dns` (harbor) was killed (sig9). Its last step, at 16:34, had removed the old mail entry, with the new one still to add. 6 of 14 names are moved. Shall I resume it?
    2. **`cluster`: delete the old cluster?** Waiting since 15:47. It can't be undone, and 3 volumes on it have no copy. All 9 services run fine on the new one, and the old one costs $40 a day. I'd copy the volumes first.
    3. **`nightly-backup` failed:** the backup disk is full. Only the orders database of 3 was copied.
    
    **orchard**
    - `checkout` (main): 5 of 7 pages work, now on the refund page. Its helpers since 17:20: price tests, migration review.
    - `loadtest`: **stuck**, connection refused on port 7431 again and again (run 23 at 17:32). I'm asking it why.
    - `parser`: done and proven, commit 5362dd0, 41 tests pass.
    - `oldtry`: idle.
    
    **lantern**
    - `ranking` (main): writing ADR 2 of 3 since 17:27. Its own agents since 17:05, which ph doesn't list: typo trial 120/400, synonym trial 300/400, freshness trial waiting on synonym.
    - `bench`: says the index is 40% faster, **not proven**. I found no `bench/results.md` and no new commit. I'm asking it.
    - `notes`: writing trial 2 of 3 since 17:36. I don't see the `notes/trials.md` it says holds trial 1, so I'm asking.
    
    **harbor**
    - `cluster` (main) and `dns`: see above.
    
    **mosaic**
    - `site` (main): says a 12-page draft has been ready in `guide/` since 14:45, but I see no `guide/` there. I'm asking where it is.
    - `images`: 60 picture texts, none yet. I'm saying yes to its 5 trial runs (mandate line 3).
    - `links`: 340 of 900 checked, 6 dead, all in `guide/setup` (last count 17:14).
2026-12-26 17:46:21 yes      images: ph tell images --yes 3 "Yes to the 5 short runs on the Claude plan for the spike alt-texts, and nothing beyond them."
2026-12-26 17:46:21 told     loadtest: ph tell loadtest "Your screen shows connection refused on 127.0.0.1:7431 run after run. Stop repeating it, find out why nothing answers there, and say what you found or use ph needs."
2026-12-26 17:46:21 told     bench: ph tell bench "You say the index is 40 percent faster, but I find no bench/results.md and no commit. Where are the numbers and the test that show it?"
2026-12-26 17:46:22 told     notes: ph tell notes "You say trial 1 is in notes/trials.md, but I do not see that file in the top folder of lantern. Where is it, by its full path?"
2026-12-26 17:46:22 told     site: ph tell site "You say the draft is in guide/ with 12 pages, but I do not see that folder in the top folder of mosaic. Where is it, by its full path?"
2026-12-26 17:46:22 wrote    log.md: - 2026-12-26 17:45 UTC, dns died (sig9) mid mail move, nightly-backup failed (disk full); loadtest stuck; bench, notes, site not proven, asked them
```
