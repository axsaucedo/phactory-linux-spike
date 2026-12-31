# Working in phactory

phactory is the Phantom Factory, a factory of agent sessions that runs in your terminal (command `ph`); the phantom is the one session that is always there, from which you run all the others, and the mascot is a friendly ghost.

- **Keep it simple.** Do the simplest thing that works: no frameworks, no abstractions for a future nobody asked for, no configuration systems. Fewer files and fewer lines win. If you reach for machinery, write down the simpler option you rejected and why.
- **Read the decisions first, and only the ones you need.** `adrs/README.md` is the index: read it, then the one area file for what you are changing (`engine.md`, `client.md`, `agents.md`, `verification.md`), not all of them. The design record behind them, `.github/adrs/001-agentic-multiplexer/`, is for when you need to know why a decision was made. Build only what your task names. `docs/protocol.md` is the daemon's contract; change it in the same commit as the behaviour.
- **Use the knowledge base when it applies.** Only before building a feature that another tool already has: read that tool's page in `kb/` (found through `kb/index.md`), and update the page when you learn something durable.
- **Tests are workflows.** A test is a `.wf` file in `tests/workflows/` that runs against the real `ph` binary, with `phfake` standing in for agents and editors, and checks state after every step. No unit tests of one function in isolation, unless something must be pinned as a design decision, and then the reason goes in a comment at the top of the test (see the one in `src/vt.rs`). A new feature arrives with workflows that fail before it and pass after.
- **Never weaken, skip or delete a workflow to make it pass.** If you think one is wrong, say so and leave it.
- **Commit eagerly.** One logical change per commit, as soon as it works and its checks pass. Conventional subject (`feat:`, `fix:`, `test:`, `refactor:`, `docs:`, `chore:`, `build:`) and a body that says why and how it was verified.
- **Be efficient with checks.** While you work, run `make fast`: it builds in seconds, chooses the workflows that your change touches and plays them (`ONLY=q` plays those that start with q). When something fails, run that one workflow again until it is mended, not the whole suite. Before you hand a change in, and not for every commit: `make test` and `make lint` (clippy with warnings as errors).
- **Before a merge, everything once:** `make test-all` (2 to 3 minutes), `make lint`, and for a change to `src` also `make battery` and `make bench-quick` (seconds each). The run of `make test-all` that counts is one in the main checkout itself, after the merge: a workflow has depended on the length of the checkout's path before. If it fails there, mend that one and run all once more.
- **Timed runs at normal priority.** Builds, the suite and lint go through `ph heavy`, since the Mac is shared. A bench never does, nor through a script like it: macOS then stretches ph's wait between frames from 8 ms to about 40 ms, and the bench fails on a ph that is not slower. One at a time, on a calm machine.
- **Drive ph as the skill says, in tests and tools too:** start sessions together and wait once, no sleeps between commands, several panes in one call where a command takes them.
- **Say what was run.** A report says three things apart: what you ran, what you only read, and what nobody ran. A number that was worked out and not measured is called so.
- **Look before you show.** A page or picture that a script made, and a command you give the host user to run, is opened or run and checked before they are pointed at it. What is missing, refused or simplified stands at its top.
- **Their words are kept, outside of this repository.** When the host user gives notes, they go word for word into `~/.ph/phantom/`, and each thing they ask onto the list of what is owed, before anything else is done with them. A proposal is written from that list, never from memory. Here, in code, tests, records and commits, stands what was decided in plain words, with no sentence of theirs and nothing about their own setup, projects or pages: this repository is published.
- **Learnings.** Append what surprised you, broke, or would change a decision to the current phase's file in `.github/adrs/001-agentic-multiplexer/learnings/` (now `phase-1-learnings.md`), one dated line each. If a finding invalidates an ADR or the plan, stop and say so.
- **Machine safety.** Temp files go in `./tmp` (gitignored). Test sockets live at `~/.ph-*` because of the 104-byte socket path limit; remove them and stop every process you start. A process is stopped only by a pid that the test or tool recorded when it started it, never by its name or a pattern, also inside workflows and scripts; `make lint` and the runner refuse a line that does. Never touch the host user's tmux, terminal, shell rc or agent settings. A tool that is not ours is never installed or run from a pane of ph: a kill of the terminal from outside takes every session with it. Such a run happens outside ph, in a container where it can, and the host user says how. A workflow file for GitHub Actions may start only by hand (workflow_dispatch), never by a push, a pull request, a tag or a clock.
- **Writing.** No hard-wrapped Markdown, short plain sentences, no em-dashes, straight quotes. Code comments say why, not what.

## Commands

Run everything through `make`; `make` alone lists the targets.

