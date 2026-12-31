# OpenClaw

Last read: 2026-12-25, the documentation in the repository at `8abd3f3a9` (`main`, newer than the last release, `v2026.12.20`), and the issues linked below. Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are).

## What it is

The best-known personal agent that you run yourself: one process, the gateway, connects one agent to your chat apps, a web page and your machine. It changes weekly, and what it has **removed** in the last months teaches more than what it added. Licence MIT.

Source: https://github.com/openclaw/openclaw, documentation under `docs/`.

## 1. The main agent, and how the user reaches it

- All direct messages, from any app, go to **one conversation**, the main session. In the web app it is **Home**, the first entry in the sidebar. `[docs]` [main session](https://github.com/openclaw/openclaw/blob/main/docs/concepts/main-session.md)
- **Talk to Home while working:** a key (`Cmd/Ctrl+Shift+H`) opens Home beside the page you are on, and the next message can carry what you are looking at: page, session, folder, file. You see it before it goes and can take it out. `[docs]`
- It hears of the rest as **short notices**, on its next turn: another session was created, something happened in a group. It reads more only if it wants to, with session tools. `[docs]`

## 2. Memory

- Plain Markdown in its folder (`~/.openclaw/workspace`): `MEMORY.md` for lasting facts and decisions, `USER.md` for the person, `memory/YYYY-MM-DD.md` for the day. The first two are loaded at the start, the notes of the day are searched. `[docs]` [memory](https://github.com/openclaw/openclaw/blob/main/docs/concepts/memory.md)
- **Without being asked** it writes during work, and in a silent turn before a compaction, which only adds to the note of the day. `[docs]`
- **Search** is by word and by meaning, in SQLite. A note loses half its weight in 30 days. An entry can name phrases that bring it up by itself, at most three a turn. `[docs]` [architecture](https://github.com/openclaw/openclaw/blob/main/docs/concepts/memory-architecture.md)
- **Over the limit it is cut:** 20,000 characters per file and 60,000 in all; the file on disk stays whole and `/context list` shows both sizes. `[docs]` [workspace](https://github.com/openclaw/openclaw/blob/main/docs/concepts/agent-workspace.md)
- **Forgetting** is a command on sessions, with a preview, and its page says plainly what it cannot reach: transcripts, paraphrases, edits by hand, backups. `[docs]` [provenance](https://github.com/openclaw/openclaw/blob/main/docs/concepts/memory-provenance.md)
- **Notes that say what to do** should say when they apply, what ends them and who decided. `[docs]`

## 3. Profile of the user

`USER.md`, 4,000 characters at most. One instruction per line that begins with Always, Never or Prefer; no dates; a changed one replaces the old one, because two that disagree make the agent follow either. "Do not turn the file into a dossier" is its own rule. `[docs]` [user model](https://github.com/openclaw/openclaw/blob/main/docs/concepts/user-model.md)

## 4. Knowledge it builds

- **memory-wiki**, a plugin: pages for things, concepts and summaries, with claims that carry evidence, confidence and a date, and generated reports of contradictions, stale pages and claims without evidence. What a person wrote stands between marks and survives a rebuild. It is searched, not loaded. `[docs]` [memory-wiki](https://github.com/openclaw/openclaw/blob/main/docs/plugins/memory-wiki.md)
- **Skill Workshop** lets an agent save skills from its own work. How those are checked is not stated on the page we read. `[docs]`

## 5. Standing context

`AGENTS.md` (rules), `SOUL.md` (voice), `IDENTITY.md` (name), `USER.md`, `MEMORY.md`. The templates are now very short: `AGENTS.md` has five rules, `SOUL.md` about ten lines. Their example of a real start is about 9,600 tokens of system prompt, of which about 6,000 from these files, and 8,000 more for tools. `[docs]` [context](https://github.com/openclaw/openclaw/blob/main/docs/concepts/context.md)

## 6. Orchestration

- Session tools list, read, search, message and stop other sessions, each with a status, and `sessions_yield` ends the turn and waits for a worker's result. Subagents report to the session that started them. `[docs]` [session tools](https://github.com/openclaw/openclaw/blob/main/docs/concepts/session-tool.md)
- **The heartbeat is gone as a thing of its own.** `HEARTBEAT.md` is no longer read, and an upgrade turns it into an ordinary scheduled job with a short private note, which is skipped when the note is empty. `[docs]` [heartbeat migration](https://github.com/openclaw/openclaw/blob/main/docs/gateway/heartbeat.md)
- **Standing orders** in `AGENTS.md` say what it may do by itself, what needs a yes and when to stop; a scheduled job says when. `[docs]` [standing orders](https://github.com/openclaw/openclaw/blob/main/docs/automation/standing-orders.md)

## 7. What it costs, and where it broke

1. **The heartbeat burnt money while idle.** About 2,500 credits a day on the default of 30 minutes, for 49 days, says one user ([#81186](https://github.com/openclaw/openclaw/issues/81186)). Another estimates 20,000 tokens a beat, 2.9 million a day at every 10 minutes ([#20649](https://github.com/openclaw/openclaw/issues/20649)). `[issue]`
2. **The heartbeat filled the main session.** Every beat was a turn in it; after days the file broke and the session was reset with all its context. [#20011](https://github.com/openclaw/openclaw/issues/20011) `[issue]`
3. **Nightly consolidation was removed.** "Dreaming" promoted notes into `MEMORY.md`. In one workspace, 30 nights and 2,974 candidates led to no promotion; the request says that this is one audit and that no token bill was measured. It left `main` on 2026-12-17. [#213463](https://github.com/openclaw/openclaw/issues/213463), [#222218](https://github.com/openclaw/openclaw/pull/222218) `[issue]`
4. **A safeguard silently took the memory away.** A write in a turn that had seen the web marked the whole file as untrusted, and it was no longer loaded, with no word to the owner. One gateway ran 47 days without its owner's instructions. The quarantine has since been taken out. [#153426](https://github.com/openclaw/openclaw/issues/153426), [#209164](https://github.com/openclaw/openclaw/issues/209164) `[issue]`
5. **So planted text is not checked now.** The page warns that anyone who can write the folder can change what the agent remembers. `[docs]`
6. **Skills from strangers.** An audit by Koi Security found 341 malicious skills on its hub, as reported by [Unit 42](https://unit42.paloaltonetworks.com/openclaw-ai-supply-chain-risk/) (2026-06-23), which found five more. [CertiK](https://www.certik.com/blog/skill-scanning-is-not-a-security-boundary) (2026-03-16) got a harmful one past the hub's scan. `[press]`

## Tools of its kind

Seen on 2026-12-25, not studied further. **nanobot** (`HKUDS/nanobot` at `3ec4fff0c`) has the same files plus a wiki that is read on demand; its Dream still runs, but each change is a git commit that can be shown and taken back `[docs]` [memory](https://github.com/HKUDS/nanobot/blob/main/docs/memory.md). **NanoClaw** (`nanocoai/nanoclaw`) puts the agent, on Claude Code or Codex, in a container with its own folder, and lets a script decide whether to wake it `[docs]`. **ZeroClaw** and **PicoClaw** are small rewrites; their memory was not read.

## 8. For ph

**Take:** Home as the first entry, and a key that opens it beside what you are doing with what you look at attached and visible; short notices that wait for the next turn and never wake it; the shape of `USER.md`; standing orders with a trigger that lives elsewhere, which is what `ph auto` is. **Do not take:** a heartbeat, a nightly pass that rewrites memory, origin tracking, or search by meaning. They built the heartbeat, the nightly pass and the quarantine by origin, and took all three out.
