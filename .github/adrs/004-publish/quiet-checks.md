# Quiet-machine checks: bench and full battery on main and 0.1

- main: origin/main at fb5798dd61d225df1015fb2df73b34eb8caf8bfd
- 0.1: origin/release/0.1 at 35d31ea6c436c2db47d28337e925f702a58d7921
- Load is the 1, 5 and 15 minute averages from uptime.
- The benches ran at normal priority. Every run started under a 1-minute load of 12. The builds before them went through the load wrapper.
- Checks ran in this order: bench main, bench 0.1, second bench main, second bench 0.1, battery main, third bench 0.1, battery 0.1. No two of these ran at the same time.

## Summary of loads and results

| run | GMT | load before | load after | result |
|---|---|---|---|---|
| bench main, run 1 | 04:11:13 to 04:13:17 | 4.47 7.13 9.08 | 4.42 5.92 8.31 | 14 passed, 1 failed in 124.2 s |
| bench 0.1, run 1 | 04:13:20 to 04:15:25 | 4.47 5.91 8.29 | 3.48 5.03 7.61 | 14 passed, 1 failed in 125.2 s |
| bench main, run 2 (last 12 s beside a build) | 04:15:27 to 04:17:32 | 3.48 5.03 7.61 | 6.89 5.75 7.53 | 15 passed, 0 failed in 124.5 s |
| bench 0.1, run 2 (disturbed by a build) | 04:17:34 to 04:18:36 | 6.89 5.75 7.53 | 5.80 5.73 7.40 | 15 passed, 0 failed in 61.7 s |
| battery main | 04:18:40 to 04:29:40 | 5.50 5.67 7.37 | 3.62 5.42 6.54 | 7 passed, 0 failed in 658.9 s |
| bench 0.1, run 3 | 04:30:51 to 04:32:59 | 2.41 4.67 6.17 | 2.28 3.72 5.56 | 14 passed, 1 failed in 126.7 s |
| battery 0.1 | 04:33:02 to 04:44:02 | 2.28 3.72 5.56 | 1.74 1.99 3.50 | 7 passed, 0 failed in 659.1 s |

## Check 1: make bench on main

### Run 1

2026-12-26, 04:11:13 to 04:13:17 GMT (date -u). Load before: 4.47 7.13 9.08. Load after: 4.42 5.92 8.31. Summary: 14 passed, 1 failed in 124.2 s.

| row | ph | tmux | ratio | expected | was | ph median / p95 | tmux median / p95 |
|---|---|---|---|---|---|---|---|
| echo, 1 pane | 0.15 ms | 0.07 ms | 2.07 | 2x and 0.5 ms | 1.66 | 0.18 / 0.24 | 0.09 / 0.13 |
| echo, 22 panes | 0.14 ms | 0.08 ms | 1.67 | 2x and 0.5 ms | 1.36 | 0.17 / 0.84 | 0.10 / 0.45 |
| wheel through history | 0.41 ms | 2.84 ms | 0.15 | 1x | 0.12 | 0.45 / 0.50 | 3.05 / 3.48 |
| print 200,000 lines, attached | 83.58 ms | 914.17 ms | 0.09 | 1x | 0.11 | 84.17 / 551.59 | 914.33 / 920.67 |
| print 200,000 lines, no client | 72.07 ms | 751.19 ms | 0.10 | 1x | 0.11 | 74.63 / 84.69 | 755.37 / 761.82 |
| switch tab | 0.99 ms | 1.41 ms | 0.70 | 1x | 0.57 | 1.11 / 8.91 | 1.88 / 2.24 |

The bench printed "over the limit, measuring again: echo, 1 pane". MISSED line:

```
echo, 1 pane                     0.15 ms   0.07 ms    2.07       2x   0.5 ms    1.66         0.18 /   0.24       0.09 /   0.13   MISSED: expected at most 2 times tmux
```

### Run 2

2026-12-26, 04:15:27 to 04:17:32 GMT (date -u). Load before: 3.48 5.03 7.61. Load after: 6.89 5.75 7.53. Summary: 15 passed, 0 failed in 124.5 s. Touched in its last 12 seconds: another worker's build ran through the load wrapper from 04:17:20 to 04:18:29 GMT.

