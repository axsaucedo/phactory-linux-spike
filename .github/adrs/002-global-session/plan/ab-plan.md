# The global session, built twice overnight: the plan

Written 2026-12-25 22:40 UTC by the phactory creation session, on the owner's word.

## His words

"I do not want you to wait for me to approve the features.md. I want you to move forward with two parallel implementations, as an A/B test, which i want to be fully finished and functional for tomorrow morning. I want A: to be the custom harness, fully integrated and capable to orchestrate even better than what i was able to do with my current master session, significantly more integrated, completely embedded visually, and from state and context to ph. this harness would still run claude -p or such (on my plan) and B: using claude directly, having the same features, i want both be 1-1 or actually the former even better. This is your verification loop and factory source of signal, to ensure parity, etc. It may be that both are the same, so it may just converge and we end up with a single action. But I want you to proceed on this end to end. By tomorrow I want a fully finished product and integrated capability, seamless with all the other features that we are building. But this must be finished and you should proceed with the feedback i gave as the ADRs that you defined and the features.md that you defined, based on my usage today. proceed end to end, and I approve all required approvals."

## What is decided

His notes on the proposed ADR are the ADR. `features.md` is what both build. Neither waits for him.

## Three tracks

| Track | Who | What | Where |
|---|---|---|---|
| **S, the shared part in ph** | Workers of this session | Everything both leads stand on: the way in (φ, `C-a g`, `M-0`), the six notification changes and "needs you", the fleet view, the picture of the fleet as a command, the knowledge base's place and files, starting a worker with a brief and a check | ph, branches merged into main as they pass |
| **A, the custom harness** | The meta-harness session | A lead that is our own program: its own loop, state and context kept by ph, embedded in ph's screen. For its thinking it runs `claude -p` or the like on his plan, never the API | ph, branch `global/a-harness` |
| **B, Claude directly** | Another session | A lead that is interactive Claude Code in the lead's pane, configured: standing instructions, hooks, the same commands of ph. Its first iteration exists | ph, branch `global/b-claude` |

A and B have different builders on purpose: each is the other's check.

## The rule that makes it an A/B test

Both pass the same acceptance file, `acceptance.md` beside `features.md`: one scenario per feature, each a thing a person does and what must then be true in ph (`ph ls --json`, the screen, a file). A scenario that only one side can pass is written down with the reason. Where A and B turn out to be the same code, they are merged and the difference that is left is one setting.

## Gates

1. **Features and acceptance written** (features worker, then me). Both tracks start before it on what his notes already fix, and align when it lands.
2. **The shared part in main**: way in and notifications first.
3. **Each track runs its own scenarios green** on a ph daemon of its own with a scripted model, then with a real model on his plan.
4. **Parity**: a fresh worker runs every scenario against A and against B and writes the table.
5. **Integration**: what passed is merged into main, the staging copy is rebuilt with it, and the lead is one key away in `ph --dev`.
6. **The report** for the morning: what each can do, where they differ, which I would keep, what is not finished.
