# Changelog

## 0.1.0, not yet released

The first version meant for people other than its author.

- phactory is the Phantom Factory: a factory of agent sessions that runs in your terminal. The one session that is always there is the phantom. The mascot is a friendly ghost, the theme of everything built in the factory.
- A daemon that owns the panes, and a thin client that draws them in Ghostty, with tabs, splits, a sidebar by project or by tab, a finder, search and copy.
- Agents are seen: who works, who is done, who waits for you, and how many subagents an agent has. Notifications on macOS.
- Agents use it: `ph skill` says how to do a job and `ph help` has every command, and `ph ls --json`, `ph new`, `ph wait`, `ph read` and `ph send` let one agent start and follow others.
- `ph auto`: automations on ph's own clock.
- `ph view`: Markdown as a page, with notes that go back to the agent that asked.
- The look: a Ghostty shader that ph steers, with settings in `ph look`.
- Supported: macOS on Apple silicon with Ghostty 1.4 or newer. Other terminals show ph without the shader's look. Linux is not tried.
