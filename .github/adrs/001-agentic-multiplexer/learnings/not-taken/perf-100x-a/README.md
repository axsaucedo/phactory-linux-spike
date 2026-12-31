# How much faster drawing can get, first exploration (findings, not taken)

**What it was.** One of two independent answers (this one by Opus 5.6) to the owner's "i want you to get 100x even more performance improvements. Explore what can be done". Its report, a leaner shader (`lean.glsl`) and a patch for a calmer rest (`calm.patch`) are in `research/spikes/perf-100x-a/`.

**Why it is not in the code.** It was asked for as findings to review. The owner has the two answers as one card (59) and has not picked yet.

**What it found.**
- One picture can get about 2.1 times cheaper at most: Ghostty with no shader is already half of today's picture.
- Nearly all of the gain is in drawing fewer pictures: 10 a second at rest instead of 55 took the GPU from 20% to 3.8% with two agents at work, and Ghostty's CPU from 19.5% to 3.5% of a core.
- "100 times" exists only where ph stops drawing: 0.23% of the GPU at 1 picture a second.
- When an agent asks, ph ticks every 8 ms for 6 s, and only the first 0.7 s need it. One line.
- One shader file was slower than two; nothing in Ghostty shades part of a window.
- Ghostty's shader clock is a 32-bit float, so slow motion driven by it would start to jerk after about 12 days in one window.

## Its commits

Branch `spike/perf-100x-a`, from `22bfa7b`. They are in main's history through the merge of this folder.

- `2995433` chore: a bench that times one picture as Ghostty draws it, for the 100x spike
- `fd9d23b` feat: a leaner shader for the 100x spike, the same picture at two thirds of the cost
- `84e8e5d` feat: a calm rest for the 100x spike: 10 pictures a second on Ghostty's own clock
- `9e5f9bd` chore: the numbers of the quiet runs, and no overlay program: it was never run
- `2bcb05e` test: 180 pictures through every transition are the same with the lean shader
- `0c05cd3` docs: the report of the 100x spike, and what it taught
- `444a7bd` docs: one number in the report as in its table

## The code

`code.patch` is everything the branch changed outside its own spike folder, against `22bfa7b`: 0 lines. Read it, or try `git apply --3way code.patch` on a branch from that commit.
