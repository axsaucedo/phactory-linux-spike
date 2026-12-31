# Work that was built and not taken

Each folder here is a branch that did not make it into ph. Its commits are in main's history through the merge of its folder, so nothing is lost when a branch goes. The last commit of each branch put the code back to what main had, which is why main's code did not change.

In a folder: `README.md` says what it was, why it was not taken, what it measured and taught, and lists its commits. `code.patch` is the whole change against the commit it started from.

| Folder | What it was | Why not |
|---|---|---|
| `hot-reload-spike` | The first measurement of upgrading ph without losing sessions | A spike; both later builds were written afresh |
| `reload-full` | `ph reload` handing over everything, 1,143 lines | Three times the size the owner was told; cut down |
| `reload-small` | `ph reload` handing over only the panes, 440 lines of code | The owner decided not to integrate it: `ph --dev` covers trying a build |
| `agent-logos-2` | The playable spike for a mark per agent tool | It was for picking; the feature was built afresh on main |
| `perf-100x-a` | How much faster drawing can get, first answer | Findings for a decision that is still open |
| `perf-100x-b` | The same question, second answer | Findings for a decision that is still open |
| `rich-view` | Four ways to show a rendered page in a popup | Its winner was rebuilt as `ph view`; the WebKit route for HTML waits |
| `link-open` | ph opening a link itself: alt+click, a folder in Neovim, a file in `ph view` | In the backlog: taken up if Ghostty's shift+cmd+click and its question get in his way |
| `libghostty-rs-port` | ph on the community wrapper in place of its own binding | Decided against on 2026-12-25: about 665 hand-written lines saved, for a moving dependency. `adrs/engine.md` says when to look again |

To record another: `tmp/archive-branch.py BRANCH SLUG NOTEFILE` did these (it is a local helper and not in the repository; the steps are in the commit "chore: ... is not taken" of any folder here).
