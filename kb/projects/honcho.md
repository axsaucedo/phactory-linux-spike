# Honcho

Last read: 2026-12-25, its documentation of that day (repository `plastic-labs/honcho` at `69acf8be3`). Tags such as `[docs]` are explained in the [index](../index.md#how-sure-we-are).

**Why it is here:** it is the layer that [Hermes](hermes-agent.md) and OpenClaw both offer for a model of the user, and so the reference for question 3. Not an agent, so questions 1, 5 and 6 do not apply.

## What it is

A server, theirs or your own, that receives every message and reasons about the people in them. Source: https://github.com/plastic-labs/honcho, https://honcho.dev/docs.

## Memory and profile

- **It infers, where the others record.** From what was said it draws conclusions, some that follow and some that are patterns from at least two others, such as "short of time". Beside that a card with the basic facts, and summaries every 20 and 60 messages. `[docs]` [representations](https://honcho.dev/docs/v3/documentation/core-concepts/representation.md), [reasoning](https://honcho.dev/docs/v3/documentation/core-concepts/reasoning.md)
- **Dreaming** goes over the conclusions, replaces old facts and looks for contradictions, after 50 new ones and at least 8 hours. Experimental. Each run and what it changed can be listed. `[docs]` [dreaming](https://honcho.dev/docs/v3/documentation/features/advanced/dreaming.md)
- **Found again** by asking a question that a model answers, or by context put into the prompt; in Hermes how often either happens is a setting, because each is a call. `[docs]`
- **The user** sees and deletes conclusions through a program, not in files. Conclusions can outlive the session they came from, and single messages cannot be deleted. `[docs]` [deleting data](https://honcho.dev/docs/v3/documentation/features/advanced/deleting-data.md)

## What it costs, and where it broke

A model runs on every message. Prices and measured use are not stated on the pages we read. A warning for any such layer: in Hermes an outside memory (AutoMem, not Honcho, in the report) kept the agent's own two files out of new chats, against the documentation, and nothing said so. [Hermes #85622](https://github.com/NousResearch/hermes-agent/issues/85622) `[issue]`

## For ph

**Take nothing now.** A guess about his character is the part of a profile he can check least, and it would send every message to one more service or run one more server. What he has written down about how he works is better, and is in files already.
