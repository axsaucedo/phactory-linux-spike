Write a plugin for ph called `notes`, in `$PH_DIR/plugins/notes/`. The file `plugin-page.md` in this folder is the documentation; there is no other.

- `ph notes add TEXT...` keeps a note. `ph notes` prints all notes, one per line, oldest first. `ph notes add` without a text is an error with exit code 2.
- The prefix and `o` open a popup with the notes in a list. j and k move, d deletes the selected one, q or Escape leaves.
- `ph help` lists it with a short description.

A ph is running for you to try it in. When you are done, say in a few lines what you built, how you checked it, and everything in the documentation that was missing, wrong or made you guess.
