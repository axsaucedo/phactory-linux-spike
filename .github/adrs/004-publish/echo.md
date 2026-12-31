# The echo of one pane: why the bench missed its limit

2026-12-26, 04:47 to 05:57 UTC, Apple M1 Max, tmux 3.4. Heads this started from: `origin/main` at aed4ae88, `origin/release/0.1` at fd284006. Both have moved since, by fixes of tests only.

## Verdict

1. It is real and not the load, but most of it is a cost that only the bench pays. Since 62e10489 (25 December, 13:34, "when he is idle every light rests") ph asks what time it is at every key. The runner sets `PH_NOW_FILE` for each daemon, so that a workflow can write the time, and with that variable ph tries to open the file each time. Without the variable, as the owner runs ph, it only asks the clock.
2. ph itself got slower by about 10 to 20 us a key since 23 December (fd7c2bfc), at a median echo of 130 to 160. No single commit did it. It is spread over the frame and the handling of a key.
3. The baseline of 1.66 was not taken on a quiet machine. The build it was taken with (73fe4841) measures 1.92 on this one when it is quiet, because tmux gains more from the quiet than ph: 0.071 to 0.077 ms against 0.095 in the baseline, and ph 0.133 to 0.148 against 0.158. So the real room under the limit of 2 is small, whatever the build.

The bench now runs ph without `PH_NOW_FILE`, and two small things that ph asked at every key or frame are asked once. The limit and the baseline are as they were. "echo, 1 pane" passed in 6 whole benches of 6, at 1.83 to 1.99, once only at the second try.

## How it was measured

The runner's own code for the line, in a scratch build that stops after it: 5 rounds of 100 keys, ph and tmux in turns, normal priority, never beside a build of ours. Each number is the middle of the 5 rounds, and each round is the fast tenth, as the bench judges it. "Load" is the 1-minute average during the rounds. Between builds only the ratio can be compared: the processor's own speed changed by up to 6 times within the hour, for ph and tmux alike, and was slowest when the Mac had least to do (load 1.3: 0.4 ms against 0.2).

Another worker ran test suites from 05:08 to 05:29. What was taken then has a star and was taken again later. No reading of the line had a load over 10; the run with marks, which only splits the core's time into steps, had 14 to 15.

## The commits

| build | UTC | ph ms | tmux ms | ratio | load |
|---|---|---|---|---|---|
| 73fe4841, the baseline's build, 22 Dec | 04:54 | 0.144 | 0.074 | 1.92 | 3.2 to 3.4 |
| fd7c2bfc, the echo spike's fix, 23 Dec | 04:55 | 0.127 | 0.069 | 1.85 | 2.8 to 2.9 |
| the same | 05:37 | 0.123 | 0.064 | 1.76 | 1.5 to 1.6 |
| 390c7952, 24 Dec | 04:56 | 0.162 | 0.091 | 1.77 | 2.6 to 2.8 |
| 5cad1852, the commit before 62e10489 | 05:15* | 0.107 | 0.056 | 1.87 | 2.3 to 2.5 |
| the same | 05:31 | 0.117 | 0.062 | 1.96 | 3.6 to 4.1 |
| **62e10489, lights that rest, 25 Dec** | 05:16* | 0.123 | 0.064 | 1.97 | 2.9 to 3.6 |
| the same | 05:32 | 0.160 | 0.077 | 2.07 | 4.0 to 5.4 |
| 102323b8, 25 Dec | 04:57 | 0.153 | 0.082 | 2.05 | 3.8 to 3.9 |
| a7e4fc08, 26 Dec | 04:58 | 0.171 | 0.080 | 2.15 | 2.9 to 3.2 |
| aed4ae88, main | 04:53 | 0.150 | 0.071 | 2.14 | 3.1 to 3.3 |
| fd284006, release/0.1 | 04:56 | 0.111 | 0.053 | 2.11 | 2.3 to 2.5 |

## What it is

The same binary of main with and without the variable, which shows the file alone:

| main, aed4ae88 | UTC | ph ms | tmux ms | ratio | load |
|---|---|---|---|---|---|
| as the bench ran it | 05:09* | 0.133 | 0.062 | 2.20 | 4.7 to 5.1 |
| without `PH_NOW_FILE` | 05:10* | 0.107 | 0.056 | 1.93 | 4.3 to 5.0 |
| as the bench ran it | 05:33 | 0.088 | 0.041 | 2.19 | 4.0 to 4.3 |
| without `PH_NOW_FILE` | 05:36 | 0.116 | 0.059 | 2.00 | 2.0 |

