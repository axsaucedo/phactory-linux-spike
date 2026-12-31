# Phase 2 of plugins: other people write them, and you can take one safely

**Proposed on 2026-12-26, and nothing of phase 2 is built.** It answers your question "so this is phase 1, what is phase 2?" and your word that other people writing plugins is the whole point. "You" is the owner of ph, and "I" is the agent that built the plugins.

## 1. The idea

**Phase 1 is plugins for you and your agents. Phase 2 is plugins from strangers.** What a plugin can do hardly changes. What is new is everything around it: getting one, knowing what you take, keeping it up to date, and getting rid of it.

![What is there and what comes, in order](../pictures/phases.png)

```mermaid
flowchart LR
    built["Built<br/>commands, keys, views, feeds"]
    now["Being built now<br/>test, restart, who waits"]
    add["1. Add and remove<br/>with the page and your yes"]
    update["2. Update<br/>shows what changed"]
    authors["3. For authors<br/>a start, a test, a promise"]
    list["4. A list to find them"]
    built --> now
    built --> add --> update --> authors --> list
    now -->|the test of a plugin is what an author has to bring| authors
```

| | State |
|---|---|
| A plugin has a command, a key, a view, a kind of file, a feed with lines and rows | Built, and in the staging copy for your review |
| `ph plugins` says what each one does and what is wrong with it | Built |
| A plugin carries its own test, ph starts an ended feed once more, a feed hears who waits | Yes from you on 2026-12-26. Built with their tests, on a branch that waits to be merged |
| One thing that floats over the panes | Yes from you, for the session that builds ph. When is open |
| Taking a plugin from somebody else | **Phase 2, this page** |

## 2. What you would do

```sh
ph plugins add github.com/NAME/ph-mascot     # fetches it, shows the page, asks
ph plugins update                            # what is new in each, and asks
ph plugins remove mascot
```

![From an address to a plugin that runs, and out again](../pictures/install.png)

```mermaid
flowchart TD
    address["Its address<br/>a git repository"]
    copy["A copy, set aside<br/>nothing in it has run"]
    page["One page<br/>what it is and what it does"]
    you["You<br/>read, then type its name"]
    runs["The plugin runs<br/>with all your rights"]
    gone["Gone again<br/>ph plugins remove"]
    changed["A file has changed<br/>it does not run"]
    address -->|copy| copy -->|show| page -->|opens over your tab| you -->|yes| runs
    runs --> gone
    runs -->|at each start: is it still what you read?| changed
    changed -->|the page again, with what changed| you
```

**The page before the yes** would look like this. The words are a draft:

```
mascot    a ghost over the window that says who waits for you
from      github.com/NAME/ph-mascot, version of 26 December, 41c9e02

It will run as you. It can read, change and delete whatever you can,
and use the network. ph cannot hold it back. Nobody has checked it.

all the time   ./feed       starts with ph
when you ask   ./mascot     ph mascot
on a key       ./waits      C-a G   (free)
needs          python3 (there), swiftc (there)
files          4 programs, 340 lines to read; 24 pictures
its test       has one; it runs only after your yes

r  read the programs     a  have an agent read them
Type mascot to add it, or Escape
```

## 3. The big decisions

**1. It is fetched from any git address. There is no store of ours.** Whoever can put a folder on GitHub can publish, and you can take one from a repository that only you can reach too. *What lost:* a store that we run. It would look safer, and somebody would have to check every plugin and every update, which is work without end.

**2. ph warns, and does not pretend to protect.** A plugin runs as you. *What lost:* locking it in, so that it sees only its own folder. The useful ones, such as `worktrees` and `disk`, must read all your folders and start other programs. So nearly every plugin would ask for everything, and you would learn to say yes. If a plugin should never touch your Mac, it needs another machine and not another question.

**3. Your yes is for exactly the files that you saw.** ph keeps a fingerprint of all of them and compares it before it starts anything. If one has changed, the plugin stays off until you have seen the page again. *What lost:* a yes to the list of commands. We tried that in herdr, a program close to ph: after the yes I changed the script behind a command, and it ran without a word. The fingerprint took 8 to 63 thousandths of a second in our trials.

**4. The yes is typed by a person, in ph.** An agent may suggest a plugin, and then the page opens for you. It cannot answer it through ph. *What lost:* a `--yes` for scripts. An agent that reads "install this" on some web page would then do it.

**5. Nothing runs while it is added.** No build step and no install script. A plugin that must build something does it when it first runs, after your yes. *What lost:* a `build` line, as herdr has it. Then a stranger's code runs at the moment you have understood it least.

