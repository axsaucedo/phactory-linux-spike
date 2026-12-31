"""Stands in for the model with --no-model: the same tools, answers written beforehand."""
import re

SHOP = "~/shop"


def call(name, /, **args):
    import json
    return name, json.dumps(args)


def plan(said, results):
    """The next step for what was said last: tool calls, or a text when there are results."""
    pane = (re.findall(r"^(p\d+) is", said, re.M) or ["?"])[0]
    if said.startswith("[ph] "):
        said = said[5:]
        pane = said.split()[0]
        if "is blocked" in said:
            return f"{pane} asks: may it edit main.go? You said that file stays as it is, so I would say no. What shall I answer?"
        failed = re.findall(r"^(p\d+) is error", said, re.M)
        return f"{failed[0]} failed: export.go needs a database. Shall I start one that fakes it?" if failed else "Finished: " + ", ".join(re.findall(r"^(p\d+) is", said, re.M)) + "."
    if results:
        return "Done as you said: " + "; ".join(r.splitlines()[0] for r in results)
    if "split this job" in said:
        return [call("start_agent", task=f"Write tests for {f} and run them. Touch no other file. Report how many pass.", folder=SHOP) for f in ("cart.go", "prices.go", "export.go")]
    if "rounding" in said:
        return [call("start_agent", task="Fix the rounding in prices.go. Leave main.go as it is.", folder=SHOP, agent="codex")]
    if "yes, let it" in said:
        return [call("send", pane="BLOCKED", text="y", owner_words="yes, let it edit main.go this once")]
    if "every hour" in said:
        return [call("schedule", name="checks", when="hourly", folder=SHOP, command="./checks.sh && git rev-parse HEAD > .checked", skip_if='test "$(git rev-parse HEAD)" = "$(cat .checked 2>/dev/null)"')]
    if "from now on" in said:
        return [call("note", text="Work on export.go always goes to codex."), call("start_agent", task="Write CHANGELOG.md from the last commits.", folder=SHOP)]
    if "export.go looked at" in said:
        return [call("start_agent", task="Review export.go. Change nothing.", folder=SHOP, agent="codex")]
    return "Six panes: see the picture."


def answer(messages):
    last = max(i for i, m in enumerate(messages) if m["role"] == "user")
    picture, _, said = messages[last]["content"].partition("\n\n")
    got = plan(said, [m["content"] for m in messages[last + 1:] if m["role"] == "tool"])
    if isinstance(got, str):
        return {"role": "assistant", "content": got}
    blocked = re.findall(r"^(p\d+) .*\| blocked.*main.go.*started by you", picture, re.M) or ["p0"]
    return {"role": "assistant", "content": None, "tool_calls": [{"id": f"c{i}", "type": "function", "function": {"name": n, "arguments": a.replace("BLOCKED", blocked[-1])}} for i, (n, a) in enumerate(got)]}
