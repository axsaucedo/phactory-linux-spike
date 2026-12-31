# Raw measurements

Machine: this Mac (Apple silicon, macOS 27.2), 2026-12-22. One JSON line per result, as the scripts printed them. Where a run shared the machine with a cargo build it says so.

## Level 1 against level 2, one-line change in src/main.rs (measure_l1.py, 10 runs each, alone on the machine)

build = incremental cargo build; swap = from the build's end to the daemon answering with all 3 panes; total = from the edit to that answer. Restart swap includes the harness stopping the old daemon (SIGTERM, then pgrep polling) and the daemon's own shutdown grace for its panes.

```
{"test": "save_to_usable_release_restart", "median_total_s": 5.08, "min_total_s": 4.63, "max_total_s": 5.83, "median_swap_s": 0.803, "max_swap_s": 0.908, "runs": [{"build": 5.03, "swap": 0.796, "total": 5.83}, {"build": 4.17, "swap": 0.793, "total": 4.96}, {"build": 4.26, "swap": 0.826, "total": 5.09}, {"build": 4.26, "swap": 0.829, "total": 5.09}, {"build": 4.23, "swap": 0.781, "total": 5.01}, {"build": 4.19, "swap": 0.791, "total": 4.99}, {"build": 4.62, "swap": 0.803, "total": 5.43}, {"build": 3.89, "swap": 0.74, "total": 4.63}, {"build": 4.17, "swap": 0.908, "total": 5.08}, {"build": 3.84, "swap": 0.818, "total": 4.66}]}
{"test": "save_to_usable_release_reload", "median_total_s": 4.35, "min_total_s": 4.07, "max_total_s": 4.57, "median_swap_s": 0.178, "max_swap_s": 0.214, "runs": [{"build": 4.12, "swap": 0.172, "total": 4.29}, {"build": 4.28, "swap": 0.16, "total": 4.44}, {"build": 4.24, "swap": 0.206, "total": 4.44}, {"build": 4.39, "swap": 0.178, "total": 4.57}, {"build": 4.15, "swap": 0.162, "total": 4.32}, {"build": 4.27, "swap": 0.187, "total": 4.45}, {"build": 4.16, "swap": 0.157, "total": 4.32}, {"build": 3.86, "swap": 0.213, "total": 4.07}, {"build": 4.16, "swap": 0.172, "total": 4.33}, {"build": 4.14, "swap": 0.214, "total": 4.35}]}
{"test": "save_to_usable_debug_restart", "median_total_s": 2.51, "min_total_s": 2.22, "max_total_s": 2.83, "median_swap_s": 1.627, "max_swap_s": 2.01, "runs": [{"build": 0.97, "swap": 1.747, "total": 2.72}, {"build": 0.88, "swap": 1.408, "total": 2.29}, {"build": 0.84, "swap": 1.446, "total": 2.29}, {"build": 0.9, "swap": 1.816, "total": 2.72}, {"build": 0.88, "swap": 1.627, "total": 2.51}, {"build": 0.89, "swap": 1.77, "total": 2.66}, {"build": 0.91, "swap": 1.345, "total": 2.25}, {"build": 0.82, "swap": 1.611, "total": 2.43}, {"build": 0.88, "swap": 1.343, "total": 2.22}, {"build": 0.82, "swap": 2.01, "total": 2.83}]}
{"test": "save_to_usable_debug_reload", "median_total_s": 1.8, "min_total_s": 1.53, "max_total_s": 2.16, "median_swap_s": 0.967, "max_swap_s": 1.3, "runs": [{"build": 0.85, "swap": 1.182, "total": 2.03}, {"build": 0.89, "swap": 0.892, "total": 1.78}, {"build": 0.9, "swap": 1.011, "total": 1.91}, {"build": 0.85, "swap": 0.71, "total": 1.56}, {"build": 0.83, "swap": 0.967, "total": 1.79}, {"build": 1.11, "swap": 0.689, "total": 1.8}, {"build": 0.86, "swap": 0.868, "total": 1.73}, {"build": 0.91, "swap": 1.045, "total": 1.95}, {"build": 0.86, "swap": 1.3, "total": 2.16}, {"build": 0.84, "swap": 0.69, "total": 1.53}]}
```

