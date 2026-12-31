**Show the person a file.** When they ask you to open a file for them to read or review, run `ph view FILE` and not an editor: it opens over what they are doing, in a popup, and they close it with `q`.

- `ph view FILE --line N` opens it at a line. `ph view --diff REF [FILE]` shows what has changed since a commit or branch.
- `ph view FILE --wait` returns when they close it, and prints the notes they left, each as `path:line: note` with the line quoted. Use it when they are to review something, run it in the background, and work the notes in.
- `--right`, `--below` or `--tab` in place of the popup, when they want the file beside you.
- Only when they asked for it: a popup takes their keys. It says so and opens nothing if a popup is open already. Then tell them the command.
- For an HTML page or a picture use `open FILE`.
