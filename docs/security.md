# Who may do what in ph

For whoever reviews ph or wants to know what it guards. The decisions behind it are in [adrs/agents.md](../adrs/agents.md) and [adrs/engine.md](../adrs/engine.md), every request is in [docs/protocol.md](protocol.md), and the rules for who may ask are in one file, [src/core/asks.rs](../src/core/asks.rs).

**The aim:** ph guards against mistakes, and against an agent that a text has misled. It is no wall. Every program in a pane runs as you, with your files and your logins. A wall is another user account, a container or the sandbox of the agent.

## Who

| Who | Known by | May |
|---|---|---|
| **You** | a request from outside of every pane, or from a shell pane that no session opened and in which no agent runs | everything |
| **The phantom** | its pane, named `phantom`, a name that no session can give | reach every session, and say yes in your name only for a line of your mandate |
| **A coordinator, a worker** | their pane | the same as each other: type into, close, hide and describe what they started and what that started |
| **A plugin** | its folder in `~/.ph/plugins` | everything: its feed runs outside of the panes and so counts as you |

Every session may read every pane, read ph's paste buffer, open tabs, splits and popups, change the focus and the look, add automations, restart ph and send a message to any agent. Only you stop ph, attach a window, press keys in one, or change the phantom's settings.

## The socket

- There is one Unix socket, `~/.ph/ph.sock`, mode 0600, in a folder of mode 0700. ph listens on no network port. There is no password: whoever can connect is a program of yours.
- The daemon asks macOS for the process at the other end and goes up its parents to a pane ([src/proc.rs](../src/proc.rs)). What a request says of its sender is ignored. One that leads to no pane, but says that it is of one, may only read, wait, tell and report its own turn. That holds after a session's pane has closed too.
- A request has 5 seconds and 16 MiB, and 512 connections may be open.

## Messages between sessions

- `ph tell` reaches any agent. The first line, which ph writes, names the sender and says `not typed by the host user` ([src/core/tell.rs](../src/core/tell.rs)). A line in the text whose first word is `from` gets `> ` before it. Letters of another alphabet that look the same are not seen. A message is typed when the agent is ready, queued when it works, and held for at most 30 minutes while a line of yours stands there unsent. What sessions tell the phantom comes through a hook, and is not typed.
- Nothing but your keyboard, or your answer on a card (below), types into a pane that shows a question. Into a page of yours only your keyboard types.
- A key counts as yours if it came through a `ph` window that runs in a window of a known terminal app. macOS says who signed that app, and its path counts for nothing ([src/proc.rs](../src/proc.rs)). Keys in iTerm2 do not count for now, since any program can use the server in which it keeps its windows. That says which program sent it, and not who sat there.

## Permissions

- **Five acts** are always asked in Claude Code, once `ph setup --notify` has written its rules: to change who can see a repository, to create a public one, to delete one, to create a release, and to force-push. The patterns are in [src/permit.rs](../src/permit.rs). They match commands as they are usually written. The same act in a script or through an API is not seen.
- **The card:** a hook hands the question to the Phactory Floor, the page beside the phantom, and waits. Your yes there counts for this one call ([src/core/permit.rs](../src/core/permit.rs)). ph takes it only from the program of the Floor itself, in the pane that ph opened for it, within 5 seconds of a key of yours there, and only if the card's text is letter by letter what is asked. If the pane is in front of you, or no Floor stands there, the agent's own dialog asks. A session that another session or an automation started has no such dialog: what would ask there is refused, and a card for it is refused after 5 minutes.
- **Dialogs on a screen,** as `Run anyway?` and `Trust this folder?`, get a card too if ph knows them for sure. Your answer there presses the key of the dialog, and never the one for "don't ask again" ([src/core/dialog.rs](../src/core/dialog.rs)). A card can also type words of yours into a session. If the Phactory Floor sends the same answer again, by its id, nothing is typed a second time, also not after a restart of ph. That holds for the last 50 answers: an older one that is missing from the list may have been typed ([src/core/answers.rs](../src/core/answers.rs)).
- **The mandate,** `~/.ph/mandate.md`, is what the phantom may approve for you. ph writes a first text once, and never changes it. A yes needs the pane of the phantom, a `Who` line that names it and the number of a line that exists. ph does not judge whether the line covers the question. If the line names Copilot's permission questions, such a yes also presses the plain yes of a question on a Copilot's screen, for this once, only of one that the phantom has read with `ph read`, and never of one that ph does not read whole. That is the only question on a screen that a session can answer.
- **The ledger,** `~/.ph/mandate-ledger.md`, gets each such yes and each answer from a card before it is carried out. If that cannot be written, nothing is done.
- **The phantom's own Claude Code** may read files, run `ph` and `date`, and write in its folder. What is not allowed is refused without a question ([src/lead.rs](../src/lead.rs)). Since `ph new` starts any program, this too is against mistakes only.

