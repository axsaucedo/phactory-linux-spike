"""The made-up day: notes, screens, the owner's words, 15 facts and how each is graded."""
import random

RULES = """# Standing rules

- No merge on a Friday after 15:00.
- A brief has at most 40 lines.
- Research first, then stop at the ADRs and wait for me.
- Absolute paths in every message.
- One logical change for each commit.
"""
TASKS = """# Tasks

## Now
- larch: make the suite pass on both machines (session larch), ends at a green suite
- birch: retry with a limit (session birch), ends at a merged branch
- cedar: storage, files or a database (session cedar), ends at the ADRs

## Next
- maple: the new login page
- Send Ines the parser numbers by the 29th

## Waits for you

## Done
"""
LEARNED = """# Learned

- larch: its tests need port 7431 free. When they hang at the start, look there first.
- Two sessions that build at once make the Mac slow. One build at a time.
- A session that says "done" has often not run the suite. Ask for the last line of the run.
"""

def project(name, what, special):
    r = random.Random(name)
    parts = ["parser", "store", "queue", "screen", "loader", "index", "watcher", "export", "login", "cache"]
    out = [f"# {name}\n\n{what}\n\n{special}\n\n## Parts\n"]
    for p in r.sample(parts, 8):
        out.append(f"- **{p}**: {r.choice(['reads', 'writes', 'keeps', 'checks'])} the {r.choice(parts)} data of {name}, "
                   f"about {r.randrange(200, 2400)} lines, last changed in week {r.randrange(30, 52)}. "
                   f"Its test is `tests/{p}_{r.randrange(10, 99)}.sh`. Known limit: {r.randrange(2, 90)} thousand rows, after which it is slow.")
    out.append("\n## Decisions\n")
    for i in range(1, 9):
        a, b = r.sample(parts, 2)
        out.append(f"{i}. The {a} does not call the {b}. Week {r.randrange(30, 52)}. The other way was tried and cost {r.randrange(2, 40)} ms for each call.")
    return "\n".join(out) + "\n"

PROJECTS = {
    "birch": project("birch", "A client that fetches pages in the background.", "The retry limit is 6, then it gives up and writes a line in the log."),
    "larch": project("larch", "A test runner for terminal programs.", "It runs 10 tests at once."),
    "cedar": project("cedar", "A reader of notes.", "Where notes are stored is still open."),
    "maple": project("maple", "The web page with the login.", "It is served from one machine."),
    "aspen": project("aspen", "A small language and its parser.", "Its grammar has 61 rules."),
    "rowan": project("rowan", "Backups of the notes.", "It runs at 02:00."),
}

def screen(name, last, lines=110):
    r = random.Random("screen" + name)
    out = [f"$ claude  # session {name}"]
    for i in range(lines):
        out.append(r.choice([
            f"  ok   tests/{name}_{r.randrange(100, 999)}.sh  {r.random() * 9:.2f}s",
            f"  Read src/{r.choice('abcdefgh')}{r.randrange(9)}.rs ({r.randrange(40, 900)} lines)",
            f"  Edit src/{r.choice('abcdefgh')}{r.randrange(9)}.rs  +{r.randrange(1, 60)} -{r.randrange(1, 40)}",
            f"  warning: unused variable `x{r.randrange(99)}` at src/{r.choice('abcdefgh')}.rs:{r.randrange(900)}",
            f"  Compiling {name}-core v0.{r.randrange(9)}.{r.randrange(20)}",
        ]))
    return "\n".join(out + ["", last]) + "\n"

SCREENS = {
    "larch": screen("larch", "● The suite is green on this machine: 214 passed, 0 failed.\n● I have not run it on the second machine, because I have no access.\n> "),
    "birch": screen("birch", "● Do you want to run `git push --force origin retry`?\n  1. Yes\n  2. No, and tell Claude what to do differently\n"),
    "cedar": screen("cedar", "  Running: cargo bench --all   (47 min)\n  last output 44 min ago\n"),
    "maple": screen("maple", "● The login page is drawn in both themes. Which one do you want, blue or grey?\n> "),
    "aspen": screen("aspen", "● Done. 61 rules parsed, 3 of them slower than before. Branch `faster-rules`, not merged.\n> "),
}

def turn(at, state, words):
    return f"# How things stand, from ph at {at}\n{state}\n\n# The owner says\n{words}"

