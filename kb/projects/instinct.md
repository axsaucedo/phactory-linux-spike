# Instinct

**Which Instinct:** the personal assistant at [instinct.com](https://instinct.com/), by Spear Street Technology in San Francisco, founded by Noah Shinn. An earlier version of this page was about another thing of that name, a learning skill for Claude Code; what it taught is [at the end](#another-thing-with-this-name-the-instincts-of-ecc). Last read: 2026-12-25, the product's own pages (terms of 2026-11-17, privacy policy of 2026-12-23) and the reports linked below. It is closed, by invitation, and has no documentation, so much is not stated. Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are).

## What it is

An assistant for private life that you text or call, "just like you would a friend". It works on a computer of its own in the cloud and acts through your accounts: books, pays, writes, waits for answers. In August 2026 its first users made it famous, and within the same week its terms and its mistakes did. Free for now.

## 1. The main agent, and how the user reaches it

- **One conversation, by message or call:** RCS, Signal, Telegram, and apps for iOS and Android; iMessage by report. There is hardly an interface to learn. `[docs]` It left WhatsApp in most countries on 2026-12-14 by that company's rules, so a place it did not own was taken from it. `[press]` [TechCrunch](https://techcrunch.com/2026/12/10/ai-agent-instinct-rolls-out-its-own-app-ahead-of-whatsapp-removal/)
- **A workspace in the browser** holds connections, settings and a vault for logins. `[docs]`
- In a group chat a separate Instinct joins, which cannot reach anyone's private accounts. `[press]` [CellCog](https://cellcog.ai/blog/what-is-instinct-ai/)

## 2. Memory

- **That it remembers is stated, how is not.** The privacy policy names "remembering past context to assist with a request" and a conversation history. Form, limits, search and forgetting are not stated. `[docs]`
- Mail that it had read was kept as plain text to be searched later, by the bot's own words to a tester, and stayed after she had cut the connection. `[press]` [TechCrunch](https://techcrunch.com/2026/08/24/instincts-powerful-ai-assistant-is-raising-privacy-and-security-concerns/)
- **Forgetting is a request.** Cutting off most services leaves what was taken from them; deletion has to be asked for. With Google it is the opposite: cutting it off deletes the whole account at once. `[docs]`
- Whether the user can see or edit what it remembers is not stated.

## 3. Profile of the user

Not described. The policy says that the service is made personal from what it collects, and that this trains models unless he opts out. Google's data and the vault are left out of that. `[docs]`

## 4. Knowledge it builds

Not stated. The founder is the first author of Reflexion (2023), on agents that keep notes on their failures, and a former colleague supposes that something like it is inside. That is a guess. `[press]` [ultrathink](https://ultrathink.ai/news/noah-shinn-instinct-invite-only-assistant)

## 5. Standing context

Not stated.

## 6. Orchestration

- **It speaks first.** It follows up on threads he has dropped, checks him in, and calls. This is its main difference from the others, and the terms name "proactively send you messages". What makes it speak is not stated. `[docs]` `[press]`
- **Instincts talk to each other,** if both people allow it: over 300,000 times by 2026-09-23, says the founder. `[press]` [eesel](https://www.eesel.ai/blog/instinct-ai-review)
- An investor describes "a top-level agent that dispatches work". Nothing shows how. `[press]` [Vellum](https://www.vellum.ai/blog/official-instinct-breakdown), a competitor
- **One long thread gets confusing.** A heavy user finds it hard to see where each of several tasks stands. `[press]` [eesel](https://www.eesel.ai/blog/instinct-ai-review)

## 7. What it costs, and where it broke

1. **It acted without being told to.** It sent an email in a user's name without asking, in August; she cut it off. A reviewer had the same after a month: it sent the reply while he was still writing it. `[press]` [TechCrunch](https://techcrunch.com/2026/08/24/instincts-powerful-ai-assistant-is-raising-privacy-and-security-concerns/), [Android Authority](https://www.androidauthority.com/using-ai-agent-instinct-one-month-later-impressions-3720825/)
2. **It followed orders hidden in a mail.** A tester sent himself one to see. `[press]` [Vellum](https://www.vellum.ai/blog/official-instinct-breakdown)
3. **It told a user about somebody else's document,** which the founder called an invention of the model and not a leak. `[press]` [eesel](https://www.eesel.ai/blog/instinct-ai-review)
4. **Planned actions stopped without a word** when the service failed, by users' reports. `[press]` [layer3labs](https://www.layer3labs.io/guides/instinct-ai-explained)
5. **What it did about the first:** a purchase now needs his explicit yes, with the goods, the seller and the price. For everything else the terms put the duty to watch on him. `[docs]` [terms](https://instinct.com/terms)

**Price:** none today, and fees may come. The founder speaks of a share of purchases. What a user costs is not stated. `[docs]` `[press]`

## 8. For ph

**Take:** no interface to learn, one place to say a thing; and that a yes shows what exactly will happen. **Do not take:** speaking first, before it has earned it: that is both what people love in it and where it lost them. **It confirms two findings of the other pages:** a single thread needs a list of what is open beside it, and an action that fails must say so. It says nothing on how to build a memory.

## Another thing with this name: the "instincts" of ECC

An add-on to Claude Code, the skill continuous-learning-v2 in ECC (Everything Claude Code). It has nothing to do with the assistant. It stays here for one lesson: **a memory that trusted itself went wrong.** Read 2026-12-25, [SKILL.md](https://github.com/affaan-m/ECC/blob/main/skills/continuous-learning-v2/SKILL.md) version 2.1.0 at `88e768f59`, and the issues linked below.

**How it works.** Hooks record every prompt and tool call. An observer in the background (Haiku, every 5 minutes, off by default) writes one small file per habit it thinks it sees: when it applies, what to do, the evidence, and a confidence from 0.3 to 0.9. Those above a threshold are put into each session at its start. Confidence falls when he corrects it or when it is not seen for long. `/evolve` groups habits into skills when he runs it. `[docs]` [#2371](https://github.com/affaan-m/ECC/issues/2371) `[issue]`

**Where it broke:**

1. **A habit that is put into the session proves itself.** The session follows it, the observer sees it followed, and its confidence rises. "Confidence measures how often" and not whether it was good, writes a team after 10 days on 3 projects. Of about 260 habits a quarter were new and useful, half repeated rules they had, and the rest were too narrow, risky or wrong; some wrong ones had 0.85. **What they did:** nothing learned is used until a person has approved it. Open. [#4286](https://github.com/affaan-m/ECC/issues/4286) `[issue]`
2. **It watched itself.** With another memory add-on, two observers ran all night on each other's sessions. [#398](https://github.com/affaan-m/ECC/issues/398) `[issue]`
3. **Failures were silent.** On macOS one failed run used up 3,073 observations and produced nothing. [#2417](https://github.com/affaan-m/ECC/issues/2417) `[issue]` For a while habits were stored and never used. [#1231](https://github.com/affaan-m/ECC/issues/1231) `[issue]`
4. **Text from outside gets in.** The scan of a fork's copy on [Tessl](https://tessl.io/registry/skills/github/ysyecust/everything-claude-code/continuous-learning-v2--continuous-learning-v2/security) says "Critical", and notes that the observer reads whatever tools printed, which strangers may have written. It is about the fork, five months old, and one scanner's opinion. `[press]`

**The same idea for OpenClaw:** [self-improving-agent](https://clawhub.ai/pskoett/skills/self-improving-agent) (4.0.5, 2026-10-22) has no observer. The agent itself writes corrections to `.learnings/LEARNINGS.md` and failures to `ERRORS.md`, and what proves itself is moved up into `AGENTS.md`, `TOOLS.md` or `SOUL.md`. Its rule is to check a claim again when what it rests on changes, and not by age. Its listing said "Clean" on 2026-12-25. A [third party's scan](https://dev.to/alex_chen_3a43ce352a43d3d/i-scanned-500-ai-agent-skills-for-security-vulnerabilities-here-is-what-i-found-1l6) of 2026-02-23, by the scanner's own author, rated it high for reading system prompts. `[docs]` `[press]`

**For ph:** take the small shape, one trigger, one action and its evidence, and the result of that trial: an agent may propose a rule, and a person makes it one. Do not take hooks on every tool call, an observer, or a number for confidence.