| row | ph | tmux | ratio | expected | was | ph median / p95 | tmux median / p95 |
|---|---|---|---|---|---|---|---|
| echo, 1 pane | 0.16 ms | 0.08 ms | 1.98 | 2x and 0.5 ms | 1.66 | 0.19 / 0.25 | 0.09 / 0.11 |
| echo, 22 panes | 0.15 ms | 0.09 ms | 1.61 | 2x and 0.5 ms | 1.36 | 0.18 / 0.85 | 0.11 / 0.44 |
| wheel through history | 0.41 ms | 2.40 ms | 0.17 | 1x | 0.12 | 0.44 / 0.47 | 2.52 / 2.86 |
| print 200,000 lines, attached | 92.27 ms | 914.58 ms | 0.10 | 1x | 0.11 | 100.68 / 567.10 | 915.67 / 944.29 |
| print 200,000 lines, no client | 74.60 ms | 765.63 ms | 0.10 | 1x | 0.11 | 78.27 / 81.21 | 771.00 / 772.43 |
| switch tab | 0.83 ms | 1.26 ms | 0.66 | 1x | 0.57 | 0.93 / 1.80 | 1.48 / 3.08 |

The bench printed "over the limit, measuring again: echo, 1 pane". No line is marked MISSED.

## Check 2: make bench on 0.1

### Run 1

2026-12-26, 04:13:20 to 04:15:25 GMT (date -u). Load before: 4.47 5.91 8.29. Load after: 3.48 5.03 7.61. Summary: 14 passed, 1 failed in 125.2 s.

| row | ph | tmux | ratio | expected | was | ph median / p95 | tmux median / p95 |
|---|---|---|---|---|---|---|---|
| echo, 1 pane | 0.22 ms | 0.10 ms | 2.14 | 2x and 0.5 ms | 1.66 | 0.45 / 1.03 | 0.17 / 0.60 |
| echo, 22 panes | 0.15 ms | 0.09 ms | 1.57 | 2x and 0.5 ms | 1.36 | 0.18 / 0.25 | 0.11 / 0.15 |
| wheel through history | 0.43 ms | 2.94 ms | 0.15 | 1x | 0.12 | 0.66 / 0.98 | 4.56 / 6.52 |
| print 200,000 lines, attached | 83.34 ms | 914.26 ms | 0.09 | 1x | 0.11 | 83.62 / 559.50 | 920.51 / 939.89 |
| print 200,000 lines, no client | 74.66 ms | 743.29 ms | 0.10 | 1x | 0.11 | 75.71 / 86.16 | 747.71 / 751.28 |
| switch tab | 0.89 ms | 1.56 ms | 0.57 | 1x | 0.57 | 2.62 / 5.29 | 4.57 / 6.30 |

The bench printed "over the limit, measuring again: echo, 1 pane". MISSED line:

```
echo, 1 pane                     0.22 ms   0.10 ms    2.14       2x   0.5 ms    1.66         0.45 /   1.03       0.17 /   0.60   MISSED: expected at most 2 times tmux
```

### Run 2, disturbed, not used in the conclusion

2026-12-26, 04:17:34 to 04:18:36 GMT (date -u). Load before: 6.89 5.75 7.53. Load after: 5.80 5.73 7.40. Summary: 15 passed, 0 failed in 61.7 s. Disturbed: another worker's build ran through the load wrapper from 04:17:20 to 04:18:29 GMT, beside most of this run.

| row | ph | tmux | ratio | expected | was | ph median / p95 | tmux median / p95 |
|---|---|---|---|---|---|---|---|
| echo, 1 pane | 0.18 ms | 0.09 ms | 1.99 | 2x and 0.5 ms | 1.66 | 0.21 / 0.28 | 0.11 / 0.14 |
| echo, 22 panes | 0.20 ms | 0.12 ms | 1.68 | 2x and 0.5 ms | 1.36 | 0.24 / 0.31 | 0.14 / 0.17 |
| wheel through history | 0.38 ms | 2.43 ms | 0.16 | 1x | 0.12 | 0.43 / 0.53 | 2.73 / 4.03 |
| print 200,000 lines, attached | 83.86 ms | 914.71 ms | 0.09 | 1x | 0.11 | 92.62 / 542.40 | 916.17 / 916.68 |
| print 200,000 lines, no client | 79.47 ms | 753.84 ms | 0.11 | 1x | 0.11 | 84.96 / 94.30 | 764.68 / 774.80 |
| switch tab | 0.94 ms | 1.27 ms | 0.74 | 1x | 0.57 | 1.04 / 1.35 | 1.53 / 2.35 |