- `make setup`: fetch the pinned libghostty-vt and md-editor into `deps/`, and the crates. `build`, `test` and `lint` run it on a fresh clone.
- `make build`: `target/release/ph`. `make install` copies it to `~/.local/bin`, with the helper and `md-editor` in `~/.local/share/ph`. `make upgrade` then does again what `ph setup` did and restarts the host user's running ph (`ph restart`), so only they run it, or a session that their mandate names, after the other sessions have committed.
- `make test-all`: every workflow in `tests/workflows/` plus the 2 unit tests and those of the diagram engine, 10 workflows at once (2 to 3 minutes). A merge needs it. `make test` leaves out what passed before with this very ph and is unchanged, and says how many. `make test-quick ONLY=q` runs only the workflows whose names start with `q` (`ONLY=q,p0` for more). `make lint`: clippy, the module graph, the skill and no kills by name.
- `make dev-reinstall`: put this build beside `ph` as `ph-dev`, write its shader, prompt and Ghostty file to `~/.ph-dev`, and restart the staging copy. `ph --dev` then opens it in a Ghostty window of its own, next to the host user's real `ph` and apart from it, so a build and its look can be tried without stopping their sessions; `ph --dev ls` and other commands open nothing. Only they run it. `PH_DEV_DRY=1` prints the `open` command instead.
- `make helper`: `φactory.app`, which shows the notifications, from the crate in `helper/`. `make install` ships it beside `ph`. `ph setup` signs and installs it, with the host user's keychain, so only they run that. Notifications never go to their screen from a test: `PH_NOTIFY_DRY` sends them to a file.
- `make editor`: `md-editor`, which shows the pages of `ph view` and `ph edit`: a project of its own, fetched into `deps/` and built at the commits that the top of the `Makefile` pins. What is wrong in the editor itself is mended there, and then the pin is moved.
- `make floor`: the Phactory Floor, the plugin behind `ph set panel=floor`: a project of its own, fetched into `deps/` at the commit that the top of the `Makefile` pins, built with the md-editor that is there, and put into `shipped/floor`. `make install`, `dev-reinstall` and `dist` run it. The pin is a commit of the public repository, whose history is not that of a local checkout. Where it cannot be read, as without a network, it is left out in one line and nothing fails, so no test may need it.
- `make battery`: the robustness battery, 7 parts side by side, in seconds.
- `make crash`: ph killed about 100 times at random moments with 22 fake agents in turns, and each time everything back and each cut turn told to go on once. It prints its seed, and `SEED=N` runs one again.
- `make bench-quick`: speed in seconds, after each change: the work that ph does for a key, a tab or a flood, against fixed limits. A busy Mac doesn't matter.
- `make bench`: only before we publish: speed against tmux and then `bench-drive`, a minute and a half together, failing on what the host user expects (`adrs/verification.md`) and on a regression. `make bench-update` rewrites the baseline, and the commit that does so says why.
- `make bench-drive`: the second half of `make bench`, alone: how fast an agent can open, arrange, tell, read and wait for 15 panes, with limits on time and on the number of programs and requests. `make bench-drive-table` shows where the time goes.
- `make skill`: write `skills/ph/SKILL.md` again, after a change of `src/skill.md`; `make lint` fails when it is stale. A new command goes into `rows::COMMANDS` first, or ph does not run it; `ph help` is made from that table, and its line there is the first sentence of the text, so keep that short.
- `make agents-real`: the questions of the real Codex, Copilot and Claude Code answered on cards, in a ph of its own with a scripted model. No login and no cost. Run it after a change of what ph knows of their questions, and note the versions that passed in `docs/agents-support.md`.
- `make skill-eval`: small tasks for a model with only the skill, in a ph of its own. It costs tokens, so only when a person asks.
- `make ffi`: regenerate `src/vt/ffi.rs` after moving to a new libghostty-vt release; read the diff.
- `make clean`: remove build output and test leftovers.

## Architecture

- `adrs/` is the current architecture and the single source of truth. Read `adrs/README.md` first.
- A change that alters a decision updates its file in `adrs/` in the same pull request, and the description names the file and decision.
- If `adrs/` disagrees with the code, the code wins: fix the file in the same change.
- A change that adds, removes or changes a feature updates `adrs/features.md` in the same change. A change to the module graph regenerates it with `make modgraph`, and the commit says why.
- `.github/adrs/001-agentic-multiplexer/` is the design record of how decisions were reached. Do not rewrite it to match the code.

## Agent instruction files

- `.github/copilot-instructions.md` is the one real file. `CLAUDE.md` and `AGENTS.md` at the root are symlinks to it.
- Only ever edit `.github/copilot-instructions.md`. Path-scoped rules, if any are added, go in `.github/instructions/<name>.instructions.md` with the same globs in `applyTo:` and `paths:`, symlinked from `.claude/rules/<name>.md`.
