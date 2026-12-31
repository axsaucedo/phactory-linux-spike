# Proposed plan: plugins, built and proven

2026-12-25. **Approved by the owner on 2026-12-25, together with the ADR.** He adds: "I want this to be built with the real usecases as integrated to verify." Nothing goes into `release/0.1`. I do not merge: the phactory creation session does, from the branch I report.

The spike patches show the size. The code is written anew on today's `main`, since from the third patch on they clash with it.

## Pull request 1: command, key, view, kind of file

`ph NAME`, `key`, `view`, `opens`, `ph plugins`, `--env`, and the guard on focus and popups. Measured in the spike: 207 lines. New since then: `opens`, `ph plugins` and the view that opens once, my estimate 100. In a folder `plugins/` of this repository: `worktrees`, `disk` and `models`, each only a manifest, and the page for authors as `docs/plugins.md`.

## Pull request 2: the feed

Sidebar line, rows, status text, events with the fields of `ph ls --json`, `feed =` started by ph, opened rows saved, and the name that an agent reports. Measured: 323 lines, and a few more for the name. New: starting it and saving rows, my estimate 80. With it comes the plugin `detached`, on made-up sessions.

If either grows past one and a half times its number, I stop and say why.

## How it is verified

1. **Workflows first.** Each piece has a workflow that fails before it and passes after. The nine of the spike are the start. New ones: a broken manifest, a key that is taken, a hanging command, a feed that floods, one that is killed, one that ends at once, a restart of ph with an open row, `opens` with and without the program installed.
2. **The real programs, and this decides whether a pull request is done.** `wtt`, `disk-usage`, `e3d`, `ph-view` and, as soon as its first version is there, `e2d` with its projects run as plugins in a ph of my own with a throwaway home: repositories made for the test, a small folder, a sample model. In a popup, a split and a tab, and in a small window.
3. **Someone who tries to break it.** After each pull request a fresh worker gets only the page and the binary, and the task to make ph hang, lose his focus or leave something behind.
4. **Fresh agents again.** Three new tasks from `docs/plugins.md` with Sonnet 5.6, at most 40 tool calls or 20 minutes each. Done when all three work and none names a wrong line on the page. At most two rounds, so six runs. A try cost about 0.40 dollars at list price.
5. **The gates.** `make test-all`, `make lint` and `make bench` before each report, and `make battery` once at the end. Speed must not get worse with ten plugins installed and one feed running.

## Who does what

One Opus 5.6 worker builds, one pull request at a time, in a worktree of its own. A second one only breaks. I read every diff, run the gates myself and drive each plugin by hand. Reports say what I ran, what a worker said, and what nobody ran.

## What stays his

- Putting plugins, and the programs they need, into his own `~/.ph`. I give him the lines to paste.
- How it looks in his real Ghostty window. No test shows that.
- Downloads: none are planned.