No line is marked MISSED.

### Run 3

2026-12-26, 04:30:51 to 04:32:59 GMT (date -u). Load before: 2.41 4.67 6.17. Load after: 2.28 3.72 5.56. Summary: 14 passed, 1 failed in 126.7 s. A third run, one more than the planned two, because run 1 missed a line and run 2 was disturbed by the build, so there was no clean second reading. In this run the row "echo, 22 panes over 1" read 2.13 x for ph and 4.01 x for tmux, unlike the other runs. The cause is not known.

| row | ph | tmux | ratio | expected | was | ph median / p95 | tmux median / p95 |
|---|---|---|---|---|---|---|---|
| echo, 1 pane | 0.11 ms | 0.05 ms | 2.17 | 2x and 0.5 ms | 1.66 | 0.14 / 0.84 | 0.07 / 0.40 |
| echo, 22 panes | 0.34 ms | 0.29 ms | 1.16 | 2x and 0.5 ms | 1.36 | 0.85 / 1.37 | 0.42 / 0.70 |
| wheel through history | 0.46 ms | 3.23 ms | 0.14 | 1x | 0.12 | 0.88 / 2.36 | 8.22 / 10.75 |
| print 200,000 lines, attached | 83.54 ms | 914.27 ms | 0.09 | 1x | 0.11 | 92.95 / 557.21 | 914.78 / 915.89 |
| print 200,000 lines, no client | 76.58 ms | 732.06 ms | 0.10 | 1x | 0.11 | 76.84 / 79.90 | 735.14 / 738.26 |
| switch tab | 0.90 ms | 1.50 ms | 0.60 | 1x | 0.57 | 2.55 / 10.08 | 4.32 / 7.11 |

The bench printed "over the limit, measuring again: echo, 1 pane". MISSED line:

```
echo, 1 pane                     0.11 ms   0.05 ms    2.17       2x   0.5 ms    1.66         0.14 /   0.84       0.07 /   0.40   MISSED: expected at most 2 times tmux
```

## Check 3: make battery on main

2026-12-26, 04:18:40 to 04:29:40 GMT (date -u). Run through the load wrapper, at low priority. The log shows cargo waiting on the package cache lock at the start, so another cargo process was active then.

| load before | load after | summary | items |
|---|---|---|---|
| 5.50 5.67 7.37 | 3.62 5.42 6.54 | 7 passed, 0 failed in 658.9 s | soak pass, churn pass, faults pass, protofuzz pass, termfuzz pass, inputfuzz pass, restart pass |

No item failed.

## Check 4: make battery on 0.1

2026-12-26, 04:33:02 to 04:44:02 GMT (date -u). Run through the load wrapper, at low priority. The log shows cargo waiting on the package cache lock at the start, so another cargo process was active then.

| load before | load after | summary | items |
|---|---|---|---|
| 2.28 3.72 5.56 | 1.74 1.99 3.50 | 7 passed, 0 failed in 659.1 s | soak pass, churn pass, faults pass, protofuzz pass, termfuzz pass, inputfuzz pass, restart pass |

No item failed.

## What the numbers show

The limit for the echo of one pane is 2 times tmux and 0.5 ms. The recorded baseline ratio (column "was") is 1.66. On main the two readings are 2.07 (over, clean run) and 1.98 (under, touched in its last 12 seconds), so the one clean reading on main is over the ratio limit. On 0.1 the two readings used are 2.14 and 2.17, both over. The disturbed 0.1 run read 1.99 and is not used. All readings are above the baseline of 1.66 and all ph times are under 0.5 ms. The ph time was 0.15 and 0.16 ms on main and 0.22 and 0.11 ms on 0.1, and tmux moved with it (0.07 and 0.08 ms, 0.10 and 0.05 ms). These runs do not show a difference between 0.1 and main: the ratios are within 0.19 of each other, and the absolute times differ more between two runs of 0.1 than between the branches. Both batteries passed 7 of 7.
