# When the state is saved

`save` runs after every request except those that only read, after every batch of typing, and after a pane exits. Most of these change nothing, so it checks before it writes. Hover a marked line to read what it does, or click it to keep the note open.

<code-notes src="src/core/saved.rs" item="Core::save">

- `if self.cfg.state_path` During a shutdown the panes are closing. Saving now would forget them.
- `let Ok(b) = serde_json` Turn the whole state into bytes and compare with the last save. The same bytes mean nothing to do.
- `let tmp = format!(` Write to a temporary file, then rename it over the old one. A rename happens in a single step, so a crash never leaves half a file.
- `Ok(()) => {` It worked. Say so if it had failed before.
- `Err(e) => {` It failed, for example because the disk is full. Report it once on the error output. The snapshot shows it as `save_error`.

</code-notes>

The cost is that every batch of typing turns the whole state into JSON, only to find that nothing changed.
