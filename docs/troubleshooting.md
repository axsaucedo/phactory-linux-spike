# When something does not work

Each problem has a check, which changes nothing, and a fix. 2 commands tell the most: `ph setup --check` says how each piece outside ph stands and what puts it right, and `~/.ph/daemon.log` has what the daemon complained about.

**On this page:** [no daemon](#ph-no-daemon), [the daemon has died](#ph-the-daemon-has-died), [another build](#the-running-ph-daemon-is-from-another-build), [no light, only plain lines](#ph-has-no-light-only-plain-lines), [Ghostty before 1.4](#ghostty-is-older-than-14), [ctrl+tab](#ctrltab-does-nothing), [notifications](#notifications-do-not-arrive), [the prefix](#c-a-is-taken-or-does-not-reach-a-program), [C-h, C-j, C-k, C-l](#c-h-c-j-c-k-or-c-l-does-not-reach-a-program), [the palette](#the-palette-needs-fzf), [shift+enter](#shiftenter-sends-the-prompt), [an agent is unknown](#an-agent-is-unknown), [make install](#make-install-stops), [strange colours](#the-window-has-strange-colours-after-ph-was-killed), [a key answers nothing](#a-key-does-not-answer-a-question), [begin again](#begin-again).

## "ph: no daemon"

Commands such as `ph ls` do not start the daemon. Only `ph` and `ph attach` do.

**Check:** the path in the message. It should be `~/.ph/ph.sock` with your home folder written out. If it is another, `PH_SOCK` or `PH_DIR` is set in this shell: `env | grep '^PH_'`.

**Fix:** type `ph` in a terminal window. If it says "the daemon did not answer", the end of `~/.ph/daemon.log` says why.

## "ph: the daemon has died"

The daemon was killed or crashed, and the programs in its panes ended with it. `[detached]` is another case: everything keeps running, or ph was stopped on purpose.

**Fix:** type `ph`. Tabs, splits and folders come back and agents are resumed. If you did not kill it yourself, the end of `~/.ph/daemon.log` may say why.

"the connection to the daemon has ended, and it did not answer" comes when ph cannot tell what became of it: something still takes connections on its socket, but said nothing for 2 seconds. Type `ph` there too.

## "ph does not answer"

The daemon is there and says nothing for 10 seconds: something holds it, such as a stop signal or a disk that hangs. Count what the command was to do as not done, and a `ph done` or `ph needs` as not recorded; the daemon may still do it once it goes on, so look with `ph ls` before you run it again. If it says so each time, `~/.ph/daemon.log` may say why.

## "could not be read and is kept as"

`~/.ph/layout.json` or `~/.ph/settings.json` was damaged, or edited with a slip. ph went on without it and put the old file beside it, under the name in the message.

**Fix:** `ph kill-server`, which ends every pane and forgets the tabs, then put the mended file in its place and type `ph`. Or leave it, and set what you want again with `ph set`.

## "cannot write", with "not saved" before it

ph cannot write into its folder: the disk is full, or `~/.ph` belongs to somebody else or is not writable. What runs goes on. What you set, and tabs that are new, are gone after a restart of ph, until it can write again. It says so once for each cause.

**Fix:** `ls -ld ~/.ph` and `df -h ~` show which it is. Nothing needs to be started again.

## "the comments cannot be written to"

You closed a page, and ph could not put your comments where the session looks for them. They are not lost: the message has the path of the file in `~/.ph/notes/open/` that they are in. ph tries again every 10 seconds, also after a restart, and tells the session when they are in their place.

## "the running ph daemon is from another build"

You installed a new ph, and the daemon of the older one still runs.

**Fix:** `ph restart`. Your window stays, tabs, splits and folders come back and agents are resumed. Other programs in the panes end, so save your work in editors first. `make upgrade` does this step for you.

An older daemon that still understands the new commands says nothing. If something new is missing after an upgrade, `ph restart` is the first thing to try.

## ph has no light, only plain lines

The light, the turning colours and the motion come from a shader in Ghostty. Without it ph draws with characters, which is complete but still.

**Check:** `ph look`. Its last line says who draws.

| It says | Fix |
|---|---|
| the shader is not loaded in this terminal | `ph setup --ghostty`, then reload Ghostty's config (cmd+shift+,), open a new window and type `ph` |
| this window has the shader of another ph | `ph setup --shader`, then the same |
| the shader is off | `ph set shader=on` |
| no window is attached | type `ph` in a window, then ask again from a pane |
| Ghostty's shader draws it | It works. When you are idle the lights rest, a minute after your last key, and on battery after 5 seconds. `ph set colours=always` keeps them on |

In iTerm2, in tmux and in any terminal but Ghostty it is always characters.

## Ghostty is older than 1.4

ph is made and used with Ghostty 1.4. Older versions are not tried as a whole. 2 things are known to be missing:

- Before 1.4 a click on a notification cannot bring the right window to the front.
- Before 1.2 a window does not get a new shader by itself after an upgrade of ph.

**Check:** `echo $TERM_PROGRAM_VERSION` in a Ghostty window, outside ph.

**Fix:** update Ghostty.

## ctrl+tab does nothing

Ghostty and macOS keep ctrl+tab and ctrl+shift+tab for tabs of their own windows.

**Check:** `ph setup --check`. The lines `shader` and `ghostty` should say that they are done.

**Fix:** `ph setup --ghostty`, then reload Ghostty's config (cmd+shift+,). The file it loads gives both keys to ph, in every window of that Ghostty. cmd+shift+] and cmd+shift+[ stay for Ghostty's own tabs.

A terminal without the kitty keyboard protocol sends the same for ctrl+tab as for Tab. There, use a click on the tab or `C-a 1` to `C-a 9`.

## Notifications do not arrive

ph sends none until you switch them on. Before that it only writes down what it would have sent.

**Check:** `ph notify` shows whether they are sent, whether the app is installed, and what was in the way of a click. `ph notify log` shows what was sent, and why the rest was not.

| What you see | Fix |
|---|---|
| `only written down, not sent`, or `off` | `ph set mode=on`. It asks for the app if that is not there |
| `app: not installed` | `ph setup --notify`. If ph was built and not installed, `make install` first |
| macOS never asked, or you closed its question | Closing it counts as a no. Switch φactory on in System Settings, Notifications, then `ph setup --notify` again |
| macOS does not start the app | It is signed by nobody but your own Mac, and software that guards a company's Mac may stop that. ph works without it |
| None for a session that has finished or asked something | Is there a row for it in the sidebar? Only a new row has a notification. While the phantom runs it is told first, and `ph waiting --history` has what never was a row |
| A blocked agent is announced late | It waits 6 seconds, in case you answer. `ph set wait=0` ends that |
| A click brings the wrong window | Allow φactory to control Ghostty in System Settings, Privacy & Security, Automation |
| 2 for each event | A Claude Code hook of yours sends them too: `ph setup --hook` |

`ph notify test` sends 1 at once. Click it from another app.

## C-a is taken, or does not reach a program

`C-a` (ctrl+a) begins most of ph's keys.

- To send one `C-a` to the program in the pane, for the beginning of the line in a shell for example, press it twice.
- For another key: `ph set prefix=C-b`. It is ctrl and a letter, but not `h`, `i`, `j`, `k`, `l` or `m`. `C-a S` has the same setting.
- `ph set prefix=C-a` sets it back.

`C-a ?` shows every key.

## C-h, C-j, C-k or C-l does not reach a program

They move between panes and are ph's, except when Vim or Neovim runs in the pane. In a shell `C-l` therefore does not clear the screen: type `clear`.

**Fix** for one time: `ph send PANE --key C-l` from another pane, where PANE is a name from `ph ls`. There is no setting that gives these keys back.

In Neovim they move between its splits and stop at its edge. `ph setup --neovim` lets them go on to the next pane.

## The palette needs fzf

"the finder needs fzf: brew install fzf" is about `C-a f`, `C-a ?` and the lists of projects and folders.

**Fix:** `brew install fzf`. The daemon looks for it in the `PATH` it was started with. If fzf is in a folder that was not on it then, `ph restart` from a shell that finds it.

## shift+enter sends the prompt

**Check:** `echo $TMUX` in the shell where you typed `ph`. If it prints something, ph runs inside tmux, which does not pass shift+enter on.

**Fix:** leave with `C-a d`, and type `ph` in a Ghostty window without tmux. If your `.zshrc` attaches to tmux by itself, `ph setup --zshrc-tmux` shows the line and what to put round it, so that it does not in ph's panes.

## An agent is unknown

A violet logo, or `unknown`, means that the agent has not said how it is. ph does not guess it from the screen. An agent often says it first when it begins to work, so give it a prompt.

If Claude Code has replied and still shows as working, something runs behind it. `ph setup --notify` adds the hooks that tell ph when a turn has ended.

## make install stops

| It says | Fix |
|---|---|
| `~/.local/bin is not on your PATH` | Add `export PATH="$HOME/.local/bin:$PATH"` to your `.zshrc` and open a new shell |
| `~/.local/bin does not exist` | `mkdir -p ~/.local/bin` |
| `libghostty-vt.a is missing` | `make setup`. It downloads the library, so it needs the network once |

## The window has strange colours after ph was killed

With the shader, ph keeps numbers in the window's colours 16 to 255 and puts them back when it leaves. After `kill -9` it cannot.

**Fix:** type `ph` in that window again, or by hand:

```sh
printf '\e]104\e\\'
```

## A key does not answer a question

Only keys from a window of a terminal app that ph knows answer a session's question or a card on the Phactory Floor. The status line says why one did not.

- **In iTerm2** no key counts for now: ph cannot tell there who types, and says so in the status line at your first key. All else works. Answer in a Ghostty or Terminal window: `ph` opens the same tabs there.
- **"macOS has not said yet" or "could not say":** press it again in a moment. On a busy Mac it takes seconds until macOS has said who signed the app.
- **Through tmux, ssh or a program that types** none counts.

**Check:** `grep '"window"' ~/.ph/log.jsonl | tail -3`. `"terminal":true` is a window whose keys count.

## Begin again

From the least to the most:

| To forget | Do |
|---|---|
| the tabs and panes | `ph kill-server`. It ends every program in them. Settings and automations stay |
| the look, the notifications and the prefix | `ph kill-server`, then `rm ~/.ph/settings.json` |
| the index of past sessions | `rm -r ~/.ph/index`. ph makes it again |
| all that ph keeps | `ph kill-server`, then move the folder away: `mv ~/.ph ~/.ph-old` |

Look into `~/.ph/kept` and `~/.ph/tmp` before you delete the last one, since work of yours may be there. The Ghostty config and the `.zshrc` go on naming files in `~/.ph` until `ph setup --undo`, so do that before, or `ph setup --again` after it. The [README](../README.md#leave-it-or-remove-it) says how to remove ph altogether.

## Nothing here fits

Say what you did, what you saw and what you expected, with what `ph --version` prints, the lines that `ph setup --check` prints, your version of macOS and of Ghostty, and the end of `~/.ph/daemon.log`. Read that and leave out what is private. `~/.ph/log.jsonl` says what was asked of ph and what changed, without what you typed, but it has the names of folders.
