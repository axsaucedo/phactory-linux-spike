#!/usr/bin/env python3
"""The first round: candidates A to D. Writes everything in branding/candidates/. Run: python3 branding/build.py candidates

Every path here is drawn by hand. The script only stamps each drawing into its
treatments, so that a change of one line in a ghost reaches all of its files.
Needs rsvg-convert and magick, and ffmpeg for the MP4s.
"""
import math
import pathlib
import re
import shutil
import subprocess
import tempfile

HERE = pathlib.Path(__file__).parent
PURPLE, PINK, BLUE = "#a870ff", "#ff5e87", "#00b0ff"  # src/look.rs, the theme `purple`
INK, NIGHT, PAPER = "#22182f", "#0e0a16", "#ffffff"


def oval(cx, cy, rx, ry, a=0):
    dx, dy = ry * math.sin(math.radians(a)), ry * math.cos(math.radians(a))
    p, q = f"{cx + dx:.1f} {cy - dy:.1f}", f"{cx - dx:.1f} {cy + dy:.1f}"
    return f"M{p}A{rx} {ry} {a} 1 1 {q}A{rx} {ry} {a} 1 1 {p}Z"


# Drawn on 512 x 512. `turn` is the tilt in degrees, below 0 to the left.
GHOSTS = {
    "a": dict(  # the glider, to the right
        turn=12,
        body="M272 60C352 60 404 120 404 202C404 268 394 324 386 370C381 398 368 414 348 414C322 414 324 382 298 382C272 382 270 418 242 418C214 418 212 386 184 386C158 386 140 414 108 408C86 403 84 386 100 372C130 344 140 280 140 202C140 120 192 60 272 60Z",
        eyes=[(270, 204, 23, 40), (348, 204, 23, 40)],
    ),
    "b": dict(  # the swoop, to the left
        turn=-4,
        body="M196 82C108 82 54 142 54 220C54 282 88 334 128 368C150 387 172 384 186 366C200 348 218 350 230 368C246 392 270 396 288 376C304 358 324 360 342 372C380 398 432 394 464 356C478 339 466 320 448 324C392 334 348 290 330 212C310 132 268 82 196 82Z",
        eyes=[(122, 218, 24, 32, -6), (212, 212, 24, 32, -6)],
    ),
    "c": dict(  # the waver, to the left
        turn=-9,
        body="M256 60C186 60 138 114 138 186L138 212C138 232 122 234 108 218C92 200 66 200 56 220C44 248 92 294 134 300C136 330 132 360 128 388C126 412 138 426 154 426C176 426 176 398 198 398C220 398 220 428 242 428C264 428 264 398 286 398C308 398 308 426 330 426C352 426 350 398 372 396C392 394 398 412 416 406C432 400 430 384 420 374C394 350 380 324 376 298C412 304 452 290 452 262C452 240 426 236 408 242C390 248 374 242 374 222L374 186C374 114 326 60 256 60Z",
        eyes=[(196, 186, 18, 31), (276, 186, 18, 31)],
        smile="M214 244Q236 264 258 244",
    ),
    "d": dict(  # the puff, to the right
        turn=9,
        body="M290 98C388 98 448 162 448 250C448 292 440 324 432 354C424 384 412 398 392 398C364 398 366 364 338 364C310 364 310 402 280 402C250 402 252 366 224 366C198 366 196 396 170 394C138 391 134 330 134 258C132 162 192 98 290 98Z",
        eyes=[(304, 236, 31, 40), (388, 236, 31, 40)],
        bits=[(94, 376, 19), (48, 358, 11)],
    ),
}


def ghost(k, paint, outline=False, eyes=None, line=20, **more):
    """One ghost as a group. The eyes are holes, or `eyes` if given."""
    g = {**GHOSTS[k], **more}
    holes = "".join(oval(*e) for e in g["eyes"])
    smile = g.get("smile", "")
    if outline:
        s = f'<path d="{g["body"]}" fill="none" stroke="{paint}" stroke-width="{line}" stroke-linejoin="round"/>'
        s += f'<path d="{holes}" fill="{paint}"/>' if eyes is None else eyes
        if smile:
            s += f'<path d="{smile}" fill="none" stroke="{paint}" stroke-width="11" stroke-linecap="round"/>'
        s += "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{paint}"/>' for x, y, r in g.get("bits", []))
    else:
        # The smile is a hole too: a mask, since a line cannot be one in a path.
        mask = f' mask="url(#m{k})"' if smile else ""
        s = f'<mask id="m{k}"><path fill="#fff" d="M0 0H512V512H0Z"/><path d="{smile}" fill="none" stroke="#000" stroke-width="12" stroke-linecap="round"/></mask>' if smile else ""
        s += f'<path fill="{paint}" fill-rule="evenodd" d="{g["body"]}{holes if eyes is None else ""}"{mask}/>' + (eyes or "")
        s += "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{paint}"/>' for x, y, r in g.get("bits", []))
    return f'<g transform="rotate({g["turn"]} 256 256)">{s}</g>'


