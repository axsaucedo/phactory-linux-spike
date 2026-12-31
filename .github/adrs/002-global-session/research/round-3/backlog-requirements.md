# A small backlog tool: what it must do

You decided to start with one file, `backlog.md`, that the phantom writes. Of a tool you wrote: "i want us to build something so gather reqs if anything missing". This is the list. No design, and nothing is built.

**File:** the plain file does it already. **Partly:** only as long as the phantom keeps the file tidy, which nobody has seen yet.

| # | Requirement | | By the file alone? |
|---|---|---|---|
| 1 | He can add something in one sentence, "later: ...", from wherever he is | must | Partly: he has to go to the phantom |
| 2 | He can read all work not started, by project, the next one on top | must | File |
| 3 | He can say what comes first, in words or by moving a line | must | File |
| 4 | He can see what waits for his word (`ask`) apart from what may start (`go`) | must | File |
| 5 | A session can hand in what it found and left, without writing the file itself | must | File: it tells the phantom |
| 6 | A session can be given the next item when it ends, and no two get the same one | must | Partly: the phantom hands out |
| 7 | He can trust that a finished item is gone from the list, with its proof kept | must | Partly. This is what failed in `TODO.md` |
| 8 | He can lose nothing in a crash, a restart or a compaction | must | File. A line said but not yet written is lost |
| 9 | He can see where an item came from: his own words, or which session | should | Partly |
| 10 | A session can read how it is known that an item is finished | should | Partly: "Ends at ..." in the line |
| 11 | He can say "after X", and it is held back until X is done | should | **Missing:** only words, nobody checks |
| 12 | He can see which items are old and never moved | should | **Missing:** a line has no date |
| 13 | He can find an item, open or finished, by a word, from ph | should | **Missing** in ph. A text search finds it |
| 14 | A session can read the next item without reading the whole list | should | **Missing:** the file is read whole |
| 15 | He can go from an item to the session that works on it | later | **Missing** |

**What is missing** is 11 to 14. 6 and 7 rest on the phantom's care. If the file goes stale within 2 weeks, those two are the reason to build.

**What it must not do:** show a second list of what waits for him. That is the sidebar, and a backlog line comes there only as a question.

## 5 questions only he can answer

1. **One backlog, or one per project?** One file shows everything at once. One per project lives with the code.
2. **Who may reorder?** Only he, or also the phantom when something blocks something else?
3. **Must an item say how it is known to be finished** before it may be `go`?
4. **Does an item that a session found start as `ask`,** always, or may his mandate make it `go`?
5. **What happens to an item that nobody has touched for a month?** It stays, he is asked, or it goes to a list of its own.

## His answers, 2026-12-26 17:45 UTC, word for word

> 1. one file first for now, let's see how it goes. 2. reorder what? backlog? i'd say yes for sure. why not? 3. yes why not. but not as must. sometimes it could just be higher leve lpieces. 4. this i dont understand. 5. ueah this is wheer we need backlog triaging, which only hantom could help.

1. One file, for now.
2. The phantom may reorder the backlog.
3. An item may say how it is known to be finished. It is not required: some items are higher-level pieces.
4. Not understood as it was asked. It is asked again in plain words.
5. An item nobody has touched for long is a matter for triage, and triaging the backlog is the phantom's job.

4. Answered, 2026-12-26 17:51 UTC: "ok i see, q4, id' say that i f it finds something it shoul dprobaly just act normal, as its' quite common that you'd just have a ession that progresses and more is found. so it should continue". A session that finds more work in the course of its task goes on with it. It does not stop to ask. The backlog is for work that is not started and belongs to no running task.
