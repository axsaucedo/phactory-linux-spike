# The phantom for other people: texts and evidence

Belongs to [the proposal](proposed-decisions-and-plan.md). The texts are drafts to build from.

## Texts

### The card, before the first start

```text
This is the phantom: one session that looks after all your others.
Tell it what you want done. It starts the sessions, follows them, and tells you what needs you.

It is Claude Code on your own plan, with the model claude-opus-5-6.
(another one: ph phantom model=ID)
Claude Code will ask once whether you trust ~/.ph/phantom, where it keeps its notes.

Enter  start it        n  use ph without it (ph phantom claude brings it back)
```

Without `claude` on the PATH the second part is: "It needs Claude Code, which is not installed here. The rest of ph works without it."

### The first question, for a new phantom only

Today it is "How do things stand?" (`FIRST` in [lead.rs](../../../src/lead.rs)). It stays so for a folder whose notes have been used. For a new one:

```text
We have not met. In at most 8 lines: who you are and what you do for me, in two sentences. Then the projects below that I worked in lately, by name. Then one offer: to look after one of them, by starting a session there that reads it and stops at a plan. Start nothing before I say yes.
```

Below it ph puts up to five folders from its index of past sessions, the names and when, and no prompt from them. The index has to be made first, since on a first start it may not be there yet. With none: "Ask me which folder I work in."

### Lines of ph's page that change

| Today | Then |
|---|---|
| "A script commits and pushes this folder." | "ph keeps a history of these notes at the end of each turn. If it says that it held a file back, take the secret out of the line it names." |
| "`kb/index.md` names every page: read it at each start" | the same, and it is true, since ph makes the file |
| "such as their private projects" | goes, the sentence before it says it |

### `kb/index.md` and `kb/log.md` at first

```markdown
# Knowledge base

What we know, and why. A page says what is true now, with its date and source. Each page has a line below.

## Decisions

## Learnings

## Projects
```

```markdown
# Log

Each learning and each decision, a line each, with the time in UTC and the source.
```

### Who wrote a message

ph types "not typed by the owner:" ([tell.rs, line 80](../../../src/core/tell.rs)), and the skill tells agents to look for "not typed by the user:" ([skill.md, line 85](../../../src/skill.md)). The log of the phantom looks for the first. `ph-outside` found the same and has it in its branch `texts-true`. One wording everywhere, "not typed by the user:", changed in the same commit in both places, in `harness.rs` and in the workflows.

## How the backup works

- **When:** the hook at the end of each turn of the phantom runs already (`ph phantom-state --hook`). It saves there. Nothing watches the folder, so it costs nothing while nothing happens. What a person changes in their editor is saved after the phantom's next turn.
- **A commit** is one per turn. Its first line is the new line of `kb/log.md` if there is one, else the names of the files. The message goes through the same check as the files.
- **git runs without the person's own git settings for the commit:** no hooks, no signing, and the author is `ph`, so no private address gets in. For sending it needs their login, so there it uses their settings, but no hook of theirs, and not if they lead the address elsewhere.
- **What is read:** ordinary files that end in `.md`, under 1 MB, that are on the list. A link to another place is left out.
- **Sending** goes on in the background, at most every 10 minutes and after a failure at the next turn. If it has not worked for a day it is a row in `ph waiting`, once.
- **Is the address public?** ph asks it for its first line without any login, and also without their git settings: a rewriting of addresses there would else use their key, and a private repository would look public. An answer means that a stranger can read it. It asks again before each sending, since a repository can be made public later. Addresses that begin with `git@` are asked as `https`. Only a server that wants a login at that very `https` address proves that it is private. For all else the page says that ph cannot tell, and sends only if the person says yes to that.
- **What a secret is,** line by line: the first line of a private key; an address with `name:password@` in it; 24 or more letters and digits that look random; a word like password, token or key, followed by "is", ":" or "=" and something with letters and digits. The target of a link within the notes is skipped, and one into the web is not. Since the second reading also: `curl -u`, the cells of a table, one word alone right behind `password:`, a PIN, and the id of a key of AWS.
- **A file with such a line is held back whole,** and its last good version stays. The phantom is told the file and the line number, never the text.
- **If one gets through:** change the secret. Then delete `~/.ph/phantom.git` and the repository, and ph begins a new history. The README says so.

## Evidence

**Measured on 27 December 2026**

Made-up secrets, each as a line that one could type, with gitleaks 8.30.1 and its default rules:

| Line | gitleaks | The stricter check |
|---|---|---|
| a GitHub token | found | found |
| `api_key = "..."` | found | found |
| `password: ...` | found | found |
| a private key | found | found |
| a webhook address with key and token | found | found |
| "the password of ... is ..." | **missed** | found |
| "the token is ..." | **missed** | found |
| `postgres://name:password@host` | **missed** | found |

The stricter check on the real notes, counted only: 725 lines of the knowledge base with 6 wrong alarms, all names of linked files; 1,698 lines of briefs, 386 lines of tasks, rules and backlog and 87 of the log with none. Whether there is a real secret that it misses was not looked at.

The question whether an address is public, tried with one public repository and one that does not exist: an answer for the first, "could not read Username" for the second. A real private one was not tried.

**Only read, not run:** what a new ph shows. It comes from [lead.rs](../../../src/lead.rs), [core/lead.rs](../../../src/core/lead.rs), the workflows [k52](../../../tests/workflows/k52-phantom-is-always-there.wf) and [k48](../../../tests/workflows/k48-phantom-kb-index.wf), and [the report of a test stranger](../../../.github/adrs/004-publish/stranger-report.md) of 25 December, which had no real Claude.

**Nobody has tried:** a first start with a real new Claude account, or a plan without Opus. Step 8 has to do the first, and ask you before it uses an account.

## How others do it

OpenClaw comes closest, read in its pages on [the workspace](https://docs.openclaw.ai/concepts/agent-workspace) and [backup](https://docs.openclaw.ai/cli/backup) on 27 December.

- A new workspace gets its files and a one-time `BOOTSTRAP.md` for the first talk, which is deleted afterwards. We need no such file, since ph knows by itself whether the notes are new.
- It starts a local git by itself if git is there, and recommends a private repository. It lists what to keep out, and leaves that to the user.
- Its full archives hold the credentials, and its page names no scan for secrets.
- Nothing is sent away until the user switches it on.

Hermes shows why a local history is worth it: a background review once [emptied the file about its user](https://github.com/NousResearch/hermes-agent/issues/103419) (from [our page on it](../../../kb/projects/hermes-agent.md)).
