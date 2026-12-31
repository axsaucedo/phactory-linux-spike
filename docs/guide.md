# The guide to ph

phactory is the Phantom Factory: a factory of agent sessions that runs in your terminal. The command is `ph`. The phantom is the one session that is always there, and from it you run all the others. It is behind the φ. The mascot is a friendly ghost, the theme of everything built in the factory.

Everything ph does, for looking up. To install it and get through the first session, read the [README](../README.md). What does not work is in [troubleshooting.md](troubleshooting.md), what proves each feature in [`adrs/features.md`](../adrs/features.md).

**On this page:** [setting up](#setting-up), [upgrading](#upgrading), [what you see](#what-you-see), [keys](#keys), [the phantom](#the-phantom), [who is waiting](#who-is-waiting), [popups](#popups), [reading a file](#reading-a-file), [temporary work](#temporary-work), [automations](#automations), [the palette](#the-palette), [the look](#the-look), [commands](#commands), [notifications](#notifications-when-an-agent-needs-you), [what comes back](#what-comes-back-after-a-crash-or-a-reboot), [Neovim](#neovim), [scrolling, copying and zoom](#scrolling-copying-and-zoom).

## Setting up

Everything `ph` needs outside itself is set up by one command. It can ask, or take one word:

```sh
ph setup            # asks for each piece, and shows the exact file and lines before you say yes
ph setup standard   # no questions: a profile, minimal, standard or full
ph setup --again    # once more what you chose before: for after an upgrade
ph setup --check    # how each piece stands, what it would change and what does it; changes nothing
```

`ph help setup` says what each profile does, and the table in [the README](../README.md#set-up-the-rest-if-you-want-it) what each piece changes. `ph setup --check` shows it with your own files and lines.

What you answered, or the last profile you named, is kept as a few flags in `~/.ph/setup.conf`, which is yours to change. `ph setup --again` (or `ph setup mine`) does exactly that once more. A profile never takes the place of answers of your own. When something is missing that ph can see when you attach, the status line says so for 10 seconds.

A profile is only a name for flags. You can use those too, alone or after a profile (`ph setup full --ad-hoc`); the last one wins. A flag does its piece once: run again, it changes nothing.

Three flags have parts: `--zshrc-prompt`, `--zshrc-cdp` and `--zshrc-tmux` are one piece of `--zshrc` each. `--notify` takes `--sign` (with your Apple Development identity) or `--ad-hoc` (without), and `--notifications` switches them on: see [Notifications](#notifications-when-an-agent-needs-you). `--all` signs nothing and switches nothing on unless you say so.

Your own files are only changed by a word or flag that says so or by your yes, and the first time a file of yours is changed, a copy of it as it was is put beside it (`~/.zshrc.before-ph`). If a file of that name is there from before, it is kept, no new copy is made, and `ph setup` says so. Every line goes under a comment that names `ph setup`, a link stays a link (the real path is printed), and your own spelling of a line counts, also in a file that your `.zshrc` sources. In your `.zshrc` ph's lines go to the end. A line that starts tmux is yours to change: `ph setup` shows it, with what to put round it so that a pane does not start tmux. A `cdp` of your own is only replaced when you say yes to the question, or by `ph setup --again` if you chose that piece before.

`ph setup --undo` takes everything out again and leaves your files as they were, byte for byte; `ph setup --undo zshrc neovim` only those. The copies go too, except beside a file that you have changed yourself since. What Claude Code trusts is its own to forget. To take ph off your Mac altogether, see [the README](../README.md#leave-it-or-remove-it).

## Upgrading

```sh
git pull
make upgrade    # install, do again what ph setup did, and restart ph
```

`make upgrade` restarts the ph that runs: your window stays, tabs, splits and folders come back and agents are resumed, but other programs in the panes end. A pane that was started with a command (`ph new make watch`) says its program and first word, without the other arguments, since they can be a password. Enter as your first key there runs the whole command again. Another session's Enter doesn't, nor does one from iTerm2 for now. To do that later, `make install` alone puts the new build in place, and the daemon of the older one goes on until you run `ph restart`. `ph kill-server` stops the daemon and forgets the layout.

## What you see

Run `ph` in a Ghostty window (not inside tmux, which eats shift-enter). It starts the daemon in the background if none is running and attaches; `ph attach` does the same. The top row is the tab bar, with the name at its left end, or only its φ where the tabs need the room (with the shader, the strings that swing at its right end are livelier while agents work and warmer while one waits for you), and every pane has its own box; the one in front is lit in the colours of the theme. The bottom row counts, on its right, how many agents are blocked, failed, or done and not looked at yet (`▲ 1 blocked`). When nobody waits it is empty. If it says in red that a program of a closed pane does not end, macOS is stuck with it: save your work and restart before you open more, because new terminals may hang, in ph and elsewhere. `ph focus --waiting` goes to the next that waits: questions first, then what broke off, then what is to read, and in each the longest wait first. A tab is named after the folder it was opened in and keeps that name until you change it with `C-a ,`.

A pane running an agent shows a face, the logo of its tool and a word for what the agent says it is doing. The logo has the colour of the state. A known agent (Claude Code, Codex or Copilot) that has not said anything yet is unknown. A shell, an editor or anything else shows none of that. Each tab shows the logo of every agent in it, each in the colour of its own state; of more than 6, those that need you least are a number (`+2`). A tab you are not on has its name in amber, red or green too while an agent in it is blocked, failed or done and not looked at, the most urgent of them first. The tab in front stands out of the line and has a bright name instead; its logos say the rest.

| State | On the tab | On the pane's title | The pane's line, with the shader |
|---|---|---|---|
| working | its logo in blue; with the shader a light runs over it, without it gets darker and lighter | `(•ᴗ•)`, the logo, `working`, blue | a light with a white head runs round it, once in 5 s; on the pane in front too, over its own colours |
| blocked: it asks you something | amber, and the tab's name too | `(°□°)`, `blocked` and what it asks | amber, breathing for 6 s and then steady |
| done, and you have not looked yet | green, and the tab's name too | `(^ᴗ^)`, `done` | green; the light runs round it once |
| error | red, and the tab's name too | `(×_×)`, `error` | red, after two hard blinks |
| idle | grey | `(-ᴗ-)`, `idle` | the plain line, dimmed |
| unknown: an agent that has not said | violet | `(•_•)?`, `unknown` | the plain line, dimmed |
| no agent | nothing | only the program and the folder | the plain line, dimmed |

Without the shader the line of a pane has the same colours and stands still, and only the logo of a working agent changes. The pane in front always has its line in the turning colours, bright, and a pane that has nothing to say has the same line dimmed: in front the title and the tab say the state.

**The logos.** ph draws plain marks of its own: a diamond for Claude Code, a square in a square for Codex, two chevrons for Copilot. To have the official ones, put `claude.pam`, `codex.pam` and `copilot.pam` in `~/.ph/logos/` and attach again; `ph setup --check` says which are there. ImageMagick makes one from a PNG with a clear ground: `magick logo.png ~/.ph/logos/claude.pam`. They belong to their companies, so ph does not come with them and does not fetch them. Pictures need Ghostty. In iTerm2 and tmux a character has the colour: `✻` Claude Code, `⬢` Codex, `∞` Copilot. Without UTF-8 there is no character for a tool, and a sign says the state: working `*`, blocked `!`, done `+`, idle `o`, error `x`, unknown `?`.

## Keys

`C-a` means ctrl+a and `M-1` alt+1. The keys are those of a common tmux setup, with `C-a` as the prefix. `ph set prefix=C-b` makes it another one, or Enter on `prefix` in the settings (`C-a S`) and then the key: ctrl and a letter, but for `h i j k l m`, which are ph's own, Tab or Enter. All that names it in ph then says the new one.

`C-a ?` shows every key and what it does: type to search, and Enter presses the one you picked. `ph keys --json` prints the same list, with the command that does what each key does. The ones to begin with are in [the README](../README.md#your-first-session).

What the list has no room for:

- **A new pane or tab** opens in the folder that the pane's program is in now.
- **Renaming a tab** (`C-a ,`) shows its name dimmed: type a new one over it, or press Tab to edit it. Enter with nothing typed keeps the name, and `C-u` and Enter goes back to its first pane's folder.
- **Moving a pane to another tab** is `C-a m`, then `m`: the list shows the tabs, and Enter moves it to the one you pick. Escape leaves it where it is.
- **Vim and Neovim** get `C-h/j/k/l` and `C-\` first: see [Neovim](#neovim).

These work without `C-a`: `C-h/j/k/l`, `C-\`, alt with a number, ctrl+tab and ctrl+shift+tab. Every other key is your program's. Ghostty has ctrl+tab and ctrl+shift+tab for tabs of its own; `ph setup --shader` gives them to ph, in every window of that Ghostty, and cmd+shift+] and cmd+shift+[ stay for Ghostty's. A terminal without kitty keys can't tell ctrl+tab from Tab, and there it is Tab. For a program that wants ctrl+tab itself: `ph send PANE --key C-Tab`.

Click a pane to focus it, click a tab to switch. Drag the border between two panes to resize them.

### Where you were

`C-a o` goes back through the panes you have been in, across tabs, and `C-a O` (with shift) forward again. It does not matter how you left: by a key, a click, the sidebar, or because an agent or ph moved you. If you go back and then somewhere new, the way forward is gone.

A pane that you only step through with `C-h/j/k/l` is left out: one you are in for less than half a second, without typing. So after a jump to another tab and a few quick steps there, one `C-a o` is back where you jumped from, and `C-a O` where your steps ended. Each pane is in the list once, at your last visit, and one that you closed is skipped. All your windows share the list, as they share the pane you are in, and a restart of ph empties it. When there is nowhere left to go, the status line says so.

A page of `ph view` belongs to the pane it covers, so going back to that pane shows the page. The popup, the overview and the sidebar are no places in the list. From one of them `C-a o` closes it, or leaves the sidebar, and goes to the pane before the one you were in, as `C-a 2` goes to that tab from there. Escape leads to the one you were in.

## The phantom

The phantom is one session that is always there: ph starts it with itself. `C-a g`, `M-0` or a click on the φ goes to it, and from it back to where you were. `ph phantom` does the same. It has no number and no place in the tab row; the φ is white while it is open and has the colour of its state when it waits for you.
It is Claude Code in `~/.ph/phantom`, which ph sets up by itself. The first time a card stands there and nothing runs: `Enter` starts the phantom, on your own plan, and `n` turns it off (`ph set phantom=claude` brings it back). Claude Code then asks once whether you trust that folder: go down to "Yes, I trust this folder", since "No" is marked, and with it the phantom may not run ph. It starts on Opus 5.6, whatever your own default is; `ph set model=ID` names another. ph wakes it only for what needs you or stands still, and what has merely ended it hears with your next words.

Neither it nor the page beside it can be closed: `C-a x` says so, and when Claude Code ends, by `/exit`, `Ctrl-C` twice or a crash, ph starts it again at once in the same talk. A line that you had not sent and an answer that was being written are lost with it. If it fails three times in a minute ph stops, the pane says why, and `C-a x` there tries again. `ph close phantom` starts it anew.

On the right of its tab stands the page of its tasks, `tasks.md`, which follows the file. `C-l` goes there, the arrows go from link to link and `Enter` goes into a task, `Backspace` comes back, and a comment that you leave with `Enter` anywhere else reaches the phantom at once. `q` leads back to the phantom and the page is on the tasks again. The phantom keeps 80 columns and the page needs 40: with less room the page is hidden, with a comment that you are writing, and ph says how many columns are missing.

For a night without you there is `ph set check=5`: 5 minutes after a session ended a turn and said neither `ph done` nor `ph needs`, ph wakes the phantom with the end of that screen, to find a question that was asked only in words. The phantom switches it on itself when you tell it that you are leaving.

What you can set, as its model, the page and a second view beside it, is in the settings: `ph set`, or `C-a S`.

### The notes of the phantom

They are plain Markdown in `~/.ph/phantom`: `tasks.md` and `tasks/`, `backlog.md`, and `kb/` (what it knows, and why). You may change them in any editor. ph makes them empty the first time and never writes over them.

**A history on this Mac.** At the end of each turn of the phantom ph saves those that changed, in `~/.ph/phantom.git`. To look, and to bring one back as it was before the last change:

```sh
git --git-dir ~/.ph/phantom.git log --stat main
git --git-dir ~/.ph/phantom.git show main~1:tasks.md > ~/.ph/phantom/tasks.md
```

**A backup.** Make an empty private repository, then `ph set backup=ADDRESS`, for example `git@github.com:YOU/phantom-notes.git`. git needs a login for it that does not ask, such as an ssh key. That opens a page: what goes there, and whether a stranger can read the address. `y` there sends the history at once and says how that went, and from then on ph sends at the end of the phantom's turns, at most every 10 minutes. ph can prove that a stranger cannot read it only for an `https` address whose server wants a login. For the others, such as `git@...`, say yes only if you know that it is private. Who else has a login for it ph does not see. If anybody can read it later, or nothing arrives for a day, ph stops or tries on, and it stands in `ph waiting`. ph looks at that once a day at the end of a turn of the phantom, so not while the phantom is off or has nothing to do. The same command again sends what is new at once, for example before you leave this Mac. `ph set backup=off` ends it.

**On a new Mac:** `ph phantom restore ADDRESS`, before the phantom there has notes of its own. Its rules, tasks and knowledge come back. Then `ph set backup=ADDRESS` once more, so that this Mac sends them from now on. What it may approve for you, `~/.ph/mandate.md`, does not: that you give anew on each Mac. The phantom reads these notes as your rules, so bring them back only from a repository that nobody else can write to.

**What goes along:** `rules.md`, `tasks.md`, `backlog.md` and each `.md` file in `tasks/` and `kb/`, also later ones. They quote you, name your projects and hold what the phantom knows of them. All that ever stood in them goes too, also what was deleted: to begin anew, delete `~/.ph/phantom.git` before you give an address.

**What stays out:** the whole of what you typed to the phantom (`log.md`), the briefs, the talk itself, and each file with a line that looks like a secret. The phantom is told which file and line, and its last good version stays in the history. No check finds every secret. If one got through: change that secret first, take it out of the note, delete the repository and `~/.ph/phantom.git`, and make a new one with `ph set backup=ADDRESS`. ph begins a new history.

If `~/.ph/phantom` has a git of its own, ph leaves it alone and does none of this.

## Who is waiting

`C-a w` opens the overview over what you are doing: every pane under its project or its tab, and for each what runs in it, its state, since when, and what it asks. Those that wait for you come first in their group. Beside the list is the end of the selected pane's screen. The cursor is in the search, so type what you look for. A few letters are enough: `lntn` finds `lantern-app`, and `kmp chk` finds `checks` in the project `kompass`. The first one that `ph focus --waiting` would go to is selected, so Enter goes straight to it. An arrow leads into the list, and there `j` and `k` or the arrows move, `l` goes into what is selected and `h` out of it, and `/` searches again. Escape closes it. A number is a search for that tab, which is how you get to one past the ninth: `C-a w 1 2` and Enter.

In the overview the panes are by project, whichever tab they are in. A project is a repository with its worktrees. A shell belongs to the one it was opened in, also after a `cd`, and an agent to the one it was started in, also if you start it by hand; when it quits the pane is with its shell's project again. What was started in none, temporary work too, is under `misc` at the end. Tab changes to the tabs, where each has its own panes under it. Enter or a click on a heading closes it to one line with the number of its panes and the mark of one that waits, and again opens it. `p` pins the project of what is selected: it stays at the top, also with nothing open in it, and then Enter opens a shell there. A `← factory` after a pane's name says that factory's command opened it.

`C-a m` opens the sidebar at the left, which is the list of what waits for you and stays in view. Tab in it, or a click on its title, changes to your tabs: each with its sessions, always in the same place, the logo in the colour of what each one does, and the hidden ones at the end. ph keeps which of the two you had. What waits for you is in one list, the newest first, and the colour says why:

- **Amber:** a session that asks something or said that it needs you, an automation that stopped short, trouble with the Mac.
- **Red:** a session that failed, or ended or was killed while it worked.
- **Green:** a session that has finished, and you have not looked.

Each row has its age, who it is, and the question in its own words. Three lines of them are there, and the rest when you select the row. Enter or a click brings that session in front of you, and resumes it if its pane is gone. A row that is dealt with goes dim and stays in its place: it is read. That is so once you open it with Enter, when you answer the question or the session settles it, when what broke off goes on, and when the session is closed. A restart changes nothing. It never leaves: the list is its own history, the newest at the top and the older rows further down. `ph waiting`, the counts at the bottom right and `ph focus --waiting` have only what is unread.

While the phantom runs, a session that needs something, broke off or is done tells the phantom, and you see only what it puts there, dialogs that ask you, pages for you and trouble with the Mac. What it has not seen to after 10 minutes comes to you by itself. `ph waiting --history held back` says what it kept from you and why.

| On a row | |
|---|---|
| Enter, `l`, a click | open its session, and mark the row read |
| Backspace, `x` | mark it read; the same question from the same session stays read until it is answered |
| `D` | make it unread again; on an unread row, take back the one you marked or snoozed last, since the selection has gone on to the next |
| `X` | mark all rows read, but not the snoozed ones |
| `s` | snooze it for 60 minutes: it is dim, with the time it comes back |
| `C-d`, `C-u` | half a page down to older rows, and up; `j`, `k`, the arrows and the wheel as always |

A question that you mark read is not answered: its session still waits.

### Hidden sessions

A session that you need not see can go out of the tab row: `C-a b` hides the tab in front, `ph hide p3` a session. It runs on, and it still asks: its row is in the sidebar and in the counts like any other, with a notification, also when it has only finished. The sidebar says at the bottom how many are hidden.

What hiding is for: work that you do not watch.

- A session starts five others. You need to hear from them, and not to have five more tabs.
- `C-a b` puts one away. It works on, and you are back in the tab you came from.
- It comes to you when it needs you: the sidebar, a notification. When it has finished it is to read, and it stays under `hidden` until you close it.
- `C-a b` while you visit it brings it back as a tab.

They are in the sidebar's tabs and in the overview under `hidden`, there by project, each worker under the session that opened it, and in the palette with the word `hidden`. Enter there or on its row in the sidebar visits it: it fills the window and stands at the end of the tab row with a dot. To leave, go anywhere else, and it is hidden again. What you open beside it is hidden with it. `C-a b` there, or `ph show p3`, gives it a tab for good. `C-a x` ends it, as everywhere. After a restart it is hidden as before.

The list has all that you have not seen and the last 500 rows that you have. What is older, and what the phantom kept from you, is still to be found, with when it was dealt with, how, and how long it had waited: `ph waiting --history`, or with a word only what has that, `ph waiting --history shop`. In the palette it is after a `!`: `C-a f`, then `!shop`, and Enter goes to that session.

Over the list are the search, New (the quick prompt), Automations and Projects (a project in a new tab), and under it how many sessions you have and how many work and are idle (Enter there opens the overview), Settings and Keys. They are rows like the others: `k` and `j` get there, `C-k` and `C-j` jump between top, list and bottom, Enter or a click opens one. What it opened leads back to it when you close it. After `C-a` the icon of each is the key that does the same, and all that can be pressed shines until you press it. Beside Automations is how many are late and how many run now. `/` or a number searches all panes in the overview.

Escape leads back to the pane you were in and leaves the sidebar open. `C-h` and `C-l` go round through it as if it were one more pane at the left: `C-h` from the leftmost pane or `C-l` from the rightmost goes into it, `C-l` there goes on to the leftmost pane and `C-h` to the rightmost. `C-a m` from anywhere goes into it too, and `C-a m` from inside closes it, so the panes get the room back. Drag its edge to make it wider or narrower, or press `C-a` and an arrow (or `h`, `l`) in it, as for a pane; `ph set width=40` does the same. It stays in a narrow window too, where the panes have at least half.

## Popups

`ph popup` opens your shell in a pane that floats over the tab, and `ph popup make test` runs a command in it. The panes under it are dimmed and keep their size, and nothing in them notices. It has the keys while it is open. It goes when its program ends, with Escape, with `C-a x`, or when you click outside of it, and you are where you were. Escape reaches a program that fills the popup itself, such as an editor or fzf, or that is an agent; close those with `C-a x`. A key that takes you somewhere else, like `C-a c` or `M-2`, closes the popup on the way. There is one at a time, and it does not come back after a restart.

```sh
ph popup --size 60x40 --title "scratch" -c ~/notes   # 60% of the width, 40% of the height, in the middle
ph popup --at 100x0 htop                             # in the top right corner
```

## Reading a file

```sh
ph view notes.md                  # Markdown as a page with real type, over this pane
ph view notes.md --split          # beside this pane (--tab: in a tab), --line 40 starts there
ph view notes.md --full           # over the whole tab
ph edit notes.md                  # to edit it as the finished page, with Vim's keys
ph view src/main.rs               # code, with its colours
ph view --diff HEAD               # what has changed; a file after it for only that one
ph view --print notes.md          # printed here, as cat would; also from a pipe
ph view notes.md --json           # the pane, and the file that your notes will be in
```

In a page `j` and `k` go from paragraph to paragraph, `ctrl+d` and `ctrl+u` half a page as in vim, `ctrl+f` and `ctrl+b` a page, `g` `g` and `G` to the ends. `/` searches, and `n` and `N` go on from there. `Tab` and `Shift+Tab` go to the next and the previous link or picture, `Enter` right after that opens it, and `Backspace` goes back to where you were on the page before. A click opens a link too. (On the page beside the phantom `Tab` is for your map, once there is one, and the down and up arrows go from link to link.) Before an address outside is opened you see where it leads. A picture from outside of the page's folder is shown once you open it in this way. What you drag over is copied. A path or a command that was broken to fit comes out in one piece, and a block of code as the file has it. `q` closes it. The row at the bottom says what `Enter` does where you are.

The page follows its file, within a second of a change, also when an editor puts a new file in its place, and so does each page that a link leads to. The place you read at stays, and so does a comment you are writing.

Reading never changes the page: `dd` and `x` take a comment away and nothing else. `ph edit FILE` is for that: the page stays as it looks, and the keys are Vim's. You type into the cells of a table as it is drawn, and `Tab` goes to the next one. `:w` saves, and `:q` closes. After a crash the next opening asks whether you want what was not saved. It makes the file if it is not there.

A block marked `mermaid` is drawn as a picture if it is a flowchart, a sequence or a state diagram. A table or a diagram that is wider than the page is moved with the left and right arrow keys. Any other block stays as it is written, under a line that says why it was not drawn.

The page covers only the pane that you opened it from, and the program there runs on. Your other panes stay in view: go to them with `C-h/j/k/l` or a click as always, and come back to the page in the same way. When you close it the pane is there as it was. Over a pane of under 60 columns it has the whole window as soon as you are in it, since it could not be read there. `C-a z` gives the page the whole window, and again its pane's place. `C-a s` and `C-a i` move the page beside or below the pane, and `C-a c` into a tab of its own, so you can put it aside. The page stays where you were, with your notes. When an agent opens a page for you and you are somewhere else, nothing comes in front of you. The page waits over the agent's own pane, its row says `read plan.md`, you get the notification of an agent that needs you, and `ph focus --waiting` takes you there. The row says it until you close the page.

`ph view --full` opens it in a popup over the whole tab instead, which takes all keys until you close it.

`Enter` comments on the line you are at or on what you selected, in any page, in code and in a diff. `Enter` keeps the comment, `alt+Enter` begins a new line, and it is edited like any text: `alt+Backspace` or `ctrl+w` takes a word, `alt+Left` and `alt+Right` go by words, `Home` and `End` to the ends. `Escape` asks whether to keep it, and a second `Escape` deletes it. `]c` goes to the next comment, `Enter` on one changes it, and an empty one is gone. When you close the page the comments are in a file of their own in `~/.ph/notes`, each with its line, and if you left none it says `no notes`. `ph view` prints which file that will be. Until then they are in `~/.ph/notes/open/` under the same name, written at every letter, and you can copy that file at any time. The one in `~/.ph/notes` is not there before you close the page, so an agent that you asked to open something for you to review knows from it that you are done. When you open the page again, what you said of it before is on it too, in green, and only what is new goes to who opened it. That holds for the same file in the same place, and for the newest 200 comments. ph deletes these files after 30 days, and then they are off the page as well.

A printed page scrolls away with the rest and comes back when you scroll. A long one ends and says how many rows are left; `--all` prints them. Copying from it gives its text, by whole rows. In a pane that becomes narrower than the page you see that text, until there is room again.

Pages need Ghostty. Elsewhere, and for a file over 1 MB, you get the file as it is written, in `bat` or `less`, without comments. HTML and pictures open outside of ph.

## Temporary work

`C-a Space` opens a box over what you are doing. Type a prompt and press Enter: the agent starts right there, in the popup, in a new empty folder. Under the prompt the box says which agent it goes to and in which folder. Tab makes it a quick shell instead: Enter runs what you typed as a command, in the folder of the pane you came from, and the shell stays open. With nothing typed Enter only opens the shell.

| Key in the box | What it does |
|---|---|
| Enter | start |
| Tab | a shell, or an agent again. What you typed stays. The box always opens on an agent |
| `C-t` | the next agent: Claude Code, Codex, Copilot, as far as they are installed. The box always opens on Claude Code |
| `C-o` | drops down the folders: a temporary one first, then the folder you came from, then those of your open sessions, then all projects. Type to search. What you pick counts for an agent and for a shell |
| shift-enter | a new line. Pasting, the arrows, `M-b`, `M-f`, `C-w`, `C-u`, `C-k` and `C-e` work as in a shell |
| Escape | leave; nothing is left behind |

The agent is started by typing its name into your shell, so your `claude` function and its profile apply. ph asks for no profile.

While the agent or the shell runs in the popup, the keys that make a split or a tab take it out, and it is a pane like any other from then on:

| Key | What it does |
|---|---|
| `C-a s`, `C-a i` | it goes to the right of the pane you came from, or below it |
| `C-a c`, `C-a !` | it goes to a tab of its own |
| `C-o` | move it, with its files, to a folder you pick from the same list, if it is temporary. In a pane this is `C-a K` |
| `C-a x`, or a click outside | close it |
| Escape | close a shell, and with it what still runs there, unless that has a use for Escape itself, as an editor has. In an agent it is the agent's |

A quick shell is not temporary unless you pick the temporary folder: closing it ends the shell and keeps nothing.

A temporary session says `temporary` on its border, and `ph ls`, `ph find` and the finder say so too (type `temporary` in the finder to see only those). It comes back after a restart like any agent, but not in the popup.

**Close it and it is gone from every list.** Its folder and the agent's own record of the conversation go to `~/.ph/held` and are deleted for good after 24 hours. Until then `ph tmp restore` brings back the last one, resumed in a new tab, and `ph tmp restore <name>` another; `ph tmp list` shows them. What you start in a real folder is not temporary: closing it ends the agent, and `ph find` finds the conversation as usual.

**Keep a good one** by moving it: `C-o` or `C-a K`, or `ph keep p5 --name lamp`. The first line of the list is `~/.ph/kept`, for work that belongs to no project; `ph keep p5 --name lamp --to ~/code` moves it to `~/code/lamp`. You can do that while the agent works. A link stays at the old place, so it goes on. Claude Code may then ask once before it writes in the new place; `/cd` with the new folder, typed in it, settles that, and so does closing and opening it again.

If the daemon was stopped with `ph kill-server`, the folders of what was open are left behind. `ph tmp list` shows them, `ph keep <session>` still keeps one, and `ph tmp clean` discards those older than a week (`--older-than 1d`).

**Claude Code asks whether you trust a folder** the first time it runs in one, and a temporary folder is always new. `ph setup --trust` settles that once for every folder below `~/.ph` but the phantom's, which has rights of its own to agree to.

## Automations

ph can start an agent by itself, at set times:

```sh
ph auto add deps-check --when "weekly sat 09:00" -c ~/code/shop "Run the weekly dependency check skill"
# deps-check: every Saturday at 09:00, next 2026-12-26 09:00
```

Or ask any agent in ph for it: "check the dependencies every Saturday at 9". The time is `hourly`, `daily 07:00`, `weekly sat 09:00` or five fields of cron. `--agent codex` takes another agent, `--model claude-opus-5-6` a model by its whole id, `--timeout 2h` ends a run that takes longer, and `--cmd "make report"` runs a command in place of an agent.

A run is a pane in the tab `auto`, with the automation's name. It takes neither your keys nor your screen. ph gives it no permissions and takes none away: if the agent asks something, it waits in its pane, and you are told as of any agent. The pane stays until the next run.

```sh
ph auto                    # each one: when, how the last run went, the next, whether it is overdue
ph auto log deps-check      # its runs; with the id of one, what was on its screen
ph auto run deps-check      # now
ph auto pause deps-check    # and ph auto resume deps-check
ph auto edit deps-check --when "daily 07:00"
ph auto rm deps-check
```

**ph has to run,** but the Mac may sleep. What was due meanwhile runs once when it is awake again, however often it was missed. While a run goes on the Mac does not go to sleep by itself; closing the lid still does it. A run that a restart of ph cuts off is started again once, in the same conversation.

**How a run went** is what it writes to `$PH_RUN_DIR/outcome`: first `ok`, `nothing-to-do`, `failed` or `blocked-on-owner`, then what you like, such as the path of a report and numbers as JSON. Tell the agent so in the prompt or in the skill it runs. Without that file a run is `ok` when the agent has finished its turn, or its command ended with 0. `--skip-if "test ! -s queue.txt"` looks first if there is anything to do, and starts no agent if that command succeeds.

**`C-a a`** shows them all in a popup, with what is known of the selected one beside the list. `r` runs it now, `p` pauses it or goes on, `d` removes it after a `y`, and `/` filters. `n` makes a new one in the box of the quick prompt, with a line for when and one for its name (Tab goes to the next line, and what ph makes of the time is said beside it), and `e` opens the same box to change one. `ph auto add` and `ph auto edit NAME` alone do that too. Enter shows its runs, and Enter there goes to the pane of a run that goes on, or opens the log of one that is over. `o` goes on in the session of its agent. Escape leads back. A run that found nothing to do has a grey ring, one that failed a red cross, and amber is what was due and did not happen, or needs you.

**In a repository** an automation is a file beside the skill it runs, and `ph auto add skills/scan.conf` takes it from there. ph reads it at each run, so a commit changes it:

```
when = weekly sat 09:00
folder = ..
model = claude-opus-5-6
prompt = Run the weekly dependency check skill.
    Write the report to reports/.
```

Everything is in `~/.ph/auto/`: a file for each automation, a line for each run in `runs.jsonl`, and a folder for each run in `runs/`, which nothing deletes yet.

## The palette

`C-a f` opens one box for everything. What you type first says what it lists:

| Type | You get |
|---|---|
| words | your panes, those that wait for you first, and then every session of Claude Code and Codex on this machine that you typed in, the latest first. It searches in all your prompts, the titles and the project names |
| `@` | the same, agents only. `@project=shop` leaves those in a folder with `shop` in its path, `@harness=codex` (or `tool=`) those of one agent, and both go with words: `@harness=claude basket` |
| `/` | the files under the folder of the pane you came from (what git would take). Enter opens one in your editor, `C-o` types its name into the pane you came from |
| `>` | commands on the pane you came from, each with its key |
| `?` | all keys, as `C-a ?` |

A line begins with the name: what you called the agent with its `/rename`, else what you called its tab, else the name it was opened with (`ph new -n`), else its folder. The logo before it says which agent it is and, by its colour, how it is (grey for a past session), and where it runs comes after. On the right (below, in a narrow window) you see the pane's screen, what a session was about, or the file. The overview and the sidebar show the same rows, and after `/` you search in them the same way.

| Key | What it does |
|---|---|
| Enter | go to a pane; open anything else in a new tab |
| `C-s`, `C-i` | open it to the right of the pane you came from, or below it (the letters of `C-a s` and `C-a i`) |
| `C-o` | open it here, in the shell of the pane you came from |
| `C-t` | projects, and back |
| `C-r` | only what is in the project you came from, and back |
| `C-e` | also what agents and scripts ran by themselves (`claude -p`, `codex exec`, subagents), and back |
| Escape | close it; you are where you were |

Opening a session resumes it in a shell in its folder, with the command that a restart would type (`resume.conf`, below). One that runs in a pane is shown there instead. One that is open in a terminal outside ph is not resumed, because two agents on one transcript lose what the other writes. If ph has seen the session run, it knows which of your rules fits. If not, it takes your first `*` rule, or, for a session in an agent folder of its own, the rule that names that folder.

The projects are the repositories that your sessions and panes were in, and other folders where you talked to an agent. A worktree counts as its repository. There is no list to keep.

**`ph project`** picks a project in any shell and prints its folder. To go there with one word, `ph setup --zshrc` adds a function `cdp` to your `.zshrc`:

```sh
unalias cdp 2>/dev/null; function cdp { local d; d=$(ph project) && cd "$d"; }
```

If you write one yourself under a name that is an alias already, say `function name`, as here: `name()` is then a syntax error, and zsh reads no further.

The first line is the folder that most of your projects are in, `~/Programming` for example, and it is there before the rest of the list, so Enter twice goes there. ph works out which one that is, there is nothing to set.

In it, Enter goes there, and `C-t`, `C-s` and `C-i` open the project in a new tab, to the right or below instead.

The index behind all this is in `~/.ph/index/`. It holds your prompts, so only you can read it, and it stays on this machine. You can delete it at any time; the next search makes it again, in about 5 seconds for several thousand sessions.

## The look

In iTerm2, in tmux and in a plain Ghostty window ph draws itself with cells. In Ghostty it can do much more with a shader: thin glowing lines, colours that turn, light that flies to the pane you go to. To turn it on:

```sh
ph setup --ghostty
```

Then reload the config (cmd+shift+,), open a new window and run `ph` in it. `ph look` says who draws now. After an upgrade you do nothing: when `ph` starts in a window that has the older shader, it has Ghostty read its config again (Ghostty 1.2 or later). If that cannot be, the window is drawn in plain cells and ph says what to do.

**Your prompt in the same colours.** `ph setup --zshrc` loads colours for a powerlevel10k prompt: your segments, in neon that turns and glows in the pane you are in and is dim and still in the others.

Outside a ph pane it does nothing. A clean git branch is neon, one with changes amber, with only new files pink, and an error stays red. In iTerm2, tmux or a Ghostty without the shader the neon is a flat purple. New shells have it; `exec zsh` in an old one.

**Neon for any program.** Text or a ground in exactly `rgb(184, 44, 255)`, or for a dark ground `rgb(55, 13, 77)`, gets the same colours and light in a pane:

```sh
printf '\e[38;2;184;44;255mhello\e[0m\n'
```

**With shaders of your own.** Ghostty runs them in the order it reads them, and it reads a `config-file` after everything else, so ours comes last and draws its lines and tabs over theirs. In the panes yours show as before. Ours needs no animation loop, but if yours do, leave `custom-shader-animation` on; Ghostty then draws all the time, as it does now. Without shaders of your own, `ph setup` writes `custom-shader-animation = false` into its own file, so the window is drawn only when something changes. It leaves that out if your config has a shader, or says anything about `custom-shader-animation` itself; after changing either, run `ph setup --shader` again.

**What you can set.** `ph set` lists every setting with its choices and what it does, and `ph set glow=high colours=always` changes it at once in every window. `C-a S` is the same as a list to go through, and it begins with your plugins: what is there, what can be added, and a button on each row, as `Install` or `Turn off`, that Enter presses. `p` goes to them and back ([docs/plugins.md](plugins.md)). It is kept in `~/.ph/settings.json`, over restarts and `ph kill-server`. Two of them need more words:

- **`colours`** says when every light rests. With `auto` that is a minute after your last key, click or move, and on battery 5 s after it. The battery at the right end of the bottom row says which it is now: a bolt over it on mains power, a light in it on battery, which wanes to a moon when the lights rest.
- **`pad`** is the space between things. `0` is none. `1` is an empty row under each pane's title and an empty column inside its left and right line, and `2` an empty row above each pane's bottom line too. The programs get the smaller size. A pane under 20 columns or 8 rows keeps its size.

Inside tmux there is no shader, because tmux does not let its numbers through. If ph is killed with `kill -9`, the window's colours 16 to 255 stay changed until the next `ph` or `ph look` in it. `printf '\e]104\e\\'` puts them back by hand.

## Commands

The other commands talk to the same daemon and are meant for agents as much as for you. `ph help` lists them, `ph help COMMAND` tells all of one, and `ph skill` names the guides for whole jobs, such as starting a session and checking its work. What returns facts prints JSON with `--json`. A few to begin with are in [the README](../README.md#what-agents-get).

There is one session, the daemon's; `ph ls` shows it with its tabs and the panes in each. `*` is the pane in focus, a tab carries its most urgent state, and what a blocked agent asks stands under its pane:

```
session: 2 tabs, 3 panes (attached)
 1 shop                  blocked
   * p1     zsh          none     ~/code/shop
     p2     claude       blocked  ~/code/shop
            permission: edit main.go
 2 notes                 none
     p3     nvim         none     ~/notes
```

`ph new`'s own options come before the program; everything after it is the program's (`ph new -n build /bin/sh -c 'make; exec sh'`), and `--` ends them too. It runs a program, not a shell function, and with a small environment (`PATH`, your locale and little else), not that of the shell you typed it in. To start Claude Code with your profile function, open a pane and type `claude` in it as usual.

Agents may do this too, but type into, close and hide only the sessions that they started, or that those started; `ph level PANE worker --under PANE` puts one under another. Only you attach, press ph's keys (`ph press`) and stop ph. `ph setup --agents` (a part of `standard` and `full`) adds the standing rules to what Claude Code, Codex and Copilot CLI read at every start (`~/.claude/CLAUDE.md`, `~/.codex/AGENTS.md`, `~/.copilot/copilot-instructions.md`). They count when `PH_PANE` is set, and name the guides for whole jobs in `~/.ph/guides`. An agent that a session starts with `ph new` or `ph quick` also has the text of its level, a coordinator, the main session of a project, or a worker, which does one piece of work, and a few lines to remind it at each prompt. Both come by flags for that session, so your settings stay as they are. Codex asks once whether you trust the hook of ph that prints those lines: `Trust all and continue`, and until then that session waits. `ph new --level coordinator` or `--level worker` says which; what you start yourself gets none. `ph level p3,p4 coordinator` gives sessions that are there already their level, under the phantom, and `ph level p5 worker --under p3` puts one under another; `none` takes it away. Their agents have the text from their next start, as after `ph restart`, but Claude Code goes on with the old one in a conversation until you type `/compact` in it. `ph ls` shows the level. `ph ls --screens` shows all that runs in one call. `ph setup --undo agents` takes the lines out. A pane that an agent opened is listed under the agent's in the sidebar and the overview. The same text is a skill folder in `skills/ph/`, if you want it as one.

## Notifications when an agent needs you

ph can show a macOS notification for every row that enters the list of what waits for you, and for nothing else: also for the tab in front of you, and once more when a snooze ends. While the phantom runs, that is what it puts there and what only you can answer. It starts by only writing down what it would send, so that you can see a week of it first:

```sh
ph notify log            # the last 7 days: what would have been sent, and why the rest was not
ph set wait=30           # a question may wait half a minute first; ph set lists what else there is
```

```
2026-12-22  2 would have been sent: 1 blocked, 0 failed, 1 finished
  10:14  shop · claude: asks for permission: edit main.go
  11:52  api · codex: finished after 14 min
  not sent: 6 blocked, answered in time; 2 done, dealt with in time
```

To have them for real, once:

```sh
ph setup --notify --notifications    # or as a part of ph setup, or of ph setup full
ph notify test                 # one notification; click it from another app
```

It installs φactory.app, the small app that shows them, in `~/.ph/`. `make install` puts it beside `ph`, so you do not need the repository; in the repository `ph setup` builds it if it is missing. Three things on the screen need you:

- **Signing.** If your keychain has exactly one Apple Development identity, ph says its name and asks whether to sign the app with it. macOS may then show a window: "codesign wants to sign using key ... in your keychain". Type your Mac's password and click Always Allow. Without an identity, or with `ph setup --notify --ad-hoc`, which does not look in your keychain at all, the app is signed ad hoc, which means by nobody. That is fine on the Mac it was built on, but software that guards a company's Mac may stop it.
- **Permission.** macOS asks at the top right of the screen whether φactory may send notifications. Rest the pointer on the question and click Allow (it may be under Options). Do not close it with the x: that counts as a no. If it happened, switch it on in System Settings, Notifications, φactory, and run the command again. There you can also have the notifications stay until you close them.
- **The first click.** macOS asks once more, whether φactory may control Ghostty. That is how the right window comes to the front.

**What it adds to Claude Code.** Claude Code says that it is working for as long as anything runs behind it, also when it has replied and waits for you. So `ph setup --notify` adds four hooks to `~/.claude/settings.json` that tell ph when a turn begins and ends, what it asks a permission for, and that a prompt waits which Claude Code's report leaves out. It also adds 12 rules by which Claude Code asks before five acts: changing who can see a repository, creating a public one, deleting one, a release and a force push. Such a question comes to the Phactory Floor as a card, and Claude Code waits until you answer it there or in its own pane, a day at most. The rules count outside ph too, where it asks in its own window. The hooks do nothing there. Each change of that file makes a copy with the date beside it first, and `ph setup --undo notify` takes the hooks and rules out. You get one alert for what you asked, when nothing runs behind it any more; a first reply before that is only in the log.

**If a Claude Code hook of yours shows notifications too,** you get two for one event in ph. `ph setup --hook` finds it and sets `ph set hook=skip`: your hook tells you of Claude Code's questions and ends, and ph of all else. To have ph's in their place, whose click leads to the pane, put `[ -n "$PH_PANE" ] && exit 0` near the top of your script.

A notification has φ as its icon, the tab and the agent as its title (and the folder, if the tab has two of that agent), its state under it as a face, a mark and a word (`(°□°) ▲ blocked`), and what the agent wants. A question has a button, "Go to it", which does what a click does. macOS draws the rest itself: a notification cannot have ph's colours, fonts or glow. You cannot answer an agent from a notification. It shows only a part of the question, which may have changed since.

| Setting | What it does |
|---|---|
| `mode` | `log`: only write down. `on`: send. `off`: neither |
| `sound` | `blocked`: what needs you makes a sound, and nothing else. `none`, `all` |
| `hook` | `skip`: if a hook of your own announces when Claude Code waits or has finished, leave those to it. `send`: ph announces them as well |
| `wait` | seconds a blocked agent waits for you first (6) |

A click brings the Ghostty window with ph to the front, with the pane in it. With two of them it is the one you were in last. The first time, macOS asks whether φactory may control Ghostty: click Allow. If you do not, Ghostty comes forward with its windows as they are, and `ph notify` says so; you can change it in System Settings, Privacy & Security, Automation. A notification goes away by itself, after 5 seconds at the least, when you come to the pane, type in it, or the agent starts new work. When many agents want you within a minute, the first 3 have a notification each and the rest share one.

## What comes back after a crash or a reboot

The daemon saves the layout in `~/.ph/layout.json` as it changes. What you have set with `ph set` is in `~/.ph/settings.json`, and stays when the layout is forgotten. When `ph` starts the daemon again it brings back:

- every tab, split, pane name, the focus and the window size;
- every pane as a shell (yours if the pane was a shell, else your default shell), in the folder it was last in; if that folder is gone, in your home folder with a note in the pane;
- in each pane where Claude Code, Codex or Copilot was running, that agent's own session, resumed by typing its resume command into the shell;
- the colours your terminal reported, so programs that ask get yours.

If you quit Ghostty itself, macOS also ends what was started from it, ph and your agents too. ph then comes back by itself within a few seconds, without a window: type `ph` in a new one. Shut the Mac down and it stays off until you type `ph`.

An agent that was in the middle of its work is told by ph to look at what its last step did and to go on, four of them at a time and the next ones 10 seconds later, the phantom first. One that ph cannot tell, since it stands at a question such as "Resume this conversation?", is the phantom's to see to. What the phantom has not seen to after 10 minutes, or after 30 seconds if it is not open, is in the sidebar, in red: `cut by a restart of ph at 23:14, was: ` and what it worked on. A session that restarts ph itself can leave itself a line for afterwards: `ph restart --then "run the bench"`, or `make upgrade THEN="run the bench"`.

What does not come back: any other program that was running (an editor, a build, `less`, a server), scrollback, and an agent that had already exited. Agents started with `ph new ... --session-id X` come back as their own program with `--resume X`. If ph is not sure which word of the command is the agent, as in a script of yours that starts one, it starts nothing, and the pane says why. A shell that was ended by a signal comes back if ph itself ends within 10 seconds of it, since the same thing probably ended both. `ph kill-server` forgets the layout on purpose. If `ph` cannot read the saved layout, as after a power cut in the middle of a write, it takes the last one that was whole, from about a second before. The first window says so. If that cannot be read either it starts empty. It keeps the old file beside it as `layout.json.unreadable-<time>`; the first window and `~/.ph/daemon.log` say so. A `settings.json` that it cannot read is kept the same way.

When you lose panes, whatever the cause, ph keeps the layout from before as `~/.ph/layout.json.1`, and the four before that as `.2` to `.5`. To go back to one, outside of ph, since this ends everything that runs in it:

```sh
ph kill-server --force
cp ~/.ph/layout.json.1 ~/.ph/layout.json
ph
```

The daemon notices an agent session a second after its pane's output settles. For Claude Code it reads the session id from Claude's own `~/.claude/sessions/<pid>.json`. For Codex it uses the id in `codex resume <id>` if that is how it was started, else the newest session file in the agent's folder made after it started; two Codex sessions started in one folder at the same moment can be mixed up.

**Your own resume commands.** By default it types `claude --resume <id>` or `codex resume <id>`. If you start agents through a shell function or with a profile, write `~/.ph/resume.conf`, one rule per line: the agent, a match (`*`, or text that appears in the agent's command line), and the command, with `{id}` for the session id. The first matching rule wins:

```
# agent  match                command
claude   my-proxy.example     MY_PROFILE=work claude --resume {id}
claude   *                    MY_PROFILE=home claude --resume {id}
codex    *                    codex resume {id}
```

## Neovim

`C-h/j/k/l` and `C-\` go to Vim or Neovim when it is anywhere in the pane's foreground job, even when another program started it (a notes app, for example), so it moves between its own splits. To leave Neovim at its edge into the next pane, it needs to ask ph to move. vim-tmux-navigator only does that inside tmux. `ph setup --neovim` writes the lines that do (`shell/nvim.lua` in this repository) to `~/.config/nvim/after/plugin/ph.lua`, which is read after plugins, so they win over vim-tmux-navigator's own keys. If your config asks `ph` to move already, it changes nothing.

## Scrolling, copying and zoom

**Scrolling.** The wheel or a swipe over a pane scrolls that pane's history, at the speed of a plain Ghostty window (`mouse-scroll-multiplier` in Ghostty's config changes it). Over a program that asked for the mouse (Claude Code, Neovim, less) the wheel goes to the program instead, as before. It is not a mode: while a pane is scrolled back its border says how far (`30/2957 back · esc returns`) and new output does not move what you are reading. Scroll down to the bottom, or press Escape, and it is live again; the program does not get that Escape. Anything else you type goes to the program and brings the pane back to live too. Plain `PageUp` goes to the program; `C-a PageUp` enters copy mode a page up. Each pane keeps about 50,000 rows of history at 118 columns (48 MiB; fewer rows when the pane is wider), and the history survives detaching.

**Copy mode**, for selecting with the keyboard. Only `C-a [` and `C-a PageUp` enter it: the border says `COPY` and that `q` leaves, and the cursor is copy mode's own. tmux's vi keys work: `h j k l`, `w b e`, `0 ^ $`, `g G`, `H M L`, `C-u C-d C-b C-f`, `v` (or Space) to start a selection, `V` for whole lines, `/` and `?` to search (shown on the status line, matches highlighted), `n N`, `y` or Enter to copy and leave, `q` or Escape to leave. They were checked against tmux 3.4 itself. What you copy goes to the system clipboard through Ghostty (OSC 52), without the newline at its end. Ghostty allows this by default; nothing to enable. It also works over ssh.

**Links.** Click a file that your agent names in its answer, and it opens beside the pane as `ph view` shows it, at the line if the link has one. Click a folder, and Neovim opens beside the pane in that folder, if you have it. The pane has to be the one you are in: the click that brings you to it does only that. A drag that begins on a link selects as always. A web address is your terminal's to open, with shift+cmd+click in Ghostty.

**The mouse.** In a pane whose program did not ask for the mouse, a drag selects inside that pane only and copies when you let go. That is all it does: a live pane stays live, a pane that was scrolled back stays where it is. A light runs through the text so you see what you got. A double click copies a word, a triple click a line. Drag past the top or bottom edge to select more than fits. In Claude Code, Neovim and other programs that take the mouse, the drag goes to the program; hold Shift to use Ghostty's own selection instead, which runs across pane borders. A program's selection looks like ph's if its background is `#32224d`: set that in the program's theme. `ph read <pane> --history` prints a pane's whole text if you want it elsewhere.

**Zoom.** `C-a z` lets the focused pane float over the tab at nearly its full size, and again puts it back. The tab shows a `Z` while zoomed. Moving to another pane (`C-h/j/k/l`, a tab) or splitting unzooms, as in tmux. A zoomed tab stays zoomed after a restart. The sidebar stays beside it. **Full screen** is `C-a Z`: the pane or page has the whole window, over the sidebar too, and again puts it back.
