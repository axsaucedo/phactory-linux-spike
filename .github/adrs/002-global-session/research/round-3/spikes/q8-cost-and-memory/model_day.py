"""A day of 40 turns, made from the 19 that were measured (7 in the first round, 12 in the second).
Every number that was not measured is a line in ASSUMED. The first round's values stand behind each."""
from count import PRICE

# measured on Sonnet, "notes" arrangement (count.py, count_b.py)
START = 26100       # context of the very first request, his own settings and plugins left out
REQUESTS = 2.8      # requests in a turn (was 2.5)
GROWTH = 2500       # (was 2900) tokens a turn adds, without the screens it read
OUTPUT = 1630       # (was 1600) tokens written in a turn, thinking included
SCREEN = 2350       # one screen of 110 lines, read as a file
COMPACTED = 27100   # (was 29300) context after a compaction
SUMMARY = 2600      # (was 3000) tokens of the summary
OPUS_MORE = 1.07    # the same 3 turns cost 2.14 times Sonnet, of which 2 is the price

# measured on the helper, 2 calls with 3 screens each: 0.0020 dollars a call, and what comes back into the context of the top
LOOK = 0.0020 / 3   # dollars for one screen (was worked out as 0.0007)
BACK = 450          # tokens for one screen, his question to the helper included (was 100)
ASSUMED = dict(turns=40, screens=80, gaps=2)

def day(top, below=None, turns=40, screens=80, gaps=2, back=BACK, limit=400_000, extra=0):
    i, w, w5, r, o = (x / 1e6 for x in PRICE[top])
    more = OPUS_MORE if top != "sonnet" else 1
    c, usd, tokens = START + extra, (START + extra) * w, START + extra
    pauses = {round(turns * (k + 1) / (gaps + 1)) for k in range(gaps)}
    for t in range(1, turns + 1):
        n = screens / turns
        new = (GROWTH + n * (back if below else SCREEN)) * more
        if t in pauses:                      # more than an hour with no request: all of it is written again
            usd += c * (w - r)
        usd += REQUESTS * c * r + new * w + OUTPUT * more * o
        tokens += REQUESTS * c + new
        c += new
        if c > limit:
            usd += c * r + SUMMARY * o + COMPACTED * w
            c = COMPACTED + extra
    if below:
        p = [x / 1e6 for x in PRICE[below]]
        usd += screens * (LOOK if below == "haiku" else (SCREEN + 1000) * p[2] + 500 * p[4])  # Sonnet as a helper was not run
    return usd, tokens, c

def long_day(screens=(5, 0, 3, 0, 2, 0, 0, 2, 2, 1, 0, 0), size=14900):
    """The 12 turns that were run, by the same sum: how far is it from the 1.73 dollars that were measured?"""
    i, w, w5, r, o = (x / 1e6 for x in PRICE["sonnet"])
    c, usd = START, START * w
    for t, n in enumerate(screens, 1):
        new = GROWTH + n * size
        usd += REQUESTS * c * r + new * w + OUTPUT * o
        c += new
        if t in (7, 12):
            usd += c * r + SUMMARY * o + COMPACTED * w
            c = COMPACTED
    return usd

if __name__ == "__main__":
    print(f"the long day by this sum: {long_day():.2f}, measured 1.73 (without the 15 questions)")
    print("assumed:", ASSUMED)
    row = lambda name, *a, **k: print(f"{name:62} {day(*a, **k)[0]:6.2f} usd  {day(*a, **k)[1] / 1e6:5.1f} M tokens read  ends at {day(*a, **k)[2] / 1000:4.0f}k")
    row("Opus for everything", "opus")
    row("Opus, Sonnet reads the screens", "opus", "sonnet")
    row("Opus, Haiku reads the screens", "opus", "haiku")
    row("  the same, compaction at 100k", "opus", "haiku", limit=100_000)
    row("  the same, and 13 of 25 events never wake it", "opus", "haiku", turns=27, limit=100_000)
    row("Opus for everything, compaction at 100k", "opus", limit=100_000)
    row("Fable for everything", "fable")
    row("Fable, Haiku reads the screens, compaction at 100k", "fable", "haiku", limit=100_000)
    row("Sonnet for everything", "sonnet")
    row("Opus for everything, no pause over an hour", "opus", gaps=0)
    row("Opus for everything, 40 screens and not 80", "opus", screens=40)
    row("Opus+Haiku, 100k, 40 screens", "opus", "haiku", screens=40, limit=100_000)
    row("Opus+Haiku, 100k, 5,000 tokens more standing", "opus", "haiku", limit=100_000, extra=5000)
    print("one night: the first turn of the next day writes the context again:", f"{29300 * 8 / 1e6:.2f} after a compaction, {200000 * 8 / 1e6:.2f} at 200k, on Opus")
