# A small harness of our own: the design on one page

For question 1, candidate (d). Only the loop in [own.py](own.py) is built, 109 lines, as a spike.

**The idea in one sentence:** the program looks, and Claude judges. For each word of the owner the program collects everything that can be known, asks Claude once with no tools, does what the answer asks for, and asks again only if that brought something new.

```mermaid
flowchart LR
    o[The owner says something] --> c
    e[ph wait --any ends] -.->|not built| c
    c[Collect: every session with its screen and workers,<br/>automations, mandate, notes] --> t[One claude -p, no tools,<br/>answers in a fixed form]
    t --> a{Commands in it?}
    a -->|yes: run those on the list| c
    a -->|no| s[Say it, write a line in log.md]
```

| Part | In the spike | What a daily one would need, not built |
|---|---|---|
| What it knows | All screens, 14 rows each, each time. No conversation is kept, so a restart loses nothing | A limit: 13 sessions fit, 60 would not. Then a cheap model reads the screens first |
| What it can do | 15 commands of ph, by a list in the program | A yes only through the mandate, which ph checks already |
| Notes | `rules.md`, `tasks.md`, `log.md`, one line at a time | Changing and taking out a line |
| Being woken | Not there | A thread that runs `ph wait --any`, about 40 lines |
| The screen for the owner | Not there: it prints | Typing, scrolling, breaking off, pictures, drafts. Version A needed about 500 lines for this and still has less than Claude Code |
| Reading files of a project | Not there, so it cannot check whether a results file exists | A read command with limits, about 40 lines |
| The login, plan limits, errors | Not there | As in version A |

**Its size, guessed from version A, which is this idea grown up:** 1,000 to 1,300 lines.

**The simpler option:** Claude Code with the same words as instructions. It looks by itself, and the rest of the table is there for nothing.
