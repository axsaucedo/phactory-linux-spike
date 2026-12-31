# Grok: Grok Build and Grok Bot

**Which Grok:** xAI's two agents with a memory. **Grok Build** is the coding agent in the terminal, **Grok Bot** the lasting named agents in the cloud, which is the one like OpenClaw. Not meant here: the chatbot, whose memory of 2025 is only background, and `@grok` on X. Last read: 2026-12-25, the user guide in `xai-org/grok-build` at `2bdd1d6a6` (2026-09-29, the newest there), [xAI's post on memory](https://grok.com/news/grok-build-memory) (2026-09-16), and [docs.grok.com/grok-bot](https://docs.grok.com/grok-bot) of the day. Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are).

## 1. The main agent, and how the user reaches it

- **Grok Bot has a primary Bot,** marked with a star: the main point of contact, which "coordinates your other Bots" and is the only one that comes to him by itself. New work starts there, and what keeps coming back with its own sources, rules or schedule gets a Bot of its own. Another Bot can be made primary. Reached on the desktop, the phone, Slack and X. `[docs]` [how it works](https://docs.grok.com/grok-bot/how-grok-bot-works), [bots](https://docs.grok.com/grok-bot/bots)
- **Grok Build has no main session.** `Ctrl+\` opens a dashboard of sessions by state, from which one can answer or start one. `[docs]` [dashboard](https://github.com/xai-org/grok-build/blob/main/crates/codegen/xai-grok-pager/docs/user-guide/23-dashboard.md)

## 2. Memory

**Grok Build** `[docs]` [memory](https://github.com/xai-org/grok-build/blob/main/crates/codegen/xai-grok-pager/docs/user-guide/13-memory.md)

- After each turn it reviews the turn in the background and writes what will last as a small note: conventions, decisions, facts. Left out: the state of a task, unsure conclusions, secrets, and what the repository says already.
- `/dream` folds notes into topic files, one per subject, by itself after 24 hours and 5 sessions. A generated index of bounded size goes into the session once; the agent opens the topics it needs. Scopes: all projects, and one repository with its worktrees.
- Search is by word unless a model for embeddings is set. Old notes of a session lose weight, half in 30 days, and carry a warning to check them; topics do not.
- `/remember` shows the note, and a better wording, before it is saved. `/memory` lists all files, and he can delete there or edit in an editor. "Forget" is best effort.
- The guide calls it experimental and off by default; the post, of an earlier date, presents it as there. We did not run it.

**Grok Bot** `[docs]` [what a Bot remembers](https://docs.grok.com/grok-bot/bots#what-a-bot-remembers)

- Each Bot keeps preferences, rules he gave it, facts, and a dated log of its work. It decides by itself. His name and time zone are shared by all.
- **There is no screen for it.** He asks in the chat what it knows, and corrects or removes by telling it. The form it is stored in is not stated.

## 3. Profile of the user

Grok Build: a topic for preferences in the global scope. Grok Bot: the shared facts and each Bot's preferences. `[docs]`

## 4. Knowledge it builds

Grok Bot saves a skill when asked, and the advice is an order of steps: do it once, make it reliable, save it as a skill, and only then put it on a schedule. It suggests a routine and never sets one up by itself. `[docs]` [skills and routines](https://docs.grok.com/grok-bot/skills-routines-and-automations). Neither says how a wrong note is found, beyond the warning on old ones.

## 5. Standing context

Grok Build reads `AGENTS.md` and its own rules. A Bot has no description any more: what it is for is told in the chat and kept in its memory. Sizes are not stated. `[docs]`

## 6. Orchestration

- Bots write to each other, and he sees the handoff. The advice is one owner per stage, since handing out in parallel makes the work twice. `[docs]`
- **The check-in:** from time to time the primary Bot reads his apps, chats and routines for something worth offering, and says nothing if there is nothing. He can silence the alerts, but turning check-ins off takes a message to support. It moves its own routines from a clock to an event when one fits. `[docs]` [initiative](https://docs.grok.com/grok-bot/initiative)
- Grok Build shows a session as working while anything runs behind it, even after its turn has ended. ph decided the other way ([adrs/agents.md](../../adrs/agents.md)). `[docs]`

## 7. What it costs, and where it broke

No measurement of tokens and no first-hand report of a memory gone wrong was found; Grok Build's repository has issues switched off, and Grok Bot is closed. By its own documentation: all Bots share one computer, its files and its logins, so a careful Bot is no safer than the others; memory "is not a source of truth" for figures that change. `[docs]`

## 8. For ph

**Take:** one agent marked as the first, which is a role that can be moved and not another kind of thing; the list of what is **not** written down, which is the best we found; the topic files with a small index; showing a note before it is saved. **Do not take:** memory he cannot see, or check-ins he cannot switch off.