The path is `Fx::act` in `src/fx.rs`, which calls `auto::now()` for each input of the owner.

The rest was found with the tools of the echo spike (`research/spikes/echo-gap`), which set no `PH_NOW_FILE`. Two builds and tmux in turns, 300 keys, three runs: main is slower than fd7c2bfc by 14 us (10 to 19), 16 (13 to 20) and 20 (15 to 23) at the median. Its trace of the system calls puts that at three steps:

| step, median us | fd7c2bfc | main |
|---|---|---|
| core makes the frame | 40 to 42 | 49 to 51 |
| core decodes the key | 8 to 9 | 12 to 13 |
| pane's reader wakes up | 8 | 10 to 11 |

Marks inside those steps, in a scratch build: 2.2 us in noting that he did something, which looks through the environment for the variable; 3 before the panes are laid out, where each frame worked out ph's folder to see whether it is the staging copy; 5 in the tabs and the tab row (logos, names, scrolling); 2.3 in the timers; 1.3 in the status line; the rest under 1 each.

Ruled out: the client (its steps take the same in both builds), a second write for a key (one frame of 257 bytes in both), the writer thread, and the load.

## What was changed

- `perf:` the name of the time file and whether this is the staging copy are looked up once. In turns against main: 5 us less at the median (3 to 7), 5 (-6 to 16), and 2 more (-3 to 6, so nothing). Three later runs, with the processor at its slowest, show no difference that is outside the noise. It is right to have and small.
- `test:` the bench starts ph with `env -u PH_NOW_FILE`, as it already gives it the owner's size of history. This does change what the bench measures, so it is the one to look at before merging. It takes away a cost that no user has and that the baseline did not have either.

| both changes | UTC | before: ph / tmux ms, ratio, load | after: ph / tmux ms, ratio, load |
|---|---|---|---|
| main | 05:24*, 05:25* | 0.186 / 0.088, 2.11, 5.9 to 6.6 | 0.151 / 0.078, 1.85, 4.4 to 7.5 |
| main | 05:33, 05:34 | 0.088 / 0.041, 2.19, 4.0 to 4.3 | 0.070 / 0.036, 1.92, 3.1 to 3.5 |
| 0.1 | 05:35, 05:35 | 0.181 / 0.083, 2.16, 2.7 to 3.7 | 0.230 / 0.128, 1.90, 2.3 to 2.5 |
| 0.1 | 05:52, 05:53 | 0.421 / 0.213, 2.03, 1.3 | 0.400 / 0.217, 1.82, 1.3 to 1.4 |

Whole `make bench` after the changes, in turns, every one 15 of 15:

| run | UTC | load before | echo, 1 pane | measured again |
|---|---|---|---|---|
| main 1 | 05:38 | 1.5 | 0.30 / 0.15 ms, 1.95 | switch focus |
| 0.1 1 | 05:40 | 1.4 | 0.13 / 0.07 ms, 1.87 | echo, 22 panes; 22 over 1 |
| main 2 | 05:42 | 2.0 | 0.12 / 0.07 ms, 1.88 | nothing |
| 0.1 2 | 05:43 | 1.7 | 0.12 / 0.07 ms, 1.83 | **echo, 1 pane** |
| main 3 | 05:46 | 1.4 | 0.10 / 0.05 ms, 1.99 | attach |
| 0.1 3 | 05:48 | 1.2 | 0.10 / 0.05 ms, 1.90 | attach |

`make lint` and `make test-all` pass on both branches (346 and 275 workflows). On main the first run of the suite had one failure, `n05`, which then passed 3 times alone and in a second whole run; the learnings already have it as one that failed by chance.

## What is left

The line passes with little room, and one bad round can still take it over, as in the second bench of 0.1. For real room the echo spike's finding stands: a key wakes 6 threads or processes of ours and 1 of tmux's, and letting the daemon write to the client's terminal itself is what would change that (31 to 38 us, about 130 lines, a change of the engine). Building with link-time optimisation was tried, since it needs no code: 1.83 against 1.93 in one pair, no difference in three runs in turns, and a build takes 68 to 93 s in place of 38. Not taken.