**6. Updates come when you ask, and show the difference.** You see which files changed and the changed lines, and say yes again. *What lost:* updates by themselves. A good plugin whose author loses an account would reach you overnight.

**7. Your own plugins stay as they are.** What you or your agent put into the folder by hand is not asked about, else each change while writing one would need a yes. `ph plugins` says of each whether it is yours or from an address.

**What a yes does not cover:** what a plugin downloads later by itself. The page of rules for authors forbids it.

## 4. Removing one

`ph plugins remove NAME` ends its feed, takes its lines, rows and key away, closes its views and deletes its folder. What the plugin had saved for itself stays, and ph says where and how to delete it too. In tmux we saw keys and status texts stay behind after a removal. In ph they hang on the folder and the running feed, so they cannot.

## 5. How you find one

**A page with a list:** one line for each plugin, with its name, what it does, a picture, its address and what it needs. It lies in ph's own repository, and an author asks to be added with a pull request. `ph plugins find WORDS` searches it. Being on the list means that it could be added and its test passed on that day. It does not mean that it is safe, and the page says so.

*What lost:* finding everything on GitHub that carries a certain label, as herdr does. It needs no work from us. But anybody could then stand beside the real `mascot` with a false one, and nothing tells them apart.

## 6. What an author must provide

| What | Why |
|---|---|
| A git repository with the folder of the plugin, as today | so that it can be fetched |
| `about`, and a README with a picture | you decide by it |
| `needs = python3 swiftc` in `plugin.conf` | the page says what is missing before you add it, not a broken view after |
| `ph = 2`, the version of ph's plugin interface that it was written for | an older ph can say "too new for me" in place of failing |
| A test, as every plugin can carry from now on | you can see on your Mac that it works |
| Programs that one can read. A built program only with its source beside it | else reading it means nothing |

**What ph promises them in return:** what works today goes on working. New words are added, and old ones keep their meaning. If that must break, the number goes up and ph names the plugins that it concerns. A command `ph plugins new NAME` makes a folder with a working plugin and its test, to start from.

## 7. In which order

Each step is useful alone. The sizes are guesses, in lines of ph.

1. **Add and remove, with the page, the yes and the fingerprint.** About 350 lines. These come together or not at all: adding without the yes is worse than what we have. *Done when* the ghost, which has its own repository, comes in by its address and goes without a trace.
2. **Update, with what changed.** About 120 lines. *Done when* a changed script does not run before you have seen the change.
3. **For authors:** `needs`, the version number, `ph plugins new`, and a page on how to publish. About 100 lines. *Done when* an agent that knows nothing publishes a plugin into a test repository, and a second one adds it by the page alone.
4. **The list, and `ph plugins find`.** About 80 lines. *Done when* there are plugins to list. Before the first ten or so, a page is enough.

**Step 4 comes last.** Steps 1 to 3 are useful before, with your own repositories. Step 4 waits until there are plugins from other people to list.

## 8. When two plugins want one key

The page says that it is taken. Then you choose another for it, which ph keeps beside the plugin, since changing its file would undo your yes.

## 9. Questions for you

1. **Shall ph refuse a plugin that has changed since your yes, or only warn?** Refuse: you lose the plugin until you have looked, also if you changed it yourself. Warn: it goes on, and so does a bad change. I recommend to refuse.
2. **May an agent of yours add a plugin while you are away?** No: it waits for you as any question does. Yes: it is quicker, and what comes in was seen by nobody. I recommend no.
3. **Shall the list be kept by hand, or show everything with a label on GitHub?** By hand: a few minutes of yours, or of an agent, for each new plugin, and no imitations beside the real one. By label: no work, and nobody answers for what is there. I recommend by hand.
4. **Shall a plugin need a test to be on the list?** Yes: fewer plugins, and each one worked once. No: more plugins, and some broken ones. I recommend yes.
5. **Shall I start with step 1 when the three small things are merged?** Yes: the ghost can then be added by its address. No: phase 2 waits, and I stop after the small things. I recommend yes, for steps 1 and 2.

## 10. What this rests on

The behaviour of herdr, tmux, `gh`, Claude Code and Codex was tried by hand in [round 1](../research/round-1-findings.md), except `gh`'s own install, which was only read. The fingerprint over all files is Codex's idea, and there we saw it stop a changed script. The page, the commands and the sizes in this plan are proposals, and nothing of them was tried in ph.
