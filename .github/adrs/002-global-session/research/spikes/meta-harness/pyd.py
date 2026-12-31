# /// script
# requires-python = ">=3.11"
# dependencies = ["pydantic-ai-harness==1.0.0", "pydantic-ai-slim[openai]==2.84.0"]
# ///
"""The same loop on Pydantic's agent and harness: only the model call and the turn differ from meta.py.

The tools, the waiting, the rule for answers, the notes and the marks are ours either way.
"""
import json, os, subprocess, time

# From its second start on the library asks info.pydantic.dev for new versions, once a day, unless told not to.
os.environ |= {"PYDANTIC_AI_NO_VERSION_CHECK": "1", "PYDANTIC_AI_NO_BANNER": "1"}

import meta
from pydantic_ai import Agent, Tool, UsageLimits
from pydantic_ai.capabilities import CompactionThreshold
from pydantic_ai.models.openai import OpenAIChatModel
from pydantic_ai.models.wrapper import WrapperModel
from pydantic_ai.providers.openai import OpenAIProvider
from pydantic_ai_harness.compaction import ClearToolResults, SlidingWindowCompaction, TieredCompaction


async def key():
    return os.environ["MH_API_KEY"]


class Counted(WrapperModel):
    """The caps of the spike and the check on what leaves the machine."""

    async def request(self, messages, settings, params):
        used = json.loads(meta.USAGE.read_text())
        if used["calls"] >= meta.MAX_CALLS or used["tokens"] >= meta.MAX_TOKENS:
            raise SystemExit("the cap of the spike is reached")
        if any(w.lower() in repr(messages).lower() for w in os.environ["MH_NEVER"].split(",")):
            raise SystemExit("a word that must not leave this machine is in the request; stopped")
        began = time.time()
        r = await super().request(messages, settings, params)
        used["calls"] += 1
        used["tokens"] += r.usage.input_tokens + r.usage.output_tokens
        meta.USAGE.write_text(json.dumps(used))
        meta.log("call", secs=round(time.time() - began, 2), into=r.usage.input_tokens, out=r.usage.output_tokens, cached=r.usage.cache_read_tokens, usd=0)
        return r


def told(name):
    """A tool of meta.py, whose errors go back to the model as text, as there."""
    def run(**args):
        meta.log("model", text="", tools=[[name, json.dumps(args)]])
        try:
            out = str(meta.DO[name](**args))
        except Exception as e:
            out = f"error: {e}".replace(meta.HOME, "~")
        meta.log("result", tool=name, text=out)
        return out
    return run


tools = [Tool.from_schema(told(f["name"]), f["name"], f["description"], f["parameters"], sequential=True) for f in (t["function"] for t in meta.TOOLS)]
agent = Agent(
    Counted(OpenAIChatModel(meta.MODEL, provider=OpenAIProvider(base_url=os.environ["MH_API_URL"], api_key=key))),
    tools=tools, model_settings={"max_tokens": 2000},
    # A long day: old results are blanked first, then old turns dropped. Never reached in the five scenes.
    capabilities=[CompactionThreshold(tokens=60_000), TieredCompaction(tiers=[ClearToolResults(keep_turns=5), SlidingWindowCompaction(keep_messages=60)], target_tokens=40_000)],
)
agent.instructions(lambda: meta.picture())  # made anew for each request, and never kept in the history


def turn(talk, text):
    meta.mark("working")
    r = agent.run_sync(text, message_history=talk[1:], instructions=talk[0]["content"], usage_limits=UsageLimits(request_limit=meta.MAX_STEPS))
    talk[1:] = r.all_messages()
    meta.say(r.output)
    meta.log("model", text=r.output, tools=[])


meta.turn = turn
meta.main()
