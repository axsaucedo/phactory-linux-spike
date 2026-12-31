# Why the Mac could not open a terminal, 2026-12-24

Second task, analysis on the morning after. Model: Opus 5.6 (claude-opus-5-6). Nothing was reproduced, on purpose: a second hang would have cost every open session.

## In plain words

Every terminal has an entry in the folder `/dev`, such as `/dev/ttys042`. When the main program in a terminal ends, macOS takes the terminal away from everybody: it marks the entry as "being removed", waits until nobody is using it, and removes it.

At 00:23:58 our churn test closed a pane, and macOS began that removal. By its count somebody was still using the entry. We can find nobody who was. So it waited for ever, and the entry stayed marked "being removed".

A new shell asks "what is the name of my terminal?". macOS answers by looking at the entries in `/dev` one by one. When it came to the marked entry it waited for the removal to finish, which never happened. So new windows stayed empty, `ls /dev` hung, and terminals that were already open kept working. Only a restart clears it.

This is a fault in macOS. Our test ran into it by closing panes about 900,000 times; ph did nothing a terminal may not do.

## The evidence

macOS wrote a hang report about Ghostty before the restart, with the kernel stack of every thread on the machine (a `.hang` file in `/Library/Logs/DiagnosticReports`). The two stacks that matter are in `pty-hang/stacks.txt`. The kernel file on disk has the same UUID, so I could name the frames from its own code with `pty-hang/kernel-frame.py`.

- **The stuck program** (phfake, pid 77986) sits in: process exit, `vn_revoke`, and a sleep whose label in the kernel is `vnode_drain`. That sleep has no time limit and no signal ends it. It last ran 23,803 s before the report, at 00:23:58.
- **Ten others** wait in the lookup of a `/dev` entry: `ls`, a `login` (a new window) and eight `ps`. The first is a `ps` in a shell script at 00:30.
- **What it waits for**: `vnode_drain` waits until the entry has one short-term user left, itself. Each user wakes it when it leaves.
- **Nobody was that user.** Of 4,962 threads, only phfake went to sleep between 00:23:35 and 00:30. So the use was not held by a program asleep. It was miscounted or never given back inside the kernel, or held by something that is not a thread.
- **It was opening and killing.** ph's log of that second has 347 events: a pane opened, and killed about 1 ms after its program had started, over and over.

## What it was not

- **Not output that nobody read.** An exiting program does wait for its last output to be read, also without a limit, and that is a known way to get stuck in the same state `?Es`. But this kernel does that wait before the revoke, and phfake was past it. Also, our daemon ended at 00:24:09, which closed its side of the terminal and would have ended that wait.
- **Not the order in which ph closes things.** ph's side of a pane is `/dev/ptmx`, another entry. What ph does there cannot hold the count of `/dev/ttysNNN`.
- **Not the short time before SIGKILL.** The program was already exiting from the SIGHUP.

## How sure this is

- **Certain**, from this kernel's own code and stacks: which wait, that it has no limit, that it began at 00:23:58, and that the others queued behind it.
- **Not known**: what took the last use and did not give it back. This needs Apple.
- Apple has not published the source of this kernel (xnu-13432.61.2). I read 12377.121.6, of macOS 26. The code here has changed since, in just this place: from 12377.61.12 on, the revoke of a terminal has an extra wait that earlier ones lack, and process exit in 13432 releases the terminal differently.
- Last night's notes say that programs in new terminals never finished exiting. The hang report shows only the one program stuck in exit; the others were waiting on the lookup.

## Others who saw it

- **The same end, with a cause that is not ours**: [kitty issue 10741](https://github.com/kovidgoyal/kitty/issues/10741), macOS 15.8.1, October 2026. One `/dev/ttysNNN` "half-revoked", and every `login` and `zsh` waiting on it. They call it "most likely a kernel deadlock", not reproduced. Their [write-up](https://github.com/renchris/claude-infrastructure/blob/9a9c67ce8186d6206d48eca26abf8528d03e05ac/docs/research/incident-2026-10-25/RCA.md) says that the missing use was a second program, asleep while opening the terminal by name. We had no such program. So it is older than macOS 27, and there may be more than one way into it. They were reporting it to Apple; no number is given.
- **The same hang, no cause**: [fish issue 12506](https://github.com/fish-shell/fish-shell/issues/12506), macOS 26.4 beta: shells hang at start in the same lookup.
- **Another fault with the same `?Es`**: exit waiting for unread output, for example [omnigent 14232](https://github.com/omnigent-ai/omnigent/issues/14232). Closing the other side frees it, and `/dev` keeps working.
- Nothing found for tmux, Ghostty, WezTerm, Alacritty or node-pty. One Apple forum thread (769609) could not be read.

## How likely it is for the owner

Before it happened, the night's tests had opened and closed about 900,000 panes: 565,000 by churn, 89,000 by the restart part, 124,000 by my restart loops, and about 100,000 by the fuzzers (that last one is an estimate). About 400,000 more came after it without a second one. For somebody who opens 50 panes a day that is once in many decades. One event is thin: with bad luck the true rate is about 1 in 235,000, once in 13 years. Real panes also live for minutes, not for 1 ms, on a machine that is not at load 30. Against that, real shells use their terminal more than phfake does, so the number is a guide and not a promise. tmux and every other terminal end programs through the same code.

## What changed

- **ph: nothing.** I looked for a change that makes this less likely and found none that the evidence supports. Reading a pane to its end before letting go of it is tidy, but it is about the other wait. tmux does less than we do: it closes its side at once and lets macOS send the hangup.
- **The battery** opens far fewer panes: churn 320 instead of 1,600, the restart part 20 rounds instead of 50. A run opens at most 2,000 (`MAX_OPENS`), also with `--for-seconds`. If a closed pane's program has not ended after 10 s, the whole run stops and says so. Last night that would have ended the run at 00:24 with one stuck program, and the cap would have ended it hours before. Churn's limit on memory went from 30 to 10 MB, because fewer panes leak less.

## Worth considering

- **ph could say it.** When a closed pane's program is still there 10 s after SIGKILL, the status line could say: "a program is stuck in macOS; new terminals may hang; restart when it suits you". It is a small feature, and not decided.
- **Report it to Apple** with Feedback Assistant, attaching the `.hang` file and the report of the stalled shutdown. They list every program that ran, so that is for the host user to decide.
- `ph` itself asks for its terminal's name when it attaches (`ttyname` in `src/client.rs`), so in this state a new `ph` would hang too, like any shell.

## Review card

**Why the Mac could not open a terminal.** A fault in macOS that our overnight tests ran into. When the program in a terminal ends, macOS removes that terminal's entry from `/dev`. At 00:23:58 one such removal got stuck, after about 900,000 panes opened and closed by the tests. Every new shell looks through `/dev` for its own name, came to the stuck entry and waited behind it. We know this from the report macOS wrote before the restart. Why macOS lost count we don't know; kitty users saw the same end on macOS 15. Normal use closes far fewer panes, so we expect you never to see it, but we can't promise it. Nothing in ph changes, since nothing we could change touches this. Our tests now open hundreds of panes and stop at the first program that does not end.

If it ever comes back: a new window stays empty while the open ones work, and `ls /dev` hangs. Save your work and restart.

Your pick:

- [warn] ph says so in the status line when a program gets stuck like this (recommended, small)
- [leave] Leave ph as it is
- [apple] Also report it to Apple. The report lists every program that was running, so it goes out only if you send it.