## What survives (measure_l1.py survival, release build, 3 panes: a shell with 500 rows, a shell running cat, a fake agent started with --session-id; the real client attached on a pty)

```
{"test": "survival_restart", "pane_pids_kept": [false, false, false], "shell_history_same": false, "running_cat_kept": false, "agent_argv_after": [".../target/tools/phfake", "agent", "--session-id", "s-123"], "agent_prog_after": "phfake", "client_alive": false, "clients": 0, "typed_in_gap_arrived": false}
{"test": "survival_reload", "pane_pids_kept": [true, true, true], "shell_history_same": true, "running_cat_kept": true, "agent_argv_after": [".../target/tools/phfake", "agent", "--session-id", "s-123"], "agent_prog_after": "phfake", "client_alive": true, "clients": 1, "typed_in_gap_arrived": true}
```

## Level 2 reload time, same binary (measure_l2.py time_1 and many)

First run alone on the machine:

```
{"test": "reload_ms_1pane_2k_rows", "runs": [66.7, 38.7, 113.0, 62.9, 24.9, 200.2, 87.6, 80.9, 106.1, 29.5], "median": 80.9, "pid_kept": true}
```

Second run, while make_variants.sh was compiling (so these are upper bounds):

```
{"test": "reload_ms_1pane_2k_rows", "runs": [20.3, 53.1, 59.3, 32.3, 35.1, 32.1, 23.5, 17.6, 22.3, 26.6], "median": 32.1, "pid_kept": true}
{"test": "reload_ms_1panes_5k_rows_each", "runs": [27.4, 28.8, 22.9, 22.0, 48.9], "median": 27.4, "pids_kept": true, "history_same": 1, "of": 1}
{"test": "reload_ms_9panes_5k_rows_each", "runs": [33.8, 41.1, 36.3, 48.4, 55.8], "median": 41.1, "pids_kept": true, "history_same": 9, "of": 9}
{"test": "reload_ms_22panes_5k_rows_each", "runs": [54.8, 89.9, 95.3, 82.4, 78.9], "median": 82.4, "pids_kept": true, "history_same": 22, "of": 22}
{"test": "reload_ms_1pane_60k_rows", "rows": 49121, "runs": [50.5, 77.4, 76.9, 60.9, 43.2], "median": 60.9, "history_same": true}
```

(60,000 rows were printed; the 48 MiB cap kept 49,121, and all of them came back identical.)

## The real client attached (measure_l2.py client_gap, 10 reloads, a cat pane, alone on the machine)

runs = ms from the reload request to the client's first output byte from the new daemon.

```
{"test": "client_gap_ms", "runs": [76.0, 27.9, 80.4, 63.7, 38.1, 89.9, 65.8, 24.4, 50.3, 113.6], "keys_typed_during_reload_arrived": "10/10", "client_alive": true, "clients": 1}
```

## Continuous output through 5 reloads (measure_l2.py flood, alone)

perl printing numbered lines, about 15,000 a second, read back from the history after the 5th reload.

```
{"test": "continuous_output_5_reloads", "lines_seen": 35356, "first": 0, "last": 35355, "discontinuities": []}
```

## Full-screen programs (measure_l2.py fullscreen, alone)

Cells, styles and cursor from replaying the pane's redraw into a fresh terminal (`ph screen-text`), before and after one reload. "primary_after_quit" is whether the shell's line printed before the program started is back on screen once the program quits.

