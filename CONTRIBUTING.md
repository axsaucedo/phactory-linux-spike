# Contributing

Thank you for looking into ph. This page is what you need to change it. The rules for agents that work here are the same and are in `.github/copilot-instructions.md`.

## Before you start

- A bug: open an issue with what you did, what you saw and what you expected. [Troubleshooting](docs/troubleshooting.md#nothing-here-fits) says what to add.
- A new feature: open an issue first and wait for an answer. ph stays small on purpose, and a good idea may still not fit.
- Read [`adrs/README.md`](adrs/README.md), then the file for the area you change. The files in `adrs/` say how ph is built now, and why.

## Build and try

You need what the [README](README.md#install) lists.

```sh
make            # every target, one line each
make build      # target/release/ph; the first time it fetches libghostty-vt and the crates
```

To try a build beside the ph you work in, `make dev-reinstall` and then `ph --dev`. It opens a second Ghostty with that build, which has its own shader, prompt, tabs and settings in `~/.ph-dev`. `ph --dev ls`, and any other command after `--dev`, asks that copy from where you are. After a change, `make dev-reinstall` again: an open window of the copy comes back with the new build.

## Test

```sh
make test-quick ONLY=q  # the workflows whose names start with q, while you work
make fast               # those that your change touches, in seconds; make fast-map once before, which takes minutes
make test               # those that have not passed with this very build, seconds to half a minute
make test-all           # every one, before a change is merged
make lint               # clippy with warnings as errors, the module graph, and the skill
make battery            # abuse for 11 minutes, before a larger change is merged
make bench-quick        # the work that ph does for a key, a tab or a flood, in seconds; also on a busy machine
make bench              # before we publish: speed against tmux and of driving ph from a program, a minute and a half; not at low priority
make shader-check       # after a change of the shader; it installs Python packages in tmp/venv
```

The tests also need `python3`, `git`, `zsh`, `fzf` and `tmux`. They run their own daemons and never use yours.

**Tests are workflows.** A test is a text file in `tests/workflows/`: steps against the real `ph`, with stand-ins for agents and editors, and what must be true after each. The steps are listed at the top of `tools/runner/src/bin/runner/wf.rs`. There are no unit tests of single functions, with a few exceptions that [`adrs/verification.md`](adrs/verification.md) explains.

- A new feature comes with a workflow that fails before it and passes after. So does a fix.
- Never weaken, skip or delete a workflow to make it pass. If you think one is wrong, say so.

## Keep it simple

Do the simplest thing that works. No frameworks, no abstraction for a future that nobody asked for, no new dependency without a reason in the pull request. Fewer files and fewer lines win. If a simpler way did not work, write down which and why.

## Commit and send

- One logical change for each commit. The subject begins with `feat:`, `fix:`, `test:`, `refactor:`, `docs:`, `chore:` or `build:`, and the body says why and how you checked it.
- A change of a feature changes [`adrs/features.md`](adrs/features.md) in the same pull request. A change of a decision changes its file in `adrs/`. A change of what the daemon speaks changes [`docs/protocol.md`](docs/protocol.md).
- `make test-all` and `make lint` pass before you send it.
- Write short plain sentences. No hard-wrapped Markdown, straight quotes, and `-` in place of long dashes.

**If an agent wrote it, say so.** Much of ph was written by agents, and such contributions are welcome. Say in the pull request which parts an agent wrote and with which tool. You answer for the change as if you had typed it: read it, run it, and be able to explain it.

By contributing you agree that your work is under the licence of the project, Apache-2.0.
