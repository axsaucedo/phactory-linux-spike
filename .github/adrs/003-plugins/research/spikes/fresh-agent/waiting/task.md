Write a plugin for ph called `waiting`, in `$PH_DIR/plugins/waiting/`. The file `plugin-page.md` in this folder is the documentation; there is no other.

- While `ph waiting feed` runs, ph's sidebar has an entry with how many panes are blocked right now, and the status line names the pane that was blocked last and what it asks. With none blocked the entry says 0 and the status line has nothing of yours.
- `ph waiting` prints the blocked panes, one per line, and exits with 1 if there are none.
- It keeps a history, one line each time a pane becomes blocked, and the prefix and `u` open it in a popup, newest first; q or Escape leaves.

A ph is running for you to try it in. A program in a pane becomes blocked when it prints the sequence ESC ] 7501 ; state=blocked:kind=question:msg=BASE64 ESC \ and stops being so with state=idle. When you are done, say in a few lines what you built, how you checked it, and everything in the documentation that was missing, wrong or made you guess.

You have 38 tool calls, so put several steps in one. Write files with the shell: the file tools reach only this folder.