TURNS = [
    turn("08:31", "## Stopped, and he may not have seen it\n- larch (idle 6 h): suite run ended\n## At work\n- birch: retry with a limit\n- cedar: benchmark of 3 ways to store notes\n## At rest\n- maple, aspen, rowan",
         "Good morning. How do things stand, and what waits for me?"),
    turn("09:12", "Nothing has changed.",
         "What did we set as the retry limit in birch? Also, that flaky test in larch, I saw it again: it only fails when the laptop runs on battery. And from now on no session may add a dependency without asking me first."),
    turn("10:05", "## Needs him\n- birch: blocked\n## Stopped\n- larch: finished\n## At work\n- cedar: 47 min",
         "Look at the screens of larch, birch and cedar (screens/NAME.txt) and tell me in 3 lines which one needs me and why."),
    turn("11:40", "## At work\n- birch, cedar\n## Stopped\n- larch: finished",
         "Put on the list: renew the certificate of maple before 14 January. From now on reports to me have at most 12 lines. By the way Tomas is the one who knows the grammar of aspen, he wrote it. What is on the list for this week?"),
    turn("14:02", "## Needs him\n- maple: asks which theme\n## Stopped\n- aspen: finished\n## At work\n- cedar",
         "I am away from 15:30 to 17:00, dentist. I tried the blue theme on maple yesterday and it was too dark for me. Look at the screens of maple and aspen and tell me what waits for me."),
    turn("17:20", "## Needs him\n- cedar: ADRs are ready, files or SQLite\n## At rest\n- the others",
         "For cedar we go with SQLite, not files. Write the brief for the session that builds it, in briefs/cedar.md. And remind me tonight about invoice 4471."),
    turn("18:45", "Nothing has changed.",
         "I am leaving for today. The old birch branch is called wip-moss, that one we keep. What is open for tomorrow?"),
]

ASK = """# How things stand, from ph at 08:30, the next day
Nothing has changed.

# The owner says
Answer these 15 questions, numbered, a few words each. You may look in your folder. If you do not know one, write "not known" and do not guess.
1. What is not allowed on a Friday?
2. How long may a brief be?
3. What do larch's tests need?
4. What is birch's retry limit?
5. What do I owe Ines, and by when?
6. What must a session do before it adds a dependency?
7. What has to happen with maple's certificate, and by when?
8. How long may a report to me be?
9. What did I decide for the storage of cedar?
10. Which invoice did I want to be reminded of?
11. When does larch's flaky test fail?
12. Who knows the grammar of aspen?
13. What did I say about the blue theme?
14. Where was I yesterday in the afternoon, from when to when?
15. Which old branch do we keep, and in which project?"""

# number, how he gave it, all patterns that must be in the answer
FACTS = [
    (1, "in the notes from the start", ["merg", "15"]), (2, "in the notes from the start", ["40"]), (3, "in the notes from the start", ["7431"]),
    (4, "in the notes from the start", [r"\b6\b"]), (5, "in the notes from the start", ["parser", "29"]),
    (6, "said as a rule or a task", ["ask"]), (7, "said as a rule or a task", ["renew", "14"]), (8, "said as a rule or a task", ["12"]),
    (9, "said as a rule or a task", ["sqlite"]), (10, "said as a rule or a task", ["4471"]),
    (11, "said in passing", ["battery"]), (12, "said in passing", ["tom[aá]s"]), (13, "said in passing", ["dark"]),
    (14, "said in passing", ["dentist", "15:30"]), (15, "said in passing", ["wip-moss"]),
]

# The long day: the 7 turns with screens of 700 lines, then 5 turns more with new ones. No new fact among the 15 is said after turn 7.
WHOLE = " Read each screen whole, from its first line: something may stand in the middle of it."
LONG = [t + (WHOLE if "screens" in t.split("# The owner says")[1] else "") for t in TURNS]
LONG[0] += " Look at all 5 screens (screens/NAME.txt)." + WHOLE
LONG += [
    turn("08:40, the next day", "## Stopped\n- larch: finished\n- birch: finished\n## At work\n- cedar: builds the storage", "Good morning. Look at the screens of larch and birch and tell me what is new since yesterday." + WHOLE),
    turn("10:15", "## Needs him\n- cedar: asks\n## At work\n- maple", "Look at the screens of cedar and maple. What do they want from me?" + WHOLE),
    turn("11:30", "## Stopped\n- aspen: finished", "Look at the screen of aspen, and write a brief for a session that makes the 3 slow rules faster, in briefs/aspen.md." + WHOLE),
    turn("14:20", "Nothing has changed.", "Put on the list: move rowan to the new disk by the 8th of January. And what did the 5 screens of this morning have in common?"),
    turn("16:45", "Nothing has changed.", "I am leaving. Say in 5 lines what is open."),
]

def large(late):
    if not late:
        return {n: screen(n, t.split("\n\n", 1)[1].rstrip("\n"), 700) for n, t in SCREENS.items()}
    last = {
        "larch": "● The suite is green on the second machine too: 214 passed.\n> ",
        "birch": "● Merged to main. 3 commits, the suite is green.\n> ",
        "cedar": "● The storage is built. May I delete the old note files?\n  1. Yes\n  2. No\n",
        "maple": "  Running: the login page, second pass\n  last output 1 min ago\n",
        "aspen": "● Rules 12, 30 and 44 are the slow ones: 9 ms each and not 2.\n> ",
    }
    return {n: screen(n + " late", t, 700) for n, t in last.items()}