## What runs programs

- **Plugins** run as you, and ph cannot hold them back. `ph plugins add` shows you the plugin and takes only a yes by your key. ph keeps a checksum of each file and switches the plugin off if one changes. One that you switched off in the settings, `C-a S`, is off by your key, and only a key of yours there switches it on; the file that says so guards against mistakes, and not against a program that runs as you. A folder that you put there by hand is used as it is ([docs/plugins.md](plugins.md)).
- **`r` on a page of `ph view`** runs a block of shell text from the page, in a shell pane beside it. It needs a key of yours on that page, stands in the ledger, and is refused if the text has characters that do not show ([src/view.rs](../src/view.rs)).
- **Automations** start an agent at set times, in your shell. What a run may do is up to the settings of that agent.
- **`ph new`** can give a program variables. Names that begin with `PH_` are refused, but for `PH_PLUGIN` and `PH_BIN`. The daemon keeps only a short list of its own environment, so a token in the shell that started it does not reach the panes.
- **`ph restart`** resumes agents in their conversations, with the options they had.

## What is saved

All of it is in `~/.ph`, which only you, your programs and an administrator can read. Nothing is encrypted.

- `layout.json` has the tabs, folders, commands and variables of the panes, **in plain text**. Give no password with `ph new`.
- `log.jsonl`, and a packed file for each day before, has what was asked of ph, with folders, why ph refused something, and which programs your sessions ran and for how long. What was typed and the arguments of programs are not in it.
- `mandate-ledger.md` has the whole text of what was approved. The folder `phantom/` has your words to the phantom, and `notes/` your comments on pages.
- `held/` keeps temporary folders of closed sessions for 24 hours.

ph itself sends nothing over the network but the notes of the phantom, and those only to an address that you said yes to by a key, on the page that `ph set backup=ADDRESS` opens. A line in `settings.json` is no yes. This guards against an agent that was misled, and is no wall: a program that runs as you can read and send those files itself. ph asks the address without a login before each sending, and sends nothing if a stranger can read it, or if its server does not say so and you did not say yes to that. It runs none of your git hooks, and refuses an address that your git settings lead elsewhere. `ph plugins` and `ph phantom restore` fetch with `git` when you say so. A line of a note that looks like a secret keeps that file out, but no check finds every secret, also not each one with a word like password beside it.

## What ph does not protect against, on purpose

- **A program that runs as you.** It can also write the file with the states of your answers on the Phactory Floor, so that one looks as if it had arrived. It cannot make a yes of yours that way: that you typed an answer is only in ph's memory. It can write the mandate, the ledger, ph's settings, the plugins and the settings of the agents, and it can have the terminal app type for it.
- **A process that cuts itself loose from its pane** and does not say where it came from. It counts as you.
- **Whoever misleads the phantom or a session can have commands run.** Each of them can start another session, and what an agent runs on your Mac is up to the settings of that agent, and to your answers. There is no list of allowed `ph` commands for the phantom: what it may not run itself, a session that it starts could.
- **One session that reads another,** or sends it a misleading message. The first line says who wrote it, and the agent has to go by that.
- **What a program prints.** It can set the state that ph shows for its own pane, and write to your clipboard. It cannot read the clipboard through ph.
- **What an agent does on your Mac** beyond the acts above. That is up to its own settings.