```
{"test": "fullscreen",
 "phfake_editor": {"cells_same": true, "cursor_same": true, "modes_before": "alt=0 mouse=0 paste=0 focus=0 kitty=0", "modes_after": "alt=0 mouse=0 paste=0 focus=0 kitty=0", "ms": 70.6},
 "phfake_keys": {"cells_same": true, "cursor_same": true, "modes_before": "alt=0 mouse=0 paste=1 focus=0 kitty=1", "modes_after": "alt=0 mouse=0 paste=1 focus=0 kitty=1", "ms": 14.2},
 "vim": {"cells_same": true, "cursor_same": true, "modes_before": "alt=1 mouse=0 paste=1 focus=1 kitty=0", "modes_after": "alt=1 mouse=0 paste=1 focus=1 kitty=0", "ms": 82.3, "keys_after": true, "primary_after_quit_has_line": false},
 "less": {"cells_same": true, "cursor_same": true, "modes_before": "alt=1 mouse=0 paste=0 focus=0 kitty=0", "modes_after": "alt=1 mouse=0 paste=0 focus=0 kitty=0", "ms": 33.7, "primary_after_quit_has_line": false}}
```

## Failure cases (measure_l2.py failures; variants from make_variants.sh; crash_aftermath.py)

Each variant run: a shell pane running `sleep 1000`, the real client attached, then a reload into the variant binary. The handover times of 240 to 890 ms in these lines include the first launch of a freshly built binary.

```
{"test": "fail_missing_binary", "reply_ok": true, "daemon_same": true, "pane_pid_same": true, "pane_works": true, "stderr": "ph: reload to /nonexistent/ph failed, going on: cannot run /nonexistent/ph: No such file or directory (os error 2)"}
{"test": "fail_not_ph", "reply_ok": true, "daemon_same": true, "pane_pid_same": true, "pane_works": true, "stderr": "ph: reload to /usr/bin/false failed, going on: the new build cannot read the handover (exit status: 1)"}
{"test": "variant_add-field-default", "daemon_up": true, "pane_pid_same": true, "pane_prog": "sleep", "client_alive": true, "stderr_tail": ["handing over to .../add-field-default/ph after 617 ms"]}
{"test": "variant_add-field-no-default", "daemon_up": true, "pane_pid_same": true, "pane_prog": "sleep", "client_alive": true, "stderr_tail": ["reload to .../add-field-no-default/ph failed, going on: the new build cannot read the handover (exit status: 1)"]}
{"test": "variant_remove-field", "daemon_up": true, "pane_pid_same": true, "pane_prog": "sleep", "client_alive": true, "stderr_tail": ["handing over to .../remove-field/ph after 582 ms"]}
{"test": "variant_handover-v2", "daemon_up": true, "pane_pid_same": true, "pane_prog": "sleep", "client_alive": true, "stderr_tail": ["reload to .../handover-v2/ph failed, going on: the new build cannot read the handover (exit status: 1)"]}
{"test": "variant_handover-v2-unchecked", "daemon_up": true, "pane_pid_same": false, "pane_prog": "bash", "client_alive": true, "stderr_tail": ["handing over to .../handover-v2-unchecked/ph after 241 ms", "ph: handover format 1 is not ours (2); restarting the panes instead"]}
{"test": "variant_proto-3", "daemon_up": true, "pane_pid_same": true, "pane_prog": "sleep", "client_alive": false, "client_said": "...speaks 3). Stop it with `ph kill-server` (forgets the layout), or with `pkill -TERM -f \"ph daemon\"` ..."}
{"test": "variant_crash-at-start", "daemon_up": false, "pane_pid_same": false, "client_alive": true, "stderr_tail": ["thread 'main' panicked at src/server.rs:56:29:", "spike: crash while taking over"]}
crash_aftermath.py: {'daemon_after_crash': False, 'pane_pids_alive': [True, False]}   # the shell survived as an orphan, the agent died
crash_aftermath.py: {'restarted_layout': [('p1', 'sh', '/bin/sh'), ('p2', 'phfake', 's-9')]}   # the next normal start restores the layout
```

## Checks

- `make test`: 59 passed in 32.0 s on main's workflows with the level 2 code in; 60 passed in 33.2 s with x01-hot-reload added (x01 alone: 193 ms).
- `make lint`: clean.
- `make battery-quick` with the level 2 code in: 7 passed in 97.4 s. On the final code: one run with 6 passed and the soak failed on memory growth (rss_mb_mean_q2_q4 [32.6, 78.6], fds [76, 76]), then a rerun with 7 passed in 97.9 s (rss_mb_mean_q2_q4 [68.1, 56.5]). The soak does not reload.