# ph's headings run purple, blue, pink (`rainbow` in view/src/md.rs). On a surface
# the way from blue to pink is grey, so here purple stands between the two.
SOFT = ((0, BLUE), (0.5, PURPLE), (1, PINK))


def rainbow(name="rainbow", drift=0, x1=110, y1=90, x2=420, y2=400, stops=SOFT):
    s = "".join(f'<stop offset="{at}" stop-color="{c}"/>' for at, c in stops)
    return (f'<defs><linearGradient id="{name}" gradientUnits="userSpaceOnUse" spreadMethod="reflect" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" '
            f'gradientTransform="translate({drift:.1f} 0)">{s}</linearGradient></defs>')


RAINBOW = "url(#rainbow)"
TILE = f'<rect width="512" height="512" rx="104" fill="{NIGHT}"/>'


def svg(name, inside, w=512, h=512):
    (HERE / f"{name}.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}">{inside}</svg>\n')


def png(name, wide, to=None, ground=None):
    out = HERE / "png" / f"{to or name}.png"
    cmd = ["rsvg-convert", "-w", str(wide), str(HERE / f"{name}.svg"), "-o", str(out)]
    subprocess.run(cmd + (["-b", ground] if ground else []), check=True)
    return str(out)


def sheet(name, files, across, ground, gap=24):
    subprocess.run(["magick", "montage", *files, "-tile", f"{across}x", "-geometry", f"+{gap}+{gap}", "-background", ground, str(HERE / "sheets" / f"{name}.png")], check=True)


def mascots():
    for k in GHOSTS:
        for tail, under in (("", ""), ("-dark", TILE)):
            svg(f"phantom-{k}{tail}", rainbow() + under + ghost(k, RAINBOW))
            svg(f"phantom-{k}-flat{tail}", under + ghost(k, PURPLE))
            svg(f"phantom-{k}-outline{tail}", rainbow() + under + ghost(k, RAINBOW, True))
    for ground, tail in ((PAPER, ""), (NIGHT, "-dark")):
        sheet("mascots" + (tail or "-light"), [png(f"phantom-{k}{t}{tail}", 360) for t in ("", "-flat", "-outline") for k in GHOSTS], 4, ground)


def rainbows():
    """Three ways to fill it, for the owner to choose from."""
    ways = {"soft": SOFT, "headings": ((0, PURPLE), (0.4, BLUE), (0.8, PINK)), "warm": ((0, BLUE), (0.38, PURPLE), (0.72, PINK), (1, "#ffd27a"))}
    for way, stops in ways.items():
        for tail, under in (("", ""), ("-dark", TILE)):
            svg(f"rainbow-{way}{tail}", rainbow(stops=stops) + under + ghost("a", RAINBOW))
    for ground, tail in ((PAPER, ""), (NIGHT, "-dark")):
        sheet("rainbows" + (tail or "-light"), [png(f"rainbow-{w}{tail}", 360) for w in ways], 3, ground)


# Small sizes, on their own grids: fewer waves, and eyes on whole pixels.
SMALL = {
    "a": ("M9.6 1C13 1 15.2 3.6 15.2 7C15.2 9.6 14 12 13 14C12.2 15.4 10.6 15.4 9.9 14C9.4 13 8.3 13 7.6 13.8C6 15.4 2.6 15.4 .9 13.6C0 12.6 .6 11.6 1.8 11.4C4 11 4.6 8.8 4.8 6.6C5.1 3.2 7 1 9.6 1Z", (8, 12), 5, 4),
    "b": ("M6 1.5C3 1.5 1 4 1 7.2C1 9.8 2 12 3.2 13.6C4.2 14.9 5.8 14.6 6.4 13.4C6.9 12.5 7.9 12.5 8.4 13.4C9.3 15 13 15 15 13C15.8 12 15.2 11 14.2 11.1C11.6 11.2 10.7 8.6 10.3 6.4C9.8 3.6 8.4 1.5 6 1.5Z", (3, 7), 5, 4),
}
BOX = {"a": "53 59 376 376", "b": "46 18 436 436"}  # the full drawing without its margin
STATES = {"idle": "#8a8a8a", "working": "#4fa3ff", "waiting": "#ffd648", "done": "#6cff9e", "failed": "#ff5c5c"}  # draw::state_hue


def eye(x, y, w, h, r):
    return f"M{x + r} {y}H{x + w - r}A{r} {r} 0 0 1 {x + w} {y + r}V{y + h - r}A{r} {r} 0 0 1 {x + w - r} {y + h}H{x + r}A{r} {r} 0 0 1 {x} {y + h - r}V{y + r}A{r} {r} 0 0 1 {x + r} {y}Z"


def small(k, paint, r=1):
    d, xs, y, h = SMALL[k]
    return f'<path fill="{paint}" fill-rule="evenodd" d="{d}{"".join(eye(x, y, 2, h, r) for x in xs)}"/>'


def boxed(name, box, inside):
    (HERE / f"{name}.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{box}">{inside}</svg>\n')


def smalls():
    for k in SMALL:
        big = [(x, y, rx * 1.15, ry * 1.1, *a) for x, y, rx, ry, *a in GHOSTS[k]["eyes"]]
        tiny = rainbow("tiny", 0, 2, 2, 14, 14)
        for tail, paint, r16, r64 in (("", "url(#tiny)", tiny, rainbow()), ("-flat", PURPLE, "", ""), ("-mono", "currentColor", "", "")):
            boxed(f"phantom-{k}-16{tail}", "0 0 16 16", r16 + small(k, paint, 0.6))
            boxed(f"phantom-{k}-32{tail}", "0 0 16 16", r16 + small(k, paint))
            boxed(f"phantom-{k}-64{tail}", BOX[k], r64 + resized(k, RAINBOW if r64 else paint, big))
        for state, paint in STATES.items():
            boxed(f"phantom-{k}-16-{state}", "0 0 16 16", small(k, paint, 0.6))
    for ground, tail in ((PAPER, "light"), (NIGHT, "dark")):
        true, large = [], []
        for t in ("", "-flat"):
            for k in SMALL:
                for n in (16, 32, 64):
                    f = png(f"phantom-{k}-{n}{t}", n)
                    true.append(f)
                    large.append(grown(f, 256))
        sheet(f"small-true-{tail}", true, 6, ground, 12)
        sheet(f"small-enlarged-{tail}", large, 6, ground, 12)
        sheet(f"states-{tail}", [png(f"phantom-{k}-16-{s}", 32, f"phantom-{k}-{s}-32") for k in SMALL for s in STATES], 5, ground, 12)


def resized(k, paint, eyes):
    g = GHOSTS[k]
    return f'<path transform="rotate({g["turn"]} 256 256)" fill="{paint}" fill-rule="evenodd" d="{g["body"]}{"".join(oval(*e) for e in eyes)}"/>'


def grown(file, wide):
    """The same pixels, larger, to see what the small size really shows."""
    out = str(HERE.parents[1] / "tmp" / ("enlarged-" + pathlib.Path(file).name))
    subprocess.run(["magick", file, "-filter", "point", "-resize", f"{wide}x{wide}", out], check=True)
    return out


# The mermaid, about 100 units high, looks to the left.
SKIN, HAIR, TAIL, SCALE = "#ffd9bd", "#ff9f2e", "#16c79a", "#0b9a78"


def mermaid(place, arms, mouth="M41 33Q46 38 51 33"):
    s = f'<path fill="{HAIR}" d="M46 6C68 0 78 18 73 36C70 48 82 56 76 70C62 72 54 60 54 46Z"/>'
    s += f'<path fill="{TAIL}" d="M37 61H61C69 90 48 110 22 100L20 90C35 94 41 82 37 61Z"/>'
    s += f'<path fill="{TAIL}" d="M26 97C15 108 2 107 -6 97C4 95 7 88 4 79C15 79 23 86 26 97Z"/>'
    s += f'<path fill="{SKIN}" d="M43 36H55C56 48 61 54 61 64H37C37 54 42 48 43 36Z"/>'
    s += f'<path d="{arms}" fill="none" stroke="{SKIN}" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/>'
    s += f'<circle cx="43" cy="49" r="5.5" fill="{PINK}"/><circle cx="54" cy="49" r="5.5" fill="{PINK}"/>'
    s += f'<circle cx="47" cy="23" r="16" fill="{SKIN}"/><path fill="{HAIR}" d="M30 21C30 2 64 0 65 25C55 23 46 18 42 11C40 16 36 20 30 21Z"/>'
    s += f'<g fill="{INK}"><circle cx="40" cy="26" r="2.8"/><circle cx="51" cy="26" r="2.8"/></g><path d="{mouth}" fill="none" stroke="{INK}" stroke-width="2.4" stroke-linecap="round"/>'
    return f'<g transform="{place}">{s}</g>'


def looking(eyes, dx, dy, r):
    """Light eyes with a pupil that looks somewhere."""
    return "".join(f'<path fill="#fff" d="{oval(*e)}"/><circle cx="{e[0] + dx}" cy="{e[1] + dy}" r="{r}" fill="{INK}"/>' for e in eyes)


def peers(paint):  # a: she sits on its hand
    # The arm is in the ghost's own group, so that the rainbow runs on through it.
    arm = f'<path d="M356 302C421 314 470 306 505 278" fill="none" stroke="{paint}" stroke-width="42" stroke-linecap="round" transform="rotate(14 256 256)"/>'
    g = arm + ghost("a", paint, eyes=looking([(276, 206, 31, 44), (352, 210, 31, 44)], 9, 20, 16), turn=14)
    return f'<g transform="translate(-52 0)">{g}</g>' + mermaid("translate(396 244) scale(.82)", "M42 44L27 34L20 22M56 45L66 60")


def tows(paint):  # b: she pulls all of it
    happy = f'<path d="M94 226Q122 186 150 226M184 220Q212 180 240 220" fill="none" stroke="#fff" stroke-width="15" stroke-linecap="round"/><path d="M150 262Q172 282 192 260" fill="none" stroke="#fff" stroke-width="11" stroke-linecap="round"/>'
    g = f'<g transform="translate(92 0) scale(.86)">{ghost("b", paint, eyes=happy)}</g>'
    rope = f'<path d="M62 382L160 269Q280 330 377 200" fill="none" stroke="{HAIR}" stroke-width="8" stroke-linecap="round" stroke-linejoin="round"/>'
    puff = f'<path d="M32 352L17 344M44 330L36 315M66 322L67 305" stroke="{BLUE}" stroke-width="6" stroke-linecap="round"/>'
    return g + rope + mermaid("translate(20 350) rotate(-25) scale(.8)", "M42 44L30 54L24 60M56 45L46 60L28 62", "M42 34H50") + puff


def dresses(paint):  # c: it came as a mermaid, she is not amused
    tail = f'<path fill="{TAIL}" d="M146 412C108 438 62 428 42 392C72 392 86 376 82 346C120 348 146 374 152 404Z"/><path fill="{TAIL}" d="M149 258C200 270 326 270 371 258C382 372 314 442 218 442C176 442 148 430 128 416L142 382C180 402 210 386 208 352C206 322 156 310 149 258Z"/>'
    tail += f'<path d="M222 338q17 20 34 0q17 20 34 0q17 20 34 0M240 368q17 20 34 0q17 20 34 0M232 398q17 20 34 0q17 20 34 0" fill="none" stroke="{SCALE}" stroke-width="7" stroke-linecap="round"/>'
    body = f'<path fill="{paint}" d="M262 44C338 44 384 100 384 176C384 224 380 256 374 286C368 312 342 316 330 298C320 284 304 284 294 298C282 316 254 316 242 298C232 284 216 284 206 298C194 316 154 314 148 286C142 256 140 224 140 176C140 100 188 44 262 44Z"/>'
    shells = "".join(f'<path fill="{HAIR}" d="M{x} 262C{x - 34} 258 {x - 38} 222 {x} 218C{x + 38} 222 {x + 34} 258 {x} 262Z"/><path d="M{x} 254V228M{x - 9} 252L{x - 17} 233M{x + 9} 252L{x + 17} 233" stroke="{NIGHT}" stroke-opacity=".35" stroke-width="4" stroke-linecap="round"/>' for x in (226, 310))
    face = looking([(262, 142, 26, 38), (332, 142, 26, 38)], 9, 18, 13) + '<path d="M282 194Q300 206 318 192" fill="none" stroke="#fff" stroke-width="9" stroke-linecap="round"/>'
    return f'<g transform="translate(-14 6) rotate(5 256 256)">{tail}{body}{shells}{face}</g>' + mermaid("translate(400 366) scale(.86)", "M42 44L30 54L40 62M56 45L70 54L60 62", "M42 35H50")


def mermaids():
    for k, draw in (("a", peers), ("b", tows), ("c", dresses)):
        svg(f"micro-mermaid-{k}", rainbow() + draw(RAINBOW))
        svg(f"micro-mermaid-{k}-dark", rainbow() + TILE + draw(RAINBOW))
    for ground, tail in ((PAPER, ""), (NIGHT, "-dark")):
        names = [f"micro-mermaid-{k}{tail}" for k in "abc"]
        sheet("micro-mermaid" + (tail or "-light"), [png(n, 480) for n in names], 3, ground)
        sheet("micro-mermaid-small" + (tail or "-light"), [png(n, 64, f"{n}-64") for n in names], 3, ground, 12)


# The letters are lines with round ends, so that no font is needed. Each has its
# path, from the baseline up, and its width.
LETTERS = {
    "p": ("M0 -100V48M0 -50A50 50 0 1 1 100 -50A50 50 0 1 1 0 -50", 100),
    "h": ("M0 -148V0M0 -54A43 46 0 0 1 86 -54V0", 86),
    "a": ("M100 -100V0M0 -50A50 50 0 1 1 100 -50A50 50 0 1 1 0 -50", 100),
    "c": ("M85 -85A50 50 0 1 0 85 -15", 85),
    "t": ("M22 -136V-36A36 36 0 0 0 58 0H62M0 -100H62", 62),
    "o": ("M0 -50A50 50 0 1 1 100 -50A50 50 0 1 1 0 -50", 100),
    "r": ("M0 -100V0M0 -54A46 46 0 0 1 46 -100H52", 52),
    "y": ("M0 -100V-46A43 46 0 0 0 86 -46M86 -100V4A44 44 0 0 1 42 48H16", 86),
    "n": ("M0 -100V0M0 -54A43 46 0 0 1 86 -54V0", 86),
    "m": ("M0 -100V0M0 -62A37 38 0 0 1 74 -62V0M74 -62A37 38 0 0 1 148 -62V0", 148),
    "P": ("M0 0V-142H44A40 40 0 0 1 44 -62H0", 84),
    "F": ("M0 0V-142H78M0 -74H64", 78),
    " ": ("", 24),
}


def words(text, x, y, size, line, paint, gap=48):
    s = ""
    for i, c in enumerate(text):
        d, w = LETTERS[c]
        s += f'<path transform="translate({x:.1f} {y}) scale({size})" d="{d}" stroke="{paint(i)}"/>' if d else ""
        x += (w + gap) * size
    return f'<g fill="none" stroke-width="{line}" stroke-linecap="round" stroke-linejoin="round">{s}</g>'


def wordmarks():
    for k in SMALL:
        for tail, ink, soft in (("", INK, "#6b5f7d"), ("-dark", "#f4efff", "#a79bbd")):
            x, y, side, _ = map(int, BOX[k].split())
            s = rainbow() + (f'<rect width="1310" height="360" fill="{NIGHT}"/>' if tail else "")
            s += f'<g transform="translate(30 30) scale({300 / side:.3f}) translate({-x} {-y})">{ghost(k, RAINBOW)}</g>'
            # "ph" is the name of the command, so it has the leading colour.
            s += words("phactory", 392, 196, 0.86, 26, lambda i: PURPLE if i < 2 else ink)
            s += words("Phantom Factory", 387, 312, 0.3, 24, lambda i: soft, 52)
            svg(f"wordmark-{k}{tail}", s, 1310, 360)
    for tail in ("", "-dark"):
        sheet("wordmarks" + (tail or "-light"), [png(f"wordmark-{k}{tail}", 1000) for k in SMALL], 1, NIGHT if tail else PAPER, 16)


# The ghosts in characters: a cell is two pixels, one over the other.
PIXELS = {
    "a": """
......#######...
....##########..
....###########.
...############.
...###..##..###.
...###..##..###.
...###..##..###.
...###..##..###.
..#############.
..############..
.#############..
#############...
#######..####...
.####.....##....""",
    "b": """
...#######......
..##########....
.###########....
.############...
.##..##..####...
.##..##..####...
.##..##..####...
.##..##..#####..
.#############..
..#############.
..##############
...#############
...####..######.
....##....###...""",
    "a-mini": """
...#####.
..#######
..##.#.##
..#######
.#######.
###.###..""",
    "b-mini": """
.#####...
#######..
##.#.##..
#######..
.#######.
..###.###""",
}


def terminal():
    rows = {}
    for k, drawn in PIXELS.items():
        px = drawn.strip("\n").split("\n")
        rows[k] = ["".join({"..": " ", "#.": "▀", ".#": "▄", "##": "█"}[a + b] for a, b in zip(*px[i:i + 2])).rstrip() for i in range(0, len(px), 2)]
        (HERE / f"terminal-{k}.txt").write_text("\n".join(rows[k]) + "\n")

    # Drawn from the characters, as a terminal with cells of 10 x 20 shows them.
    def cells(k, x0, y0):
        s = ""
        for y, r in enumerate(rows[k]):
            for x, c in enumerate(r):
                if c != " ":
                    s += f'<rect x="{x0 + 10 * x}" y="{y0 + 20 * y + (10 if c == "▄" else 0)}" width="10.2" height="{20.2 if c == "█" else 10.2}"/>'
        return f'<g fill="{PURPLE}">{s}</g>'
    svg("terminal", f'<rect width="640" height="200" fill="{NIGHT}"/>' + cells("a", 30, 30) + cells("b", 220, 30) + cells("a-mini", 410, 70) + cells("b-mini", 520, 70), 640, 200)
    png("terminal", 1280)


FRAMES, RATE = 50, 25  # 2 seconds


def waved(body, t, way):
    """The path with its lower part moved by a wave that runs from front to back.
    The dome does not move, so the ghost keeps its shape."""
    def move(m):
        x, y = float(m[1]), float(m[2])
        k = min(max((y - 230) / 190, 0), 1)
        k = k * k * (3 - 2 * k)
        turn = 2 * math.pi * (t + way * x / 420)
        return f"{x + 6 * k * math.cos(turn):.1f} {y + 15 * k * math.sin(turn):.1f}"
    return re.sub(r"(-?[\d.]+) (-?[\d.]+)", move, body)


def frame(k, t, box, eyes):
    """The ghost at `t` of its loop, 0 to 1. All of it is sines of whole turns, so the end meets the start."""
    g, wave, way = GHOSTS[k], math.sin(2 * math.pi * t), 1 if GHOSTS[k]["turn"] > 0 else -1
    x, y, side, _ = map(int, box.split())
    d = waved(g["body"], t, way) + "".join(oval(*e) for e in eyes)
    s = f'<rect x="{x}" y="{y}" width="{side}" height="{side}" fill="{NIGHT}"/>'
    s += f'<g transform="translate({way * 8 * math.cos(2 * math.pi * t):.2f} {10 * wave:.2f}) rotate({g["turn"] + way * 2 * math.cos(2 * math.pi * t):.2f} 256 256)"><path fill="{RAINBOW}" fill-rule="evenodd" d="{d}"/></g>'
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{box}">{rainbow(drift=90 * wave)}{s}</svg>'


def glides():
    for k, (wide, tight) in {"a": ("16 22 450 450", "24 38 432 432"), "b": ("20 -8 488 488", "32 4 464 464")}.items():
        eyes = GHOSTS[k]["eyes"]
        big = [(x, y, rx * 1.15, ry * 1.1, *a) for x, y, rx, ry, *a in eyes]
        for size, box, e in ((256, wide, eyes), (64, tight, big)):
            with tempfile.TemporaryDirectory(dir=HERE.parents[1] / "tmp") as d:
                for i in range(FRAMES):
                    f = f"{d}/{i:02}"
                    pathlib.Path(f + ".svg").write_text(frame(k, i / FRAMES, box, e))
                    subprocess.run(["rsvg-convert", "-w", str(size), f + ".svg", "-o", f + ".png"], check=True)
                shots, out = [f"{d}/{i:02}.png" for i in range(FRAMES)], str(HERE / "motion" / f"glide-{k}-{size}")
                subprocess.run(["magick", "-delay", str(100 // RATE), "-loop", "0", *shots, "-layers", "optimize", out + ".gif"], check=True)
                if shutil.which("ffmpeg"):
                    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-framerate", str(RATE), "-i", f"{d}/%02d.png", "-c:v", "libx264", "-crf", "16", "-pix_fmt", "yuv420p", "-movflags", "+faststart", out + ".mp4"], check=True)
                if size == 256:  # every sixth frame, then the last and the first side by side
                    sheet(f"glide-{k}", [shots[i] for i in (*range(0, FRAMES, 6), FRAMES - 1, 0)], 6, NIGHT, 4)


if __name__ == "__main__":
    for d in ("png", "sheets", "motion", "../../tmp"):
        (HERE / d).mkdir(exist_ok=True)
    mascots()
    rainbows()
    smalls()
    mermaids()
    wordmarks()
    terminal()
    glides()
