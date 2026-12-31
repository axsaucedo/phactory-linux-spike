// phactory's chrome, drawn by stock Ghostty. `ph setup --shader` writes this file to ~/.ph.
//
// The daemon writes numbers into the palette entries 16 to 255: the box of every pane now and before,
// its state, the tabs, the status line, the selection, and when each of them changed. Ghostty hands the
// live palette to shaders as iPalette. The entries are listed in docs/protocol.md section 10; src/fx.rs
// writes them. Nothing here looks for colours in the picture but the neon that a program asked for, so a
// theme, other shaders and what programs print cannot confuse it. Without the numbers, in any other window or when they do not fit
// this one, the picture passes through untouched. Dark backgrounds only.
//
// Ghostty runs it twice, one after the other, as two files that differ in PART: first the panes with their lines
// and what floats over them, then the tab bar, the status line and the light of the cursor over what that drew.
// In one, every pixel paid for code that only a few of them run, and a picture took twice as long.
//
// Motion is one language: everything goes from where it was to where it goes in MOVE, at once and then
// settling (`ease`); what leads arrives first and what trails catches up.

#define PART 1                  // 2 in the second file (fx::shaders)
#define VERSION 17
#define BASE 16
#define TABS 24
#define PANES 88
#define MAXPANES 20
#define ICONROWS 154           // the places of the 12th pane to the 19th while there are no more than 11
#define NEONROWS 202           // the place of the 20th pane while there is none
#define SEGS 208
#define SEGS_OLD 218
#define LEAD 229
#define NSEGS 10
#define PICK 232
#define POPUP 236
const float MOVE = 200.0, COPY = 300.0;     // ms, as in src/look.rs
const float TURN = 56.0;                    // cells that one turn of the colours takes along a line: SPAN there
const float TAU = 6.28318;

int W(int i) { return int(dot(floor(iPalette[BASE + i] * 255.0 + 0.5), vec3(65536.0, 256.0, 1.0))); }   // 24 bits fit a float exactly
float hi12(int w) { return float((w >> 12) & 0xfff); }
float lo12(int w) { return float(w & 0xfff); }
vec4 rectOf(int a, int b) { return vec4(hi12(a), lo12(a), float((b >> 14) & 0x3ff), float((b >> 4) & 0x3ff)); }  // x y w h, in cells

float NOW, DRIFT;               // the daemon's clock, ms; where the colours are in their turn
float LAP;                      // the clock of what shows an agent at work: a third as fast with lights=20-slow
vec2 CELL, ORG, GRID;           // pixels, pixels, cells
bool FOCUSED, STILL;            // the window has the focus; nothing may move by itself
bool MORE;                      // there are more tabs than the 16 we are told of; cells draw those
bool LOGOS;                     // an agent's state is the colour of its tool's logo, a picture in the cells of the marks; not in ASCII
vec3 PAPER, C1, C2, C3, HAZE;
int PAD;
bool WAITS;                     // C-a was pressed, and ph waits for the key after it: a state, there at once and gone at once
bool HOT = false;               // the icon being drawn stands for such a key
bool ICONS;                     // the signs of the sidebar and the numbers of the tabs are icons
float BLUR = 0.55, SHADE = 1.0; // how soft their edges are, in pixels, and how bright they are: under a popup softer and darker
float SPAN;                     // how many pixels of a line one turn of the colours takes
float SHELF;                    // how far the tab bar reaches down into the first panes' title row
float LEVEL;                    // the light round what is in front: full while he is active, less at rest
float GLOW, REACH;              // how strong the light round a line is, and how far it goes
vec4 NAME; float NAMEAGE;       // the focused pane's name in its title, in pixels, and since when it is in front

// ms since a time stamped by the daemon; huge when it is over (0).
float age(int e16) { return e16 == 0 ? 1e6 : mod(NOW - float(e16 * 4), 262144.0); }
float ease(float a, float d) { float u = 1.0 - clamp(a / d, 0.0, 1.0); return 1.0 - u * u * u * u; }
float trail(float a, float d) { float u = 1.0 - clamp((a / d - 0.16) / 0.84, 0.0, 1.0); return 1.0 - u * u * u; }

// Cells to pixels: left, top, right, bottom.
vec4 px(vec4 r) { return vec4(ORG + r.xy * CELL, ORG + (r.xy + r.zw) * CELL); }
// The panes under the tab bar have their title and top line lower, in the blank row that padding puts under
// the title, so the tabs get room without a row of their own. It fades out within a row for a pane that moves.
float dropOf(vec4 e) {
    return PAD > 0 && e.w - e.y > CELL.y * 7.5 ? floor(CELL.y * 0.40 * clamp(1.0 - (e.y - ORG.y - CELL.y) / CELL.y, 0.0, 1.0)) : 0.0;
}
// The line of a box in its border cells. Without padding it stands nearer their outer side, so that the
// rest is margin for the text; with it there is room for the lines of neighbours to stand apart as well.
// At the top the title sits on it, so there it goes through the middle.
vec4 lineOf(vec4 e) { float x = PAD > 0 ? 0.5 : 0.3; return floor(e + vec4(CELL * vec2(x, 0.5) + vec2(0.0, dropOf(e)), -CELL * vec2(x, PAD > 0 ? 0.45 : 0.35)) + 0.5); }
// Where a pane's text is: its box less border and padding, as layout::inner.
vec4 textOf(vec4 e) {
    vec2 n = (e.zw - e.xy) / CELL + 0.5;
    float side = PAD > 0 && n.x >= 20.0 ? 2.0 : 1.0, top = PAD > 0 && n.y >= 8.0 ? 2.0 : 1.0, bottom = PAD > 1 && n.y >= 8.0 ? 2.0 : 1.0;
    return e + vec4(CELL * vec2(side, top), -CELL * vec2(side, bottom));
}
bool inside(vec2 p, vec4 e) { return p.x >= e.x && p.y >= e.y && p.x < e.z && p.y < e.w; }
float sdRound(vec2 p, vec4 e, float r) {
    vec2 c = (e.xy + e.zw) * 0.5, h = max((e.zw - e.xy) * 0.5, vec2(0.0));
    r = min(r, min(h.x, h.y));
    vec2 d = abs(p - c) - h + r;
    return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0) - r;
}
float sdSeg(vec2 p, vec2 a, vec2 b) { vec2 d = b - a; return length(p - a - d * clamp(dot(p - a, d) / max(dot(d, d), 1e-4), 0.0, 1.0)); }
// How far round the box the nearest point of its edge is, 0..1 clockwise from the top left.
float around(vec2 p, vec4 e) {
    vec2 s = max(e.zw - e.xy, vec2(1.0)), q = clamp(p - e.xy, vec2(0.0), s);
    float l = q.x, r = s.x - q.x, t = q.y, b = s.y - q.y, m = min(min(l, r), min(t, b)), a;
    if (m == t) a = q.x;
    else if (m == r) a = s.x + q.y;
    else if (m == b) a = s.x + s.y + (s.x - q.x);
    else a = 2.0 * s.x + s.y + (s.y - q.y);
    return a / (2.0 * (s.x + s.y));
}
float aa(float d, float w) { return 1.0 - smoothstep(w - 0.55, w + 0.55, d); }   // a stroke or an edge, one pixel soft
float fall(float d, float s) { return exp(-d / (s * REACH)) * GLOW; }            // light round a line

vec3 cycle(float k) {           // the three colours of the theme, as look::cycle
    k = fract(k) * 3.0;
    float u = smoothstep(0.0, 1.0, fract(k));
    return k < 1.0 ? mix(C1, C2, u) : k < 2.0 ? mix(C2, C3, u) : mix(C3, C1, u);
}
// The colour of a line, by where it is in the window. All lines share it, so where two meet they agree, and
// it has no seam. In front it is bright, elsewhere it is the same dimmed.
vec3 field(vec2 p) { return cycle(DRIFT + (p.x + p.y) / SPAN); }
const float DIMMED = 0.50;
const float HAIR = 1.0;         // half of a line: two sharp pixels, one point on his screen
// The light round a line in front: close and faint. A line is seen by its colour, not by its glow.
float halo(float d) { return (exp(-d / (2.2 * REACH)) * 0.24 + exp(-d * d / (90.0 * REACH * REACH)) * 0.07) * GLOW; }
const vec3 BLUE = vec3(0.36, 0.66, 1.0);
vec3 stateColor(int s) { return s == 2 ? BLUE : s == 6 ? vec3(0.70, 0.55, 1.0) : vec3(0.54); }
// What needs the owner is alive too, but each only within its own range, so nobody has to look twice:
// amber between deep orange and gold, green between emerald and mint, red between crimson and coral. They
// turn with the colours, twice as fast. u: where along a line or a word, in turns.
vec3 stateHue(int s, float u) {
    float k = 0.5 + 0.5 * cos(TAU * (u - DRIFT * 2.0));
    if (s == 3) return mix(vec3(1.0, 0.44, 0.04), vec3(1.0, 0.86, 0.28), k);
    if (s == 4) return mix(vec3(0.04, 0.80, 0.42), vec3(0.42, 1.0, 0.62), k);
    if (s == 5) return mix(vec3(1.0, 0.16, 0.28), vec3(1.0, 0.42, 0.42), k);
    return stateColor(s);
}
bool isNews(int s) { return s >= 3 && s <= 5; }

vec3 shine(vec3 base, vec3 c, float a) { a = clamp(a, 0.0, 1.0); return base + c * a * (1.0 - base * 0.6); }
vec3 ink(vec3 base, vec3 c, float a) { return mix(base, c, clamp(a, 0.0, 1.0)); }
// A line in a state's colour and the light round it. The light keeps off the line: added on top it is too
// much for red and green, which are cut off at full, and every amber came out as the same yellow.
vec3 stroke(vec3 base, vec3 c, float line, float light) { return shine(ink(base, c, line), c, light * (1.0 - clamp(line, 0.0, 1.0))); }

float breathe(float a) {        // 6 s of slow breaths, then steady
    float env = 1.0 - smoothstep(4500.0, 6000.0, a);
    return 1.0 - 0.6 * env * (0.5 + 0.5 * cos(a / 1000.0 * TAU / 1.5 + 3.1416));
}
float blink(float a) { return a < 600.0 ? 0.5 + 0.5 * cos(a / 600.0 * 12.566) : 1.0; }   // twice, hard

vec3 src(vec2 p) { return texture(iChannel0, p / iResolution.xy).rgb; }
float inkOf(vec3 c) { return max(c.r, max(c.g, c.b)); }
// How much letter is in a pixel. The daemon draws the letters we colour at full brightness, so how bright
// a pixel is says it, and the letters keep their shape. Anything dimmer is a picture behind the text.
const float FAINT = 0.16;
float letter(vec3 c) { float k = inkOf(c - PAPER); return clamp(k / max(1.0 - inkOf(PAPER), 0.1), 0.0, 1.0) * smoothstep(FAINT * 0.6, FAINT * 1.3, k); }
// Only what is written: a title, the tabs and the status line stand on the plain ground, without the picture.
vec3 plain(vec3 c) { return mix(PAPER, c, smoothstep(FAINT, FAINT * 1.6, inkOf(c - PAPER))); }
vec3 behind(vec3 c) { return mix(c, PAPER, smoothstep(FAINT * 0.6, FAINT * 1.3, inkOf(c - PAPER))); }

// ---- the selection ------------------------------------------------------------------------------------
// One look for all that is selected, whoever drew it: a dark band in the colour of its place, with a neon line round
// all of it and a little light outside. sd: how far outside of it this pixel is; k: how much letter is in it.
const float ROUND_ = 5.0;       // its corners
const float SHED = 6.0;         // how far its light goes, in pixels: as far as rows with neon in them are looked at
vec3 chosen(vec3 base, float k, vec2 s, float sd, float lit) {
    vec3 c = field(s), band = mix(c, C1, 0.45) * 0.32;                // nearer to what leads, or pink that dark is an error's red
    band = ink(band, mix(c, vec3(1.0), 0.20), aa(abs(sd + HAIR), HAIR) * mix(DIMMED, 1.0, lit));
    float far = clamp(1.0 - sd / SHED, 0.0, 1.0), in_ = aa(sd, 0.0);
    return shine(mix(base, ink(band, mix(c, vec3(1.0), 0.82), k), in_), c, far * far * (1.0 - in_) * 0.60 * GLOW * mix(DIMMED, 1.0, lit));
}
// What of ph's own is here: how far outside of it this pixel is, how much of it is there yet or still, and the light that
// says it was copied.
float SD = 99.0, ON = 1.0, COPIED = 0.0;
// How far into a corner a pixel is that has its nearest end at `to`, from side to side and up and down; along a side one of
// the two is ROUND_.
float corner(vec2 to) { return length(ROUND_ - clamp(to, 0.0, ROUND_)) - ROUND_; }
// ph's own, which the numbers say: a run of cells in reading order, from RUN.xy to RUN.zw between the columns LR. What is
// the same for every pixel stands before any condition on one. The boxes are the largest that fit in it: they overlap, so no
// line goes between two rows of it, and one that there is not is far away.
vec4 RUN, BOXES[4]; vec2 LR; int PICKS; float SWEEP;
void picks() {
    PICKS = W(PICK + 3) & 3;
    vec2 a = vec2(hi12(W(PICK)), lo12(W(PICK))), b = vec2(hi12(W(PICK + 1)), lo12(W(PICK + 1))), one = vec2(1.0);
    LR = vec2(hi12(W(PICK + 2)), lo12(W(PICK + 2)) + 1.0); RUN = vec4(a, b);
    vec4 none = vec4(-9.0, -9.0, 0.0, 0.0);
    BOXES = vec4[4](px(a.x <= b.x ? vec4(a, b + one - a) : none), px(a.y < b.y ? vec4(a, LR.y - a.x, b.y - a.y) : none),
        px(a.y < b.y ? vec4(LR.x, a.y + 1.0, b.x + 1.0 - LR.x, b.y - a.y) : none), px(b.y - a.y > 1.0 ? vec4(LR.x, a.y + 1.0, LR.y - LR.x, b.y - a.y - 1.0) : none));
    SWEEP = age(W(PICK + 3) >> 8);
    SWEEP = PICKS == 2 ? ease(SWEEP, COPY) : PICKS == 1 ? ease(SWEEP, MOVE) : 1.0 - ease(SWEEP, MOVE);
}
// Copied, a light runs back through it from where the drag ended and takes it along.
void ours(vec2 s) {
    if (s.x < ORG.x + LR.x * CELL.x || s.x >= ORG.x + LR.y * CELL.x) return;
    SD = min(min(sdRound(s, BOXES[0], ROUND_), sdRound(s, BOXES[1], ROUND_)), min(sdRound(s, BOXES[2], ROUND_), sdRound(s, BOXES[3], ROUND_)));
    ON = SWEEP;
    if (PICKS == 2) {
        // where this pixel is in reading order, in cells from where the drag ended
        float wide = LR.y - LR.x, first = RUN.x, last = (RUN.w - RUN.y) * wide + RUN.z + 1.0, band = max((last - first) / 6.0, 5.0);
        float i = clamp((clamp(floor((s.y - ORG.y) / CELL.y), RUN.y, RUN.w) - RUN.y) * wide + (s.x - ORG.x) / CELL.x, first, last);
        float ahead = ((W(PICK + 3) & 16) != 0 ? i - first : last - i) - SWEEP * (last - first + band);
        ON = smoothstep(-0.5, 0.5, ahead);
        COPIED = (1.0 - ON) * clamp(1.0 + ahead / band, 0.0, 1.0);
    }
}
vec3 selected(vec3 c, vec2 s, float lit) {
    if (PICKS == 0) return c;
    ours(s);
    if (SD > 24.0) return c;
    vec3 col = mix(c, chosen(c, letter(c), s, SD, lit), ON);
    return shine(col, mix(C1, vec3(1.0), 0.45), COPIED * COPIED * (aa(SD, 0.0) * 0.85 + fall(max(SD, 0.0), 6.0) * step(0.0, SD) * 0.6));
}
// A program's own: what it draws on the ground draw::PICKED, in exactly that colour, in cells or in a picture. The daemon
// says whether there is some and in which rows. Ghostty hands us the picture in Display P3 or as it was.
const vec3 PICKED = vec3(50.0, 34.0, 77.0) / 255.0, PICKED_P3 = vec3(48.0, 35.0, 74.0) / 255.0;
bool isPick(vec3 c) { return min(inkOf(abs(c - PICKED)), inkOf(abs(c - PICKED_P3))) < 1.6 / 255.0; }
bool isDark(vec3 c) { return inkOf(c) < 0.27; }                       // neither that ground nor a letter on it; a page's lines are 0.25
// Whether that ground is on both sides of a pixel of a letter along a line, as it is across a stroke. The ones of a large title
// are 14 pixels wide, and the gap between two letters is 3: so each second pixel is looked at. Where an n has its shoulder only
// a line that leans gets out on both sides.
bool between(vec2 s, vec2 d) {
    for (int side = 0; side < 2; side++) {
        bool found = false;
        for (int i = 1; i < 15 && !found; i++) found = isPick(src(s + d * float(i * 2)));
        if (!found) return false;
        d = -d;
    }
    return true;
}
// How much letter is in a pixel of one. A letter has any colour, and a title goes through several: so by the brightest place of
// its stroke, and not by white. A dim word stays dim.
float letterIn(vec3 c, vec2 s) {
    float most = inkOf(c);
    for (int i = 0; i < 8; i++) most = max(most, inkOf(src(s + (i < 4 ? 2.0 : 4.0) * vec2(ivec2(i & 1, 1 - (i & 1)) * ((i & 2) - 1)))));
    return clamp((inkOf(c) - PICKED.b) / (clamp(most, 0.66, 0.90) - PICKED.b), 0.0, 1.0);
}
vec2 neonBy(vec3 v, vec3 k);
vec3 inP3(vec3 c) {
    c = pow((c + 0.055) / 1.055, vec3(2.4));
    c = vec3(0.8225 * c.r + 0.1774 * c.g, 0.0332 * c.r + 0.9669 * c.g, 0.0171 * c.r + 0.0724 * c.g + 0.9108 * c.b);
    return pow(c, vec3(1.0 / 2.4)) * 1.055 - 0.055;
}
bool isThird(vec3 c) { return max(neonBy(c - PAPER, C3).y, neonBy(c - PAPER, inP3(C3)).y) > 0.5; }
// Whether this is the cursor that a page draws, a block in the third colour with a dark letter on it. That letter tells it from
// one of a title in that colour, in which nothing is dark: on a line through the block there is dark with the third colour on
// both sides of it. The block may be lower than the selection, as in a title of two rows. A blank under it has no letter, but it
// is so narrow that all of it is taken for one, and is in one colour too.
bool block(vec3 c, vec2 s) {
    if (!isThird(c)) return false;
    float up = 1.0, down = 1.0;                              // over it and under it is a hair of the ground
    while (up < 160.0 && !isPick(src(s - vec2(0.0, up)))) up++;
    while (down < 160.0 && !isPick(src(s + vec2(0.0, down)))) down++;
    for (int row = 0; row < 8; row++) {
        vec2 at = vec2(s.x, s.y - up + (up + down) * (0.30 + 0.07 * float(row)));
        bool own = isDark(src(at)), both = true;
        for (int side = 0; side < 2; side++) {
            bool dark = own, closed = false;
            for (float i = 1.0; i < 90.0 && !closed; i += i < 24.0 ? 1.0 : 2.0) {
                vec3 v = src(at + vec2(side == 0 ? i : -i, 0.0));
                if (isPick(v)) break;
                if (isDark(v)) dark = true; else if (dark && isThird(v)) closed = true;
            }
            if (closed && !own) return true;
            both = both && closed;
        }
        if (own && both) return true;
    }
    return false;
}
// How far it is from s along d to where the selection ends, seen from inside; ROUND_ if that is further. The dark letter on the
// cursor is no end: behind it the block goes on.
float endOf(vec2 s, vec2 d) {
    if (isPick(src(s + d * ROUND_))) return ROUND_;
    for (float i = 1.0; i <= ROUND_; i++) if (isDark(src(s + d * i))) {
        float far = i + 1.0;
        while (far < 48.0 && isDark(src(s + d * far))) far++;
        return isThird(src(s + d * (far + 1.0))) ? ROUND_ : i - 0.5;
    }
    return ROUND_;
}
// And from outside to where it begins; 99 if that is too far for its light.
float startOf(vec2 s, vec2 d) {
    vec3 far = src(s + d * SHED);
    if (!isPick(far) && !isThird(far) && !isPick(src(s + d * (SHED * 0.5)))) return 99.0;
    for (float i = 1.0; i <= SHED; i++) if (isPick(src(s + d * i))) return i - 0.5;
    return 99.0;
}
// c with the same look on it, in the second file: only the code for it made every picture dearer in the first, by 0.04 ms.
// By then what moves, fades or lies under a popup has another colour, and is the flat purple for as long.
vec3 theirs(vec3 c, vec2 s, float lit) {
    if (block(c, s)) return c;
    if (isPick(c) || (!isDark(c) && (between(s, vec2(1.0, 0.0)) || between(s, vec2(0.0, 1.0)) || between(s, vec2(0.7, 0.7)) || between(s, vec2(0.7, -0.7))))) {
        vec2 to = vec2(min(endOf(s, vec2(1.0, 0.0)), endOf(s, vec2(-1.0, 0.0))), min(endOf(s, vec2(0.0, 1.0)), endOf(s, vec2(0.0, -1.0))));
        return chosen(PAPER, isPick(c) ? 0.0 : letterIn(c, s), s, corner(to), lit);
    }
    float d = 99.0;
    for (int i = 0; i < 8; i++) {
        vec2 v = i < 4 ? vec2(i & 1, 1 - (i & 1)) : vec2(1.0, (i & 1) * 2 - 1);
        d = min(d, startOf(s, (i & 2) == 0 ? v : -v) * (i < 4 ? 1.0 : 1.25));
    }
    return d < SHED ? chosen(c, 0.0, s, d, lit) : c;
}

// ---- neon -----------------------------------------------------------------------------------------------
// What a program draws in draw::NEON. The daemon keeps every other colour of a program off this hue, so a
// pixel of it, however dark, is neon or the edge of a neon letter. Two hues, since Ghostty on macOS hands us
// the picture in Display P3 or as it was. A letter that something else tinted stays the purple it is.
const vec3 NEON = vec3(184.0, 44.0, 255.0) / 255.0, NEON_P3 = vec3(170.0, 56.0, 246.0) / 255.0;
// How bright it is, 1 for all of it, and whether it is neon: how far off the hue, for its brightness.
vec2 neonBy(vec3 v, vec3 k) {
    k -= PAPER;
    float t = dot(v, k) / dot(k, k);
    return vec2(t, (1.0 - smoothstep(0.016, 0.032, length(v - t * k) / max(t, 0.35))) * smoothstep(0.14, 0.22, t));
}
vec2 neonOf(vec3 c) { vec2 a = neonBy(c - PAPER, NEON), b = neonBy(c - PAPER, NEON_P3); return a.y > b.y ? a : b; }
// Its deep form, a ground under letters. Another shader before ours may light it up round every letter, for a
// second or two after the cursor moves, and that takes it off the hue. A ground fills whole cells, so the
// sides of the cell still say what it is, also of one that a separator shares with the next segment. ph's
// selection (draw::PICKED), which programs paint too, is so near it that only its exact colour tells it apart.
const vec3 DEEP = vec3(55.0, 13.0, 77.0) / 255.0;
const float DEEP_PART = 0.30;   // of NEON
bool onDeep(vec2 s) {
    vec2 at = ORG + floor((s - ORG) / CELL) * CELL;
    bool found = false;
    for (int i = 0; i < 6; i++) {                             // three down each side
        vec3 v = src(at + vec2((i & 1) == 0 ? 1.5 : CELL.x - 1.5, mix(1.5, CELL.y - 1.5, float(i / 2) * 0.5))), d = v - DEEP;
        if (inkOf(v) < 0.2 || isPick(v)) return false;   // the plain ground, or a picture on it; a selection
        if (d.r > -0.03 && d.r < 0.25 && abs(d.g) < 0.12 && d.b > -0.04 && d.b < 0.30) found = true;
    }
    return found;
}
// lit: 1 in the pane in front, where it turns and has a light round it; 0 elsewhere, where it is dimmer and
// still; on its way between them while the front moves.
vec3 neon(vec3 c, vec2 s, float lit) {
    vec2 n = neonOf(c);
    float x = (s.x + s.y) / SPAN * 2.0, light = 0.0, spill = 0.0;
    vec3 hue = mix(cycle(x + DRIFT), vec3(1.0), 0.15), rest = mix(cycle(x), vec3(1.0), 0.15);
    // A resting ground is pale: a coloured one is darker than a wallpaper in the channels it lacks, and shows as a dark box.
    vec3 ground = mix(mix(rest, vec3(1.0), 0.50) * 0.16, hue * DEEP_PART, lit), letters = mix(rest * 0.50, hue, lit);
    vec3 is = n.x < DEEP_PART ? ground * n.x / DEEP_PART : mix(ground, letters, min((n.x - DEEP_PART) / (1.0 - DEEP_PART), 1.0));
    bool deep = n.y < 1.0 && inkOf(c) > 0.25 && onDeep(s);
    if (deep) {                                               // letters of any colour on it, their edges, and light on it
        float part = 1.0 - clamp(inkOf(c - DEEP) / 0.70, 0.0, 1.0);
        float wrote = smoothstep(0.20, 0.38, dot(c, vec3(0.30, 0.59, 0.11)));    // that light is dark to the eye, a letter is not
        c = max(c - DEEP * part, vec3(0.0)) * wrote * mix(0.50, 1.0, lit) + ground * mix(1.0, part, wrote);
    } else spill = max(min(c.r / NEON.r, c.b) - c.g - 0.12, 0.0) * (1.0 - smoothstep(0.40, 0.55, inkOf(c)));   // more purple than a picture has
    c = mix(c, PAPER + is - PAPER * n.x, n.y);
    bool shines = lit > 0.0 && GLOW > 0.0 && n.x * n.y < 0.2 && !deep;    // no light on a deep ground: it stains it
    spill *= 1.0 - n.y;
    if (!shines && spill <= 0.0) return c;
    for (int i = 0; i < 12; i++) {
        float a = float(i) * 0.5236, r = (i & 1) == 0 ? 2.5 : 6.0;
        vec2 m = neonOf(src(s + vec2(cos(a), sin(a)) * r * REACH));
        light += smoothstep(0.45, 0.9, m.x) * m.y * ((i & 1) == 0 ? 0.10 : 0.05);   // letters shine, their ground does not
    }
    // Another shader's light round it has the colour it was sent in, and has taken the green out of what is behind.
    float off = min(light * 20.0, 1.0);
    c = max(c - NEON * spill * off, vec3(0.0));
    c.g = max(c.g, 0.7 * min(c.r, c.b) * min(spill * 12.0, 1.0) * off);
    light *= 1.0 - smoothstep(0.40, 0.65, light);     // neon all round: a dark letter on a neon ground, which must stay dark
    return shines ? shine(c, hue, light * GLOW * mix(0.7, 1.0, LEVEL) * lit) : c;
}

// Whether something in neon, or what a program selected, is in this row of the window. Neon reads the picture 19 times
// where all else reads it once, and most rows have none.
bool neonRow(float y) { int k = int(y / 24.0); return y >= 144.0 || (y >= 0.0 && ((W(NEONROWS + k) >> (int(y) - k * 24)) & 1) != 0); }
// Where the first of them begins and the last one ends, light and all, worked out once for a picture: to read a number at
// a computed place, as the row of each pixel does, is slow.
vec2 FEW;
void fewRows() {
    int a = 144, b = -1;
    for (int k = 5; k >= 0; k--) if (W(NEONROWS + k) != 0) a = k * 24 + findLSB(W(NEONROWS + k));
    for (int k = 0; k < 6; k++) if (W(NEONROWS + k) != 0) b = k * 24 + findMSB(W(NEONROWS + k));
    FEW = ((W(4) >> 16) & 0xff) == MAXPANES || GRID.y > 144.0 ? vec2(-1e5, 1e5) : ORG.y + vec2(a, b + 1) * CELL.y + vec2(-1.0, 1.0) * (6.0 * REACH + 1.0);
}
// Whether that is in this row or so near that its light gets here.
bool nearRow(vec2 s) {
    if (s.y < FEW.x || s.y > FEW.y) return false;
    if (((W(4) >> 16) & 0xff) == MAXPANES) return true;       // we are not told where
    vec2 y = floor((s.y - ORG.y + vec2(-1.0, 1.0) * (6.0 * REACH + 1.0)) / CELL.y);
    return neonRow(y.x) || (y.y > y.x && neonRow(y.y));
}
bool neonAt(vec2 s) { return (W(23) & 16) != 0 && nearRow(s); }

// A pixel of a title: the name in front in the turning colours.
vec3 title(vec2 s) {
    vec3 c = src(s);
    if (!inside(s, NAME)) return c;
    float on = smoothstep(0.0, 60.0, ease(NAMEAGE, MOVE) * (NAME.z - NAME.x + 60.0) - (s.x - NAME.x));   // it lights up from the left
    return mix(behind(c), mix(vec3(0.72), mix(field(s), vec3(1.0), 0.25), on), letter(c));
}

// ---- a working agent -----------------------------------------------------------------------------------------
// The marks before the counts of the status line, as shapes of one size on one line, where a font has them in
// three sizes: a triangle for blocked, a disc for done, a cross for error.
const float MARKY = 0.545;      // the middle of a small letter, in cells from its top: marks and logo sit on it
vec3 markOf(vec3 col, vec3 c, vec2 v, int st) {
    float r = CELL.x * 0.31;
    if (st == 4) return ink(col, c, aa(length(v), r + 0.3));
    if (st == 5) return ink(col, c, aa(sdSeg(abs(v), vec2(0.0), vec2(r * 0.72)), 1.15));
    vec2 q = vec2(abs(v.x), v.y - r * 0.16), n = vec2(0.866, -0.5);                 // its corners are round
    float a = dot(q, n) - r * 0.34, b = q.y - r * 0.34;
    return ink(col, c, aa(a > 0.0 && b > 0.0 ? length(q - vec2(r * 0.59, r * 0.34)) : max(a, b), r * 0.32));
}
// A logo, which is a picture: it stays as it is, but for a light that runs over the one of a working agent.
// u: 0 to 1 over its cells.
vec3 logoOf(vec3 pic, float u, int st) {
    if (st != 2 || STILL) return pic;
    float d = (u - fract(LAP / 1500.0) * 2.4 + 0.7) * 3.2;
    return min(pic * 0.70 + smoothstep(0.0, 0.30, inkOf(pic)) * mix(BLUE, vec3(1.0), 0.6) * exp(-d * d) * 0.75 * inkOf(pic), vec3(1.0));
}
// Its pane's line: a light going round, white at its head. The same on the pane in front, over the ring that
// has the line there: he mostly watches the one agent he is with.
vec3 workLine(vec3 col, float d, float per, bool act, float free, float w, int i) {
    float h = STILL ? 0.06 : fract(LAP / 5200.0 - per + float(i) * 0.37), t = exp(-h * 9.0) * (STILL ? 1.0 : smoothstep(0.0, 0.012, h));
    vec3 c = mix(BLUE, vec3(1.0), 0.75 * exp(-h * 30.0));
    return stroke(col, c, aa(d, act ? HAIR * 1.35 : HAIR) * min(t * 1.5, 1.0) * free * w, t * (exp(-d / 3.0) * 0.50 + exp(-d / 9.0) * 0.18) * free * w);
}

// ---- the line round a pane --------------------------------------------------------------------------------
// The two places where the line gives way: to the title, and to the note on the right.
vec2 gapOf(vec4 r, int label) { return vec2(r.x + 2.0 * CELL.x, min(r.x + (2.0 + float(label & 0xff)) * CELL.x, r.z - 2.0 * CELL.x)); }
float noteCells(int i, int g) {   // the note opens and closes from its right end
    float n = float(g & 0xf) * 2.0;
    return (W(230) & 0xff) == i ? mix(float(W(231) & 0xf) * 2.0, n, ease(age(W(230) >> 8), MOVE)) : n;
}
vec2 noteOf(vec4 r, float cells) { return vec2(r.z - (2.0 + cells) * CELL.x, r.z - 2.0 * CELL.x); }

// Distance from q to the pane's line. `free` is 1 where its light may fall: never on the pane's text, in
// the row of a title, nor past the pane. A title is a gap in the line, not a dimmer piece of it: the line ends in two round
// points, and the light falls off from those.
float edge(vec2 q, vec4 r, vec4 L, vec2 gap, vec2 gap2, out float free) {
    vec4 T = textOf(r); r.y += dropOf(r);
    float sd = sdRound(q, L, CELL.x * 0.8), d = abs(sd);
    bool row = q.y < r.y + CELL.y;
    free = sd > 0.0 ? 1.0 - smoothstep(CELL.x * 0.05, CELL.x * 0.25, sd) : smoothstep(0.0, CELL.x * 0.5, max(max(T.x - q.x, q.x - T.z), max(T.y - q.y, q.y - T.w)));
    for (int i = 0; i < 2; i++) {
        vec2 g = i == 0 ? gap : gap2;
        if (g.y <= g.x || q.x <= g.x || q.x >= g.y) continue;
        if (abs(q.y - L.y) <= d + 0.5) d = max(d, min(length(q - vec2(g.x, L.y)), length(q - vec2(g.y, L.y))));
        if (row) free *= 1.0 - smoothstep(0.0, CELL.x * 0.8, min(q.x - g.x, g.y - q.x));
    }
    return d;
}

// What a pane's state adds to its line. w: how much of it, as one state fades into the next.
vec3 stateLine(vec3 col, int st, float sa, float w, float d, float sd, float per, float free, bool act, int i) {
    vec3 c = stateHue(st, per * 2.0);
    float mine = act ? 0.0 : 1.0;    // in front, the ring has the line; the title says the state
    if (st == 3) {                                           // blocked: amber, breathing, leaning in
        float b = breathe(sa), hit = 1.0 - ease(sa, 700.0);
        col = stroke(col, c, aa(d, HAIR) * b * mine * free * w, halo(d) * 1.2 * b * free * mine * w);
        return shine(col, c, exp(-abs(sd + (1.0 - hit) * 46.0) / 5.0) * hit * 0.45 * (sd < 0.0 ? 1.0 : free) * w);   // one ripple inward on arrival
    }
    if (st == 4) {                                           // done: a green light runs the edge once
        float u = clamp(sa / 1200.0, 0.0, 1.0), head = u * u * (3.0 - 2.0 * u);
        float lit = sa < 1600.0 ? smoothstep(0.0, 0.02, head - per) * (1.0 - smoothstep(1200.0, 1600.0, sa) * 0.30) : 0.70;
        col = stroke(col, c, aa(d, HAIR) * lit * mine * free * w, halo(d) * lit * free * mine * w);
        if (sa < 1300.0) { float h = abs(fract(per - head + 0.5) - 0.5); col = shine(col, c, exp(-h * 60.0) * exp(-d / 5.0) * 0.9 * (1.0 - u * u * u) * free * w); }
        return col;
    }
    if (st == 5) {                                           // error: red, two hard blinks
        float k = blink(sa);
        return stroke(col, c, aa(d, HAIR) * k * mine * free * w, halo(d) * k * free * mine * w);
    }
    return st == 2 && !act ? workLine(col, d, per, false, free, w, i) : col;   // in front it goes over the ring, below
}

// ---- the tabs: folders on one line ------------------------------------------------------------------------
// One line runs under all tabs and rises over the one in front.
// How far p is from the line under the tabs, which rises over the box a: up in a quarter of a circle, over in
// another, and down the same way. in_: whether p is under the rise. high: how far it goes up.
float rise(vec2 p, vec4 a, float base, float high, out float in_) {
    float R = max(high * 0.5, 0.01), v = (a.z - a.x) * 0.5 + 2.0 - abs(p.x - (a.x + a.z) * 0.5), t = base - R - p.y;
    float over = v >= R ? abs(t - R) : t >= 0.0 ? abs(length(vec2(v - R, t)) - R) : length(vec2(v, t));
    float foot = v <= -R ? abs(t + R) : t <= 0.0 ? abs(length(vec2(v + R, t)) - R) : length(vec2(v, t));
    bool under = p.y < base && (t >= 0.0 ? (v >= R ? t < R : length(vec2(v - R, t)) < R) : v > -R && length(vec2(v + R, t)) > R);
    in_ = under ? smoothstep(0.0, 1.0, min(over, foot)) : 0.0;
    return min(over, foot);
}

// ---- the logo -------------------------------------------------------------------------------------------------
// The name as a mark of its own, drawn as shapes over the cells that hold it: every round letter is the same
// ring, every line has the same weight, and the phi is that ring with a long stem. The daemon's letters under
// it are what everyone else sees. All in units of the ring's radius, which goes with the font.
float sdArc(vec2 v, float r, vec2 to, float half_) {   // part of a ring: to where its middle points, and half its angle
    float a = acos(clamp(dot(normalize(v + 1e-5), to), -1.0, 1.0));
    if (a <= half_) return abs(length(v) - r);
    vec2 n = vec2(-to.y, to.x) * sign(dot(v, vec2(-to.y, to.x)) + 1e-5), e = (to * cos(half_) + n * sin(half_)) * r;
    return length(v - e);
}
// The curled phi: up from the foot of its stem, over in a small arch, round the ring, and open at the top left.
float sdPhi(vec2 v, float r) {
    float d = min(sdSeg(v, vec2(0.0, -0.4 * r), vec2(0.0, 1.95 * r)), sdArc(v - vec2(0.42, -0.4) * r, 0.42 * r, vec2(-0.371, -0.929), 1.19));
    return min(d, sdArc(v, r, vec2(-0.073, 0.997), 2.405));
}
float sdWord(vec2 v, float r) {  // "actory", from the middle of the a
    float d = min(abs(length(v) - r), sdSeg(v, vec2(r, -r), vec2(r, r)));
    v.x -= 2.72 * r; d = min(d, sdArc(v, r, vec2(-1.0, 0.0), 2.30));
    v.x -= 2.00 * r; d = min(d, min(sdSeg(v, vec2(0.0, -1.75 * r), vec2(0.0, 0.45 * r)), sdSeg(v, vec2(-0.55 * r, -r), vec2(0.66 * r, -r))));
    d = min(d, sdArc(v - vec2(0.55, 0.45) * r, 0.55 * r, vec2(-0.707, 0.707), 0.785));
    v.x -= 2.28 * r; d = min(d, abs(length(v) - r));
    v.x -= 1.80 * r; d = min(d, min(sdSeg(v, vec2(0.0, -r), vec2(0.0, r)), sdArc(v - vec2(0.75, -0.25) * r, 0.75 * r, vec2(-0.609, -0.793), 0.92)));
    v.x -= 2.12 * r; return min(d, min(sdSeg(v, vec2(-0.86 * r, -r), vec2(0.0, 0.94 * r)), sdSeg(v, vec2(0.86 * r, -r), vec2(-0.40 * r, 1.95 * r))));
}
float grain(vec2 p) { return (fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453) - 0.5) / 255.0; }   // hides the steps of a faint light
// White letters on the turning colours, on a ground that stands on the line under the tabs, as a folder does, so
// the letters have all of the row. It is the tab of the lead, his one session behind it: open it has a light edge,
// in front it is lighter as well, and while the lead waits for him the ground has the colour of its state.
vec3 logo(vec3 col, vec2 p, bool whole, float ridge, float base) {
    float r = CELL.y * 0.198, w = max(CELL.y * 0.038, 0.8);
    vec2 at = floor(vec2(ORG.x + CELL.x * 0.75 + r, ORG.y + CELL.y * MARKY)) + 0.5, v = p - at;
    float d = min(sdPhi(v, r), whole ? sdWord(v - vec2(r * 2.80, 0.0), r) : 1e3);
    vec4 e = vec4(ORG.x + 1.5, ridge, ORG.x + CELL.x * (whole ? 8.0 : 2.6), base + 20.0);
    float sd = sdRound(p, e, CELL.y * 0.24), in_ = aa(sd, 0.0) * step(p.y, base), up = clamp((base - p.y) / (base - ridge), 0.0, 1.0), above = step(p.y, base);
    // Blue at full is too light for white letters, so the ground is deep, and light only at its upper edge.
    vec3 fill = cycle(DRIFT + (p.x * 1.6 + p.y) / SPAN) * mix(0.42, 0.62, up);
    int n = W(LEAD), st = n & 0xf;
    bool open = (n & 32) != 0, front = (n & 16) != 0;
    if (open && !front && isNews(st)) fill = stateHue(st, p.x / SPAN) * mix(0.50, 0.72, up);
    else if (front) fill *= 1.45;
    col = shine(col, field(p), fall(max(sd, 0.0), 4.0) * (1.0 - in_) * above * 0.28);
    col = mix(col, fill + grain(p) * 3.0, in_);
    col = shine(col, vec3(1.0), aa(abs(sd + 1.0), 0.5) * (open ? 0.75 : up * up * 0.35) * above);
    return ink(col, vec3(1.0), aa(d, w * 1.10));
}

// ---- the piece at the right -------------------------------------------------------------------------------------
// Something that only moves, from the last tab to the end of the window. It comes out of the line under
// the tabs. FLOW is its own clock: the daemon runs it a little faster while agents work, and rests it with the
// colours. While one of them waits for the owner, a warm light is in it. It is no meter: the marks count.
const float WIDEST = 64.0;      // of the window's cells at most
float FLOW, BUSY, ASKS;         // seconds; how many work and wait, 0 to 1, on their way
// Five strings that leave the line, swing, and share the colours of every other line.
float string_(float x, float i, float base, float high) {
    float on = smoothstep(2.0, 16.0, x), k = i * 0.62;
    float swing = 0.60 * sin(x / 5.6 - FLOW * 0.60 + k) + 0.40 * sin(x / 2.7 + FLOW * 0.38 + k * 1.9);
    return base - on * high * (0.53 - (0.30 + 0.05 * BUSY + 0.11 * sin(x / 15.0 - FLOW * 0.21 + i)) * swing);
}
vec3 strings(vec3 col, vec2 p, float x, float base, float high) {
    for (int n = 4; n >= 0; n--) {
        float i = float(n), y = string_(x, i, base, high), s = (string_(x + 0.1, i, base, high) - y) / (0.1 * CELL.x);
        float d = abs(p.y - y) / sqrt(1.0 + s * s), k = (n == 0 ? 1.0 : 0.62 - 0.10 * i) * (0.80 + 0.20 * BUSY);
        vec3 c = mix(field(p + vec2(i * CELL.x * 5.0, 0.0)), stateHue(3, x / (CELL.x * 20.0)), ASKS * (n == 0 ? 0.9 : 0.15));
        col = stroke(col, c, aa(d, 0.80) * k, (exp(-d / (4.0 * REACH)) * 0.26 + exp(-d / (11.0 * REACH)) * 0.08) * GLOW * k);
    }
    return col;
}
vec3 piece(vec3 col, vec2 p, float left, float base, float ridge) {
    float right = ORG.x + GRID.x * CELL.x, from = max(left + CELL.x * 2.0, right - WIDEST * CELL.x), room = (right - from) / CELL.x, x = (p.x - from) / CELL.x;
    if (x <= 0.0 || p.y > base + 1.0 || room < 6.0) return col;
    int n = W(231);
    BUSY = min(float((n >> 14) & 0x3ff) / 64.0, 1.0); ASKS = min(float((n >> 4) & 0x3ff) / 64.0, 1.0);
    FLOW = float(W(21)) / 250.0;
    return mix(col, strings(col, p, x, base, base - ridge), smoothstep(6.0, 12.0, room) * smoothstep(0.0, 6.0, x) * mix(0.72, 1.0, LEVEL) * (FOCUSED ? 1.0 : 0.6));   // it goes before it is a stub
}

// ---- icons ----------------------------------------------------------------------------------------------------
// The signs of the sidebar and the numbers of the tabs, drawn over their cells. Every glyph is lines round 0, 0 in
// a box from -1 to 1 that it fills evenly to both sides, so that it is in the middle of its cap.
// 1 to 9 a digit, 10 new, 11 automations, 12 projects, 15 settings, 16 keys, 17 search, 20 the space bar.
// g and v: which, and where in that box. px: how many pixels 1 is.
float sdIcon(int g, vec2 v, float px) {
    #define L(a, b, c, d) sdSeg(v, vec2(a, b), vec2(c, d))
    #define A(x, y, r, m, h) sdArc(v - vec2(x, y), r, vec2(cos(radians(m)), sin(radians(m))), radians(h))
    #define O(x, y, r) abs(length(v - vec2(x, y)) - r)
    if (g < 10) v.x /= 0.86;                                         // a digit is narrower than it is high
    if (g == 9) { v = -v; g = 6; }
    if (g == 1) return min(L(-.25, -.58, .25, -1.), L(.25, -1., .25, 1.));
    if (g == 2) return min(A(0., -.46, .54, 290., 100.), min(L(.468, -.19, -.57, 1.), L(-.57, 1., .57, 1.)));
    if (g == 3) return min(A(-.02, -.50, .50, 327.5, 122.5), A(-.02, .46, .54, 32.5, 122.5));
    if (g == 4) return min(L(.28, 1., .28, -1.), min(L(.28, -1., -.64, .42), L(-.64, .42, .64, .42)));
    if (g == 5) return min(min(L(.49, -1., -.45, -1.), L(-.45, -1., -.53, -.10)), min(L(-.53, -.10, -.438, -.031), A(-.05, .42, .58, 4., 136.)));
    if (g == 6) return min(O(0., .44, .56), min(L(.34, -1., -.10, -.62), min(L(-.10, -.62, -.44, -.10), L(-.44, -.10, -.55, .40))));
    if (g == 7) return min(L(-.58, -1., .58, -1.), L(.58, -1., -.18, 1.));
    if (g == 8) return min(O(0., -.54, .46), O(0., .45, .55));
    if (g == 10) return min(L(-1., 0., 1., 0.), L(0., -1., 0., 1.));
    if (g == 11) return min(O(0., 0., 1.), min(L(0., -.55, 0., .04), L(0., .04, .42, .30)));
    if (g == 15) {                                                   // 8 teeth, and where those would run together 6
        float n = px < 4.0 ? 6.0 : 8.0, a = mod(atan(v.y, v.x) + TAU / n * 0.5, TAU / n) - TAU / n * 0.5;
        return min(O(0., 0., .58), sdSeg(length(v) * vec2(cos(a), sin(a)), vec2(.66, 0.), vec2(1., 0.)));
    }
    if (g == 16) return min(min(A(0., -.48, .52, 282.5, 102.5), L(.471, -.26, .12, .10)), min(L(.12, .10, 0., .38), L(0., .98, 0., 1.)));
    if (g == 17) return min(O(-.24, -.24, .76), L(.30, .30, 1., 1.));
    if (g == 20) return min(L(-1., .42, 1., .42), min(L(-1., -.42, -1., .42), L(1., -.42, 1., .42)));
    return min(min(L(-1., .76, -1., -.76), L(-1., -.76, -.28, -.76)), min(min(L(-.28, -.76, .04, -.42), L(.04, -.42, 1., -.42)), min(L(1., -.42, 1., .76), L(1., .76, -1., .76))));
}
float ia(float d, float w) { return 1.0 - smoothstep(w - BLUR, w + BLUR, d); }
float capSize() { return min(floor(CELL.y * 0.70), 2.0 * CELL.x - 1.0); }                       // that of a logo in 2 cells
// The colour of an icon at a place: paler at rest than a line there, or the pink of a theme at half would be the red
// of an error. lit: 1 for what is in front, 0 at rest. A tile is paler still, since there is so much more of it.
vec3 iconInk(vec2 p, float lit) { return mix(field(p), vec3(1.0), 0.30 * (1.0 - lit)); }
float iconDim(float lit) { return mix(DIMMED, 1.0, lit) * SHADE; }
vec3 tileInk(vec3 c, float down, float lit) { return mix(c, vec3(1.0), mix(0.62, 0.42, clamp(down, 0.0, 1.0)) * mix(0.35, 1.0, lit)); }
// The light round an icon that stands for a key while ph waits for one. It keeps to its row, which is where the icon is drawn.
vec3 aura(vec3 col, vec2 p, vec2 at, float sd) {
    return shine(col, iconInk(p, 1.0), exp(-max(sd, 0.0) / 4.0) * step(0.0, sd) * smoothstep(12.0, 7.0, sd) * 0.85 * smoothstep(CELL.y * 0.50, CELL.y * 0.40, abs(p.y - at.y - capSize() * 0.5)) * SHADE);
}
int TINT = 0;                   // the state whose colour a tile has, 0 for that of the theme
// A soft tile with its upper left corner at `at`, and in it a hole of what is `on` in it.
vec3 tile(vec3 col, vec2 p, vec2 at, float lit, float on) {
    float S = capSize();
    vec2 v = p - at - S * 0.5;
    if (HOT) col = aura(col, p, at, sdRound(v, vec4(-S, -S, S, S) * 0.5, S * 0.27));
    return mix(col, tileInk(TINT > 0 ? stateHue(TINT, 0.5) : iconInk(p, lit), v.y / S + 0.5, lit) * iconDim(lit), ia(sdRound(v, vec4(-S, -S, S, S) * 0.5, S * 0.27), 0.0) * (1.0 - on));
}
// How much of a letter of the terminal's is at v from the middle of its cell.
float letterAt(vec2 v, vec2 mid) {
    return abs(v.x) < CELL.x * 0.5 ? clamp(inkOf(src(floor(mid + v) + 0.5) - PAPER) / max(SHADE, 0.1), 0.0, 1.0) : 0.0;
}
// An icon with its upper left corner at `at`: a hole in a soft tile.
vec3 icon(vec3 col, vec2 p, vec2 at, int g, float lit) {
    float S = capSize(), u = S / 23.0;
    vec2 v = p - at - S * 0.5;
    if (max(abs(v.x), abs(v.y)) > S * 0.5 + (HOT ? 12.0 : 3.0)) return col;
    float w = max(2.4 * u, 1.6), r = (14.0 * u - w) * 0.5;
    return tile(col, p, at, lit, ia(sdIcon(g, v / r, r) * r - w * 0.5, 0.0));
}

vec3 tabBar(vec3 raw, vec2 p, int nTabs) {
    float top = ORG.y, bot = ORG.y + CELL.y;
    // What the window has to spare above is used for the folder's top.
    float base = floor(bot - 1.5 + SHELF), ridge = floor(top + 1.5 - min(ORG.y, 4.0)), high = base - ridge;
    int front = W(10) & 0xff;                                        // 255: past the ones we know, cells draw it
    vec4 a = vec4(ORG.x + hi12(W(8)) * CELL.x, top, 0.0, bot), b = vec4(ORG.x + hi12(W(9)) * CELL.x, top, 0.0, bot);
    a.z = a.x + lo12(W(8)) * CELL.x; b.z = b.x + lo12(W(9)) * CELL.x;
    float ga = age(W(16) >> 8), gu = ease(ga, MOVE);
    // He scrolls the row: all tabs in it are this far from their places, in whole pixels, and go under the marks at its ends.
    // The light goes along: with the tab it rests on, or into the mark that this one goes to.
    bool rolls = (W(16) & 0x40) != 0 && ga < MOVE;
    float roll = rolls ? floor(float((W(20) << 8) >> 8) / 256.0 * CELL.x * (1.0 - gu) + 0.5) : 0.0;
    float ta = age(W(10) >> 8), sm = 0.0;
    if (ta < MOVE && rolls) a = mix(b, a, ease(ta, MOVE));
    else if (ta < MOVE) {            // the leading edge gets there first, the trailing one catches up
        float f = ease(ta, MOVE * 0.7), l = trail(ta, MOVE);
        a.x = mix(b.x, a.x, a.x < b.x ? f : l); a.z = mix(b.z, a.z, a.z > b.z ? f : l);
        sm = 1.0 - l;
    }
    float word = ORG.x + float(W(16) & 0x3f) * CELL.x, clear_ = word, settled = 0.0;
    if (rolls && ta >= MOVE && lo12(W(8)) >= 5.0) a.xz += roll;
    vec3 col = PAPER, text = vec3(0.0), newsC = vec3(0.0);
    float cov = 0.0, newsW = 0.0, last = 0.0;
    vec3 pic = vec3(0.0);                                             // of a logo
    int digit = 0; vec2 digitAt = vec2(0.0);                         // the number that is here as an icon, and its corner
    // Which tab is here, and the colour under every tab with news.
    for (int i = 0; i < 16; i++) {
        if (i >= nTabs) break;
        int nw = W(TABS + i * 4), ow = W(TABS + i * 4 + 1), s = W(TABS + i * 4 + 2), marks = W(TABS + i * 4 + 3), st = (s >> 4) & 7, was = s & 0xf;
        vec2 n = vec2(hi12(nw), lo12(nw)), r = ga < MOVE ? mix(vec2(hi12(ow), lo12(ow)), n, gu) : n;
        if (n.y < 1.0 || n.x + n.y > GRID.x + 0.5) return raw;                    // not a tab of this window
        vec4 t = vec4(ORG.x + r.x * CELL.x, top, ORG.x + (r.x + r.y) * CELL.x, bot);
        settled = max(settled, t.z);
        if (rolls) {
            if (n.y >= 5.0) { t.xz += roll; if (p.x < clear_) { last = max(last, t.z); continue; } }
            else if (abs(t.x - word) < 0.5) clear_ = t.z;
        }
        last = max(last, t.z);
        float sa = age(s >> 8), k = st == 3 ? breathe(sa) : st == 5 ? blink(sa) : 0.9;
        bool news = isNews(st);
        if (p.x < t.x - 24.0 || p.x > t.z + 24.0) continue;
        if (i != front) {
            float g = ease(sa, MOVE), u = (p.x - t.x) / (t.z - t.x);
            bool old = isNews(was) && was != st && sa < MOVE;
            float w = smoothstep(t.x - 4.0, t.x + 6.0, p.x) * (1.0 - smoothstep(t.z - 6.0, t.z + 4.0, p.x)) * (news ? k * g : old ? 0.9 * (1.0 - g) : 0.0);
            newsW += w; newsC += stateHue(news ? st : was, u * 0.8) * w;
        }
        if (!inside(p, t)) continue;
        vec2 q = vec2(p.x - t.x + ORG.x + n.x * CELL.x, p.y);         // this tab's letters, moving with it
        vec3 c = src(q);
        cov = clamp(inkOf(plain(c) - PAPER) * 1.12, 0.0, 1.0);
        text = c / max(inkOf(c), 0.05) * min(inkOf(c) * 1.4, 1.0);
        float x = (q.x - ORG.x) / CELL.x;
        bool faint = inkOf(c - PAPER) < FAINT;                        // a picture behind the text keeps its colours
        float from = n.x + n.y - 2.0 - floor(x);                      // cells from the last mark
        float wide = (W(16) & 0x80) != 0 ? 2.0 : 1.0;                 // a blank between them; a logo has both cells
        if (LOGOS) from = floor(from / wide); else if (wide > 1.0) from = mod(from, 2.0) == 0.0 ? from * 0.5 : -1.0;
        int m = from >= 0.0 && from < 8.0 ? (marks >> (3 * int(from))) & 7 : 0;
        bool more = n.y < 5.0, num = i < 9 && !more && (s & 0x80) == 0;                  // no tab is so narrow: it is the mark that counts those out of the row; a hidden one that he visits has a dot
        digit = 0;
        if (ICONS && num) {     // its number and the blank after it
            digit = i + 1; digitAt = vec2(t.x + CELL.x + 1.0, top + floor(CELL.y * MARKY) - floor(capSize() * 0.5));
            if (floor(x) == n.x + 1.0) cov = 0.0;
        }
        bool key = WAITS && num && floor(x) == n.x + 1.0;             // its number, where it is no icon
        if (more) pic = vec3(0.0);                                    // over a tab that goes under it
        if (LOGOS && m > 0) { cov = 0.0; pic = logoOf(plain(c) - PAPER, (x - n.x - n.y + 1.0) / wide + from + 1.0, m); }
        else if (faint || more) {}
        else if (isNews(m)) text = stateHue(m, 0.0);
        else if (m == 0) {          // a name lights up as the rise comes over it, and changes over to a state's colour
            float over = front == 255 ? 0.0 : smoothstep(a.x - 6.0, a.x + 10.0, p.x) * (1.0 - smoothstep(a.z - 10.0, a.z + 6.0, p.x));
            if (news && i != front) text = mix(vec3(0.69), stateHue(st, (x - n.x) / 14.0), ease(sa, MOVE));
            text = mix(i == front ? vec3(0.69) : text, mix(field(p), vec3(1.0), 0.62), i == front || !news ? over : 0.0);
        }
        if (key) text = vec3(1.0);
    }
    if (MORE && p.x >= (rolls ? settled : last)) return raw;
    int gw = rolls ? 0 : W(20);
    if (gw != 0) {              // a tab that closed: its light goes out while the others move up
        vec4 t = vec4(ORG.x + hi12(gw) * CELL.x, top, 0.0, bot); t.z = t.x + lo12(gw) * CELL.x * (1.0 - gu);
        col = shine(col, mix(vec3(0.6), cycle(DRIFT), 0.6), aa(sdRound(p, t + vec4(2.0, 3.0, -2.0, -3.0), 7.0), 0.0) * (1.0 - gu) * 0.5);
    }
    GLOW *= LEVEL;
    float on = front == 255 ? 0.0 : FOCUSED ? 1.0 : 0.55, in_, tall = front == 255 ? 0.0 : high * (1.0 - sm * 0.25);
    float d = rise(p, a, base, tall, in_), nw = clamp(newsW, 0.0, 1.0);
    vec3 c = field(p), state = newsC / max(newsW, 0.01);
    // What is under the rise hardly has a fill, only a breath of the line's light at its top. A tab with news
    // has the same over the line under it.
    float up = clamp((base - p.y) / high, 0.0, 1.0);
    col = shine(col, state, nw * (1.0 - in_) * step(p.y, base) * exp(-up * 4.0) * 0.16);
    col = shine(mix(col, PAPER, in_), c, in_ * up * up * 0.16 * on);
    // The line: bright over the tab in front and beside it, dimmed further off, in a state's colour under news.
    float near = exp(-max(abs(p.x - (a.x + a.z) * 0.5) - (a.z - a.x) * 0.5, 0.0) / 40.0) * on, low = step(base - 2.0, p.y);
    vec3 lc = mix(c * mix(DIMMED, 1.0, near), state, nw * (1.0 - in_));
    col = stroke(col, lc, aa(d, HAIR), halo(d) * max(near, nw));
    if (p.x < word) col = logo(col, p, word - ORG.x > 5.0 * CELL.x, ridge, base);
    if (p.x > last && (W(15) & 256) == 0) col = piece(col, p, last, base, ridge);
    col = mix(col, text, cov);
    col = col * (1.0 - smoothstep(0.0, 0.30, inkOf(pic))) + pic;
    if (digit > 0) {
        float mid = digitAt.x + capSize() * 0.5;
        HOT = WAITS;
        col = icon(col, p, digitAt, digit, WAITS ? 1.0 : front == 255 ? 0.0 : smoothstep(a.x - 6.0, a.x + 10.0, mid) * (1.0 - smoothstep(a.z - 10.0, a.z + 6.0, mid)));
    }
    return col;
}

// ---- the status line ------------------------------------------------------------------------------------------
// A small battery at the right end says what the machine runs on. On mains power a bolt stands in it. On
// battery a light in it, which wanes to a crescent moon and goes grey as the colours come to rest.
float sdBolt(vec2 v, float s) {
    vec2 a[6] = vec2[6](vec2(0.30, -1.0), vec2(-0.62, 0.16), vec2(-0.06, 0.16), vec2(-0.30, 1.0), vec2(0.62, -0.16), vec2(0.06, -0.16));
    float d = 1e6, in_ = 1.0;
    for (int i = 0, j = 5; i < 6; j = i++) {
        vec2 p = a[i] * s, q = a[j] * s;
        d = min(d, sdSeg(v, p, q));
        if ((p.y > v.y) != (q.y > v.y) && v.x < (q.x - p.x) * (v.y - p.y) / (q.y - p.y) + p.x) in_ = -in_;
    }
    return d * in_;
}
// v: from the middle of its three cells; h: half of its height, which is that of the pieces beside it.
vec3 powerMark(vec3 col, vec2 v, float h, float mains) {
    float w = CELL.x * 1.5 - 6.0, awake = clamp((LEVEL - 0.55) / 0.45, 0.0, 1.0), r = h * 0.46;
    vec3 quiet = mix(vec3(0.40, 0.38, 0.46), C1, 0.35);
    v.x += 2.0;                                                      // its contact stands out at the right
    float sd = sdRound(v, vec4(-w, -h, w, h), h * 0.45);
    col = ink(col, quiet * 0.30, aa(sd, 0.0));
    col = ink(col, quiet, aa(min(abs(sd + 0.75), sdSeg(v, vec2(w + 3.0, -h * 0.28), vec2(w + 3.0, h * 0.28)) - 0.8), HAIR * 0.75));
    vec2 o = v + vec2(0.0, (1.0 - mains) * h * 0.6);                 // the bolt comes down into it
    float bolt = sdBolt(o, h * 0.74), moon = max(length(v) - r, r * 0.94 - length(v - vec2(0.62, -0.36) * r * (1.0 + 3.0 * awake)));
    vec3 lamp = mix(quiet, mix(cycle(DRIFT), vec3(1.0), 0.25), awake);
    col = ink(col, lamp, aa(moon, -0.1) * (1.0 - mains));
    return ink(col, mix(C1, vec3(1.0), 0.40), aa(bolt, 0.0) * mains);
}
vec3 segColor(int kind, float u) { return kind == 6 ? cycle(DRIFT) : kind == 1 ? HAZE : stateHue(kind, u); }
vec3 statusBar(vec3 raw, vec2 p, float top) {
    // The capsules reach out of the row below, into what the window has to spare.
    float bot = top + CELL.y, under_ = min(iResolution.y - bot, 3.0) - 1.0, u = ease(age(W(228) >> 8), MOVE), cov = p.y < top ? 0.0 : clamp(inkOf(plain(raw) - PAPER) * 1.1, 0.0, 1.0);
    vec3 under = PAPER, letters = raw / max(cov, 0.05);
    for (int i = 0; i < NSEGS; i++) {
        int n = W(SEGS + i), o = W(SEGS_OLD + i), kn = n & 0xf, ko = o & 0xf;
        if (kn == 0 && (ko == 0 || u >= 1.0)) continue;
        vec2 to = vec2(float((n >> 14) & 0x3ff), float((n >> 4) & 0x3ff)), from = vec2(float((o >> 14) & 0x3ff), float((o >> 4) & 0x3ff));
        if (kn == 0) to = vec2(from.x + from.y * 0.5, 0.0);           // it closes
        if (ko == 0) from = vec2(to.x + to.y * 0.5, 0.0);             // it opens
        vec2 at = mix(from, to, u);
        int kind = kn == 0 ? ko : kn;
        float x = ORG.x + at.x * CELL.x, w = at.y * CELL.x, k = kn == 0 ? 1.0 - u : ko == 0 ? u : 1.0;
        if (p.x < x - 14.0 || p.x > x + w + 14.0) continue;
        if (kind == 7) {
            // A little to the left: at the very end the round corner of the window would cut it.
            vec2 mid = vec2(floor(x + w * 0.5 - CELL.x * 0.6) + 0.5, (top + 1.0 + bot + under_) * 0.5);
            if (abs(p.x - mid.x) < CELL.x * 1.5) { cov = 0.0; under = mix(under, powerMark(under, p - mid, (bot + under_ - top - 1.0) * 0.5, float(W(228) & 0xff) / 255.0), k); }
            continue;
        }
        vec4 e = vec4(x + 1.0, top + 1.0, x + w - 1.0, bot + under_);
        float sd = sdRound(p, e, kind == 1 ? 7.0 : 40.0);
        if (kind == 1) {        // a key cap: lit from above, a lip below
            under = shine(under, HAZE, aa(sd, 0.0) * mix(0.24, 0.13, clamp((p.y - top) / CELL.y, 0.0, 1.0)) * k);
            under = ink(under, vec3(0.03, 0.02, 0.05), aa(abs(sd), 0.7) * smoothstep(e.w - 5.0, e.w - 1.0, p.y) * 0.9 * k);
        } else {
            float along = (p.x - x) / (CELL.x * 14.0);
            vec3 c = mix(segColor(ko == 0 ? kind : ko, along), segColor(kind, along), u);
            if (kind <= 5 && cov > FAINT && inside(p, e)) letters = mix(c, vec3(1.0), 0.15);
            vec2 v = p - vec2(x + CELL.x * 1.5, floor(top + CELL.y * 0.5) + 0.5);
            bool mark = kind <= 5 && abs(v.x) < CELL.x * 0.5;
            if (mark) cov = 0.0;
            under = ink(under, c * 0.17, aa(sd, 0.0) * k);
            under = ink(under, c, aa(abs(sd + 0.5), 0.5) * 0.60 * k);
            if (mark) under = mix(under, markOf(under, c, v, kind), k);
        }
    }
    return mix(under, letters, cov * mix(0.6, 1.0, u));
}

// ---- a list: the sidebar and the overview -------------------------------------------------------------------
// The rows it has lit stand on a soft tile, which glides to the next ones: with a line round it for what is
// selected, without for what is only in front. text: where the list's cells are.
vec3 litRow(vec3 c, vec2 s, vec4 text, bool inPopup) {
    int n = W(23);
    float wide = float((W(17) >> 2) & 63) * CELL.x;
    if (((n & 1) != 0) != inPopup || (n & 0xfe0) == 0) return c;
    if (inPopup && text.z - text.x > wide + CELL.x * 3.0)           // between the list and what is beside it
        c = ink(c, field(s) * DIMMED, aa(abs(s.x - floor(text.x + wide + CELL.x * 1.5)), HAIR) * smoothstep(0.0, CELL.y, min(s.y - text.y, text.w - s.y)));
    float y = ORG.y + float(n >> 12) / 16.0 * CELL.y, h = float((n >> 5) & 127) / 16.0 * CELL.y;
    float sd = sdRound(s, vec4(text.x + 2.0, y + 1.0, text.x + wide - 2.0, y + h - 1.0), 7.0);
    bool strong = (n & 2) != 0;
    vec3 tile = ink(PAPER, C1, aa(sd, 0.0) * (strong ? 0.20 : 0.11));
    if (strong) tile = ink(tile, C1, aa(abs(sd + 0.75), 0.5) * 0.55);
    return sd > 1.0 ? c : min(c + (tile - PAPER) * (1.0 - letter(c)), vec3(1.0));
}

// ---- the popup: it lifts off what is under it ----------------------------------------------------------------
// box: its cells in pixels; open: or closing; lift: 0 to 1 on the one curve. The picture holds the popup's
// cells from its first frame on, and none of them any more when it closes.
// What is under it goes out of focus: 12 samples on a spiral, none of them from the popup nor out of the
// part of the pane that this pixel is in (its title, or its text).
vec3 soft(vec2 s, vec4 e, vec4 box, bool open, float lift) {
    vec4 lim = s.y < e.y + CELL.y ? vec4(e.xy, e.z, e.y + CELL.y) : e + vec4(CELL, -CELL);
    vec3 sum = vec3(0.0); float n = 0.0;
    for (int k = 0; k < 12; k++) {
        float a = float(k) * 2.39996, r = sqrt((float(k) + 0.5) / 12.0) * 5.0 * lift;
        vec2 q = clamp(s + r * vec2(cos(a), sin(a)), lim.xy + 0.5, lim.zw - 0.5);
        if (open && inside(q, box)) continue;
        sum += src(q); n += 1.0;
    }
    return n > 0.0 ? sum / n : PAPER;
}
// Where it is on its way, and how much it darkens what is under it, more in its shadow.
vec4 risen(vec4 box, float lift) {
    vec4 full = floor(box + vec4(CELL * 0.5, -CELL * 0.5) + 0.5);
    vec2 mid = (full.xy + full.zw) * 0.5, rise = vec2(0.0, floor((1.0 - lift) * CELL.y * 1.2 + 0.5));
    return vec4(mix(mid, full.xy, 0.86 + 0.14 * lift), mix(mid, full.zw, 0.86 + 0.14 * lift)) + rise.xyxy;
}
float shadow(vec2 p, vec4 e, float lift) { return (0.50 + 0.30 * exp(-max(sdRound(p - vec2(0.0, CELL.y * 0.6), e, CELL.x), 0.0) / (CELL.y * 0.9))) * lift; }
vec3 popup(vec3 col, vec2 p, vec4 box, bool open, float lift, int label, float note) {
    vec4 e = risen(box, lift);
    vec2 s = p - vec2(0.0, floor((1.0 - lift) * CELL.y * 1.2 + 0.5));               // whole pixels, so letters stay sharp
    float sd = sdRound(p, e, CELL.x * 0.8), d = abs(sd);
    col = mix(col, PAPER, shadow(p, e, lift));   // dimmed, and its shadow
    vec2 c = floor((s - box.xy) / CELL), n = floor((box.zw - box.xy) / CELL + 0.5);
    bool lab = open && c.y == 0.0 && c.x < n.x - 2.0 && ((c.x >= 2.0 && c.x < 2.0 + float(label)) || c.x >= n.x - 2.0 - note);
    if (lab) col = mix(PAPER, plain(title(s)), smoothstep(0.80, 1.0, lift));            // its title and note come last, when the line is there
    else if (sd < 0.0) col = mix(col, open && c.x >= 1.0 && c.y >= 1.0 && c.x < n.x - 1.0 && c.y < n.y - 1.0 ? litRow(selected(neonAt(s) ? neon(src(s), s, float(FOCUSED)) : src(s), s, float(FOCUSED)), s, textOf(box), true) : PAPER, open ? smoothstep(0.0, 0.6, lift) : lift * 0.8);
    else if (open && inside(p, box)) col = PAPER;                               // what it covers is not in the picture
    if (lab) d = max(d, smoothstep(0.80, 1.0, lift) * (c.x < 2.0 + float(label) ? min(s.x - box.x - 2.0 * CELL.x, box.x + (2.0 + float(label)) * CELL.x - s.x) : min(s.x - box.z + (2.0 + note) * CELL.x, box.z - 2.0 * CELL.x - s.x)));
    // The same line as round a pane in front, and a soft light outside that lifts it off the rest.
    vec3 pc = field(p);
    col = stroke(col, pc, aa(d, HAIR) * lift, (halo(d) * (sd < 0.0 ? 1.0 - smoothstep(0.0, CELL.x * 0.5, d) : 1.0) + fall(max(sd, 0.0), 20.0) * step(0.0, sd) * 0.10) * lift);
    // A zoomed pane that floats is mostly one with an agent at work: it shows it as every pane does.
    return open && (W(23) & 4) != 0 ? workLine(col, d, around(p, e), true, sd < 0.0 ? 1.0 - smoothstep(0.0, CELL.x * 0.5, d) : 1.0, lift, 0) : col;
}

// ---- the icons of the sidebar -----------------------------------------------------------------------------------
// In the second file, over what the first one drew: in that, which most of the window needs, only the code for them
// made every picture a fifth dearer. The characters under an icon are what everyone else sees, and give way to
// what is in the blank cell beside them. text: where the sidebar's cells are; w: the 12 bits of its row.
vec3 sideIcons(vec3 col, vec2 p, vec4 text, int row, int w) {
    int g = ((w & 4) != 0 ? 0 : 10) + ((w >> 4) & 15);
    TINT = w >> 8;
    float x = floor((p.x - text.x) / CELL.x), lit = float(w & 1), left = text.x + CELL.x;
    vec2 at = vec2(left + floor(CELL.x * 0.25), ORG.y + float(row) * CELL.y + floor(CELL.y * MARKY) - floor(capSize() * 0.5));
    if (x == 1.0 || x == 2.0) col = src(vec2(text.x + CELL.x * 0.6, p.y));
    HOT = WAITS && g >= 18;
    // After C-a: the letter that is in the cell, moved to the middle of the tile. Where that is was measured in Ghostty; a tall one is higher.
    if (g == 18 || g == 19) return tile(col, p, at, lit, letterAt(p - at - capSize() * 0.5, vec2(left + CELL.x * 0.5, ORG.y + (float(row) + (g == 18 ? 0.59 : 0.49)) * CELL.y)));
    return icon(col, p, at, g, lit);
}

// ---- the cursor -------------------------------------------------------------------------------------------------
// Ghostty says where the cursor is, where it was and when it moved; the daemon, by two bits, for how long
// there is something to draw, or the last frame of a program that prints would keep half a smear. All of it is
// light behind the letters: they stay as they are.
const float SMEAR = 0.25, FLARE = 0.45;       // seconds, as in src/fx.rs
float hash(float n) { n = fract(n * 0.1031); n *= n + 33.33; return fract(n * (n + n)); }
vec4 cursorBox(vec4 c) { return vec4(c.x, c.y - c.w, c.x + c.z, c.y); }
// Near the edge of all that a box (half its size: h) covers on its way from a to b, how far p is from it.
float sdSwept(vec2 p, vec2 a, vec2 b, vec2 h) {
    vec2 v = p - (a + b) * 0.5, D = (b - a) * 0.5, q = abs(v) - abs(D) - h, n = vec2(-D.y, D.x) / max(length(D), 0.01);
    return max(max(q.x, q.y), abs(dot(v, n)) - dot(h, abs(n)));
}
// Where the light comes from, and from when on: the cursor, or for a moment an icon that he has pressed, by a click
// or Enter, over whatever that opened. The same for every pixel, so that a second place for sparks costs nothing:
// a second piece of code for them made every picture dearer, also while there are none.
vec4 AT, WAS; float SINCE, ROUND, SEED, LEAN, FALLS;
void lightFrom(int press) {
    if (press == 0) {
        AT = cursorBox(iCurrentCursor); WAS = cursorBox(iPreviousCursor); SINCE = iTime - iTimeCursorChange;
        ROUND = 2.0; SEED = floor(iTimeCursorChange * 60.0); LEAN = 0.62; FALLS = 0.0;
        return;
    }
    // Its cell and its time are in the entries of the selection. Over the first row there is nothing, so from a tab they fall.
    int y = W(PICK) & 0xfff, kind = y > 0 && y < 96 ? (W(ICONROWS + y / 2) >> ((y & 1) * 12 + 1)) & 7 : 0;
    AT.xy = ORG + vec2(hi12(W(PICK)), float(y)) * CELL + vec2(kind == 1 ? floor(CELL.x * 0.25) : 1.0, floor(CELL.y * MARKY) - floor(capSize() * 0.5));
    AT.zw = AT.xy + capSize(); WAS = AT; SINCE = age(press >> 8) / 1000.0;
    ROUND = capSize() * 0.27; SEED = float((press >> 8) & 0xfff); LEAN = 0.50; FALLS = y == 0 ? 1.0 : 0.0;
    if (kind > 1) { AT.yw += vec2(3.0, -1.6) * capSize() / 23.0; ROUND *= 0.5; }                 // a folder is not as high
}
// Whether any of that can be here.
bool nearCursor(vec2 p) {
    vec2 v = abs(p - (AT.xy + AT.zw) * 0.5);
    return max(v.x, v.y) <= CELL.y * 3.0 || inside(p, vec4(min(AT.xy, WAS.xy) - 18.0, max(AT.zw, WAS.zw) + 18.0));
}
vec3 cursorLight(vec3 col, vec2 p, bool typed, bool moves) {
    vec4 e = AT, o = WAS;
    float t = SINCE, under = 1.0 - min(inkOf(col - PAPER) / 0.6, 1.0);                           // as much as there is no letter
    vec2 to = (e.xy + e.zw) * 0.5, from = (o.xy + o.zw) * 0.5, h = max((e.zw - e.xy) * 0.5, vec2(1.0));
    if (sdRound(p, e, ROUND) < 0.0 || t < 0.0) return col;                                       // the cursor itself is Ghostty's
    float far = length((to - from) / CELL);
    if (moves && t < SMEAR && far > 0.5 && o.z > 0.0) {
        // The cursor is there at once; what trails starts to catch up at once too, or it seems to hang.
        float left = 1.0 - t / SMEAR;
        vec2 tail = mix(to, from, left * left * left), lo = min(tail, to) - h - 16.0, hi = max(tail, to) + h + 16.0;
        if (inside(p, vec4(lo, hi))) {
            float d = sdSwept(p, tail, to, h - 1.0) - 1.0, along = clamp(dot(p - from, to - from) / max(dot(to - from, to - from), 1.0), 0.0, 1.0);
            float much = mix(0.35, 0.90, clamp((far - 1.0) / 4.0, 0.0, 1.0)) * mix(0.22, 1.0, along * along) * (1.0 - smoothstep(0.7, 1.0, t / SMEAR) * 0.6);
            vec3 c = mix(field(p), vec3(1.0), 0.30 * along);
            col = ink(col, c, aa(d, 0.0) * much * under);
            col = shine(col, c, exp(-max(d, 0.0) / 5.0) * (1.0 - aa(d, 0.0)) * 0.30 * GLOW * much * under);
        }
    }
    float u = t / FLARE;
    if (!typed || u >= 1.0) return col;
    vec2 v = p - to;
    if (max(abs(v.x), abs(v.y)) > CELL.y * 3.0) return col;
    float d = sdRound(p, e, ROUND), k = (1.0 - u) * (1.0 - u);
    vec3 c = field(to);
    col = shine(col, c, (exp(-max(d, 0.0) / (3.0 * REACH)) * 0.55 + exp(-d * d / (CELL.y * CELL.y * 0.55 * REACH)) * 0.34) * k * GLOW * under);
    for (int i = 0; i < 9; i++) {                      // nine sparks, thrown up and back, that fall and go out; or thrown down
        float n = float(i) + SEED * 9.0, a = 1.571 * (FALLS * 2.0 - 1.0) + (hash(n) - LEAN) * 2.2, fast = CELL.y * (1.6 + 2.6 * hash(n + 0.37));
        vec2 q = to + vec2(cos(a), sin(a) * (1.0 - 0.45 * FALLS)) * fast * u + vec2(0.0, CELL.y * (2.6 - 1.6 * FALLS) * u * u);
        float w = length(p - q);
        col = stroke(col, mix(cycle(DRIFT + hash(n + 0.71)), vec3(1.0), 0.45 * (1.0 - u)), aa(w, 2.3 * (1.0 - u * 0.6)) * (1.0 - u * u) * under, exp(-w / 4.0) * 0.6 * k * GLOW * under);
    }
    return col;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec4 rawA = texture(iChannel0, fragCoord / iResolution.xy);
    fragColor = rawA;
    if (W(0) != (0x504800 | VERSION)) return;

    // Numbers that are not all here yet, or do not fit this window (a font just changed), show the plain
    // picture: hiding a pane behind a wrong guess once painted a whole window black.
    vec2 p = fragCoord;
    int hdr = W(2), styles = W(15), counts = W(4);
    if (W(239) != (W(0) ^ hdr ^ W(3) ^ counts ^ styles ^ W(22))) return;
    CELL = vec2(float((hdr >> 16) & 0xff), float((hdr >> 8) & 0xff));
    GRID = vec2(hi12(W(3)), lo12(W(3)));
    vec2 win = vec2(hi12(W(22)), lo12(W(22)));
    int nPanes = (counts >> 16) & 0xff, nTabs = (counts >> 8) & 0xff, actI = counts & 0xff;
    vec2 spare = iResolution.xy - win * CELL;
    if (CELL.x < 4.0 || CELL.y < 4.0 || nPanes < 1 || nPanes > MAXPANES || nTabs < 1 || nTabs > 16) return;
    if (spare.x < -0.4 * iResolution.x || spare.y < -0.4 * iResolution.y || spare.x > 200.0 + CELL.x || spare.y > 200.0 + CELL.y) return;
    spare = max(spare, vec2(0.0));   // a window just made smaller still shows the old layout, cut off, until ph draws again

    MORE = (hdr & 128) != 0; LOGOS = (hdr & 64) != 0; STILL = (hdr & 1) != 0; FOCUSED = (hdr & 2) != 0;
    bool moving = (hdr & 8) != 0;
    NOW = float(W(1)); LAP = (styles & 0x400) != 0 ? NOW / 3.0 : NOW;
    DRIFT = float(W(18) >> 8) / 65535.0; LEVEL = mix(0.55, 1.0, float(W(18) & 0xff) / 255.0);
    PAD = (styles >> 4) & 0xf;
    ICONS = (styles & 512) != 0;
    int gl = styles & 0xf;
    GLOW = gl == 0 ? 0.0 : gl == 1 ? 0.5 : gl == 2 ? 1.0 : 1.8; REACH = gl == 1 ? 0.7 : gl == 3 ? 1.7 : 1.0;
    C1 = iPalette[BASE + 11]; C2 = iPalette[BASE + 12]; C3 = iPalette[BASE + 13];
    SPAN = TURN * CELL.x;
    HAZE = mix(vec3(0.8, 0.85, 1.0), C1, 0.45);
    WAITS = (hdr & 4) != 0;
    // Where cell 0,0 starts: the window's spare pixels, exact from the cursor when it is a full cell.
    ORG = vec2(floor(spare.x * 0.5), floor(min(spare.y * 0.5, CELL.x * 0.5)));
    if (abs(iCurrentCursor.z - CELL.x) < 1.5 && abs(iCurrentCursor.w - CELL.y) < 1.5) {
        vec2 c = vec2(iCurrentCursor.x, iCurrentCursor.y - iCurrentCursor.w);
        vec2 o = c - vec2(hi12(W(19)), lo12(W(19))) * CELL;           // the daemon says which cell it is in
        ORG = o.x >= -0.5 && o.y >= -0.5 && o.x <= spare.x + 0.5 && o.y <= spare.y + 0.5 ? o : c - floor((c - ORG) / CELL + 0.5) * CELL;
    }
    PAPER = iBackgroundColor;
    fewRows();

    vec3 col = rawA.rgb;
    SHELF = PAD > 0 ? floor(CELL.y * 0.12) : 0.0;
    float bodyTop = ORG.y + CELL.y + SHELF, foot = ORG.y + CELL.y * (GRID.y - 1.0);
    bool wide = p.x >= ORG.x && p.x < ORG.x + GRID.x * CELL.x, body = p.y >= bodyTop && p.y < foot && wide;
    NAME = vec4(0.0); NAMEAGE = 1e6;
    if (actI < nPanes && FOCUSED && lo12(W(14)) > hi12(W(14))) {
        float y = ORG.y + lo12(W(PANES + actI * 6)) * CELL.y;
        NAME = vec4(ORG.x + hi12(W(14)) * CELL.x, y, ORG.x + lo12(W(14)) * CELL.x, y + CELL.y);
        NAMEAGE = age(W(7) >> 8);
    }

    int popAt = W(POPUP), popBox = W(POPUP + 1), popSince = W(POPUP + 2);
    vec4 pop = rectOf(popAt, popBox);
    bool popOpen = (popSince & 128) != 0;
    float lift = pop.z < 3.0 || pop.w < 3.0 || pop.x + pop.z > GRID.x || pop.y < 1.0 || pop.y + pop.w > GRID.y - 1.0 ? 0.0 : ease(age(popSince >> 8), MOVE);
    if (lift > 0.0 && !popOpen) lift = 1.0 - lift;
    pop = px(pop);

#if PART == 2
    if (body && (W(23) & 8) != 0 && nearRow(p)) {
        vec4 at = lift > 0.0 ? pop : px(rectOf(W(PANES + min(actI, MAXPANES - 1) * 6), W(PANES + min(actI, MAXPANES - 1) * 6 + 1)));
        col = theirs(col, p, FOCUSED && inside(p, at) ? 1.0 : 0.0);
    }
    if (body && ICONS) {
        int wh = W(PANES + 1);
        float right = ORG.x + float(wh >> 14) * CELL.x;               // of the sidebar, the first box if there is one
        if (p.x < right && (wh & 3) == 2 && nPanes <= 11) {
            int row = int((p.y - ORG.y) / CELL.y), w = row >= 96 ? 0 : (W(ICONROWS + row / 2) >> ((row & 1) * 12)) & 0xfff;
            if (w != 0) {
                float a = moving ? age(W(PANES + 4) >> 8) : 1e6;      // it comes in from the left
                bool there = a >= MOVE || p.x < mix(px(rectOf(W(PANES + 2), W(PANES + 3))).z, right, ease(a, MOVE));
                if (lift > 0.0 && pop.x < right - 0.5) {              // what floats beside it leaves it clear
                    vec4 e = risen(pop, lift);
                    BLUR += 2.0 * lift; SHADE = 1.0 - shadow(p, e, lift); there = there && sdRound(p, e, CELL.x * 0.8) >= 5.0;
                }
                if (there) col = sideIcons(col, p, textOf(px(rectOf(W(PANES), wh))), row, w);
            }
        }
    } else if (!body) {
        if (wide && p.y < bodyTop) col = tabBar(col, p, nTabs);
        else if (wide && p.y >= foot && p.y < foot + CELL.y + 3.0) col = statusBar(col, p, foot);
    }
    int press = (W(PICK + 3) & 35) == 32 ? W(PICK + 3) : 0;
    if (((hdr & 48) != 0 || press != 0) && FOCUSED) {
        lightFrom(press);
        if (nearCursor(p)) col = cursorLight(col, p, (hdr & 16) != 0 || press != 0, (hdr & 32) != 0 && press == 0);
    }
#else
    // ---- what is the same for every pixel ------------------------------------------------------
    // The compiler does this once for a picture and not for each pixel, as long as no pixel decides whether it is done.
    int sw = W(17);
    float swA = age(sw >> 8), ra = age(W(7) >> 8), smear = 0.0, faded = 1.0;
    vec2 slid = vec2(0.0);
    if (swA < MOVE) {           // a tab switch: the new tab's panes glide in from its side
        float u = ease(swA, MOVE);
        slid.x = floor((1.0 - u) * 5.0 * CELL.x) * ((sw & 3) == 2 ? 1.0 : -1.0);
        faded = mix(0.15, 1.0, u);
    }
    // The sidebar, the first box if there is one, is of no tab and stays.
    bool side = (W(PANES + 1) & 3) == 2;
    float sideEnd = side ? ORG.x + float((W(PANES) >> 12) + ((W(PANES + 1) >> 14) & 0x3ff)) * CELL.x : -1e6;
    bool sideFree = side && pop.x >= sideEnd - 0.5;                   // what floats beside it leaves it clear: a zoomed pane does for hours
    // The ring round the pane in front: where it is on its way from the last one.
    bool ring = actI < nPanes && FOCUSED;
    vec4 ringTo = vec4(0.0), ringR = ringTo, ringL = ringTo;
    if (ring) {
        int o = PANES + actI * 6;
        float a = moving ? age(W(o + 4) >> 8) : 1e6;
        vec4 to = px(rectOf(W(o), W(o + 1)));
        if (a < MOVE) to = mix(px(rectOf(W(o + 2), W(o + 3))), to, ease(a, MOVE));
        vec4 r = to;
        if (ra < MOVE) {        // edges that lead get there fast, edges that trail catch up: that stretch is the smear
            vec4 from = px(rectOf(W(5), W(6)));
            float f = ease(ra, MOVE * 0.7), l = trail(ra, MOVE);
            r = mix(from, to, vec4(to.x < from.x ? f : l, to.y < from.y ? f : l, to.z > from.z ? f : l, to.w > from.w ? f : l));
            smear = 1.0 - l;
        }
        ringTo = to; ringR = r; ringL = lineOf(r);
    }
    // Text with no line, no neon and nothing else of ours near it is most of the screen, and it is done here: as it is,
    // or while a tab comes in or the ring flies with only what those do to it. Ghostty runs all of this for every pixel of
    // every picture, so what a move costs is what these pixels cost. Each box is a middle and a half size by now. The boxes
    // are read by numbers that the compiler knows: one that is computed takes the GPU several times as long.
    bool calm = !moving, bare = lift <= 0.0, plainText = false;
    vec2 v;
    float rim_ = PAD > 0 ? 2.0 : 1.0, litY = ORG.y + float(W(23) >> 12) / 16.0 * CELL.y, litH = float((W(23) >> 5) & 127) / 16.0 * CELL.y;
    vec2 litRow_ = side && (W(23) & 1) == 0 ? vec2(litY + litH * 0.5, litH * 0.5 + 2.0) : vec2(-1e5, 0.0);
    picks();
    vec2 pickRows = PICKS == 0 ? vec2(-1e5, 0.0) : ORG.y + vec2(RUN.y - 1.0, RUN.w + 2.0) * CELL.y;   // of ph's selection, with its light
#define BOX(i, more) { \
        int at = W(PANES + i * 6), wh = W(PANES + i * 6 + 1); \
        bool ok = calm && i < nPanes && (bare || (i == 0 && sideFree)) && !(((W(PANES + i * 6 + 4) >> 4) & 0xf) == 3 && age(W(PANES + i * 6 + 5) >> 8) < 700.0); \
        vec4 e = px(rectOf(at, wh)) + vec4(rim_, rim_, -rim_, -rim_) * CELL.xyxy; \
        if (i > 0 || !side) { e.xz += slid.x; e.x = max(e.x, sideEnd); } \
        vec2 mid = ok ? (e.xy + e.zw) * 0.5 : vec2(-1e6), h = ok ? (e.zw - e.xy) * 0.5 : vec2(0.0); \
        v = abs(p - mid); plainText = plainText || (v.x < h.x && v.y < h.y more); }
    BOX(0, && abs(p.y - litRow_.x) > litRow_.y)
    BOX(1, ) BOX(2, )
    if (nPanes > 3) { BOX(3, ) BOX(4, ) BOX(5, ) }
    if (!bare) {                // a popup that is there and still: its own text
        bool ok = calm && popOpen && lift >= 1.0 && ((W(23) & 1) == 0 || (W(23) & 0xfe0) == 0);
        vec2 h = ok ? (pop.zw - pop.xy) * 0.5 - CELL : vec2(0.0);
        v = abs(p - (pop.xy + pop.zw) * 0.5); plainText = plainText || (v.x < h.x && v.y < h.y);
    }
    if (body && plainText && (p.y < pickRows.x || p.y >= pickRows.y) && !neonAt(p)) {
        bool flies = ring && ra < MOVE && bare;
        if (swA >= MOVE && !flies) return;
        vec2 q = p.x < sideEnd ? p : p - slid;
        if (!flies || abs(sdRound(q, ringL, CELL.x * 0.8)) >= 60.0) {
            if (swA < MOVE && p.x >= sideEnd) col = mix(PAPER, src(q), faded);
            if (smear > 0.0 && inside(q, ringL)) col = shine(col, cycle(DRIFT + (q.x + q.y) / 2600.0), smear * 0.10);
            fragColor = vec4(col, rawA.a);
            return;
        }
    }
    // ---- which pane is here, and which pixel of it ---------------------------------------------
    if (body) {
        vec2 slide = p.x < sideEnd ? vec2(0.0) : slid;
        float fade = p.x < sideEnd ? 1.0 : faded;
        if (p.x < sideEnd && sideFree) lift = 0.0;
        vec2 q = p - slide;
        ivec2 qc = ivec2(floor((q - ORG) / CELL));
        int hit = -1;
        bool ghost = false, known = false, text = false;         // text: here is what a program wrote, and no line's light falls on it
        vec4 now = vec4(0.0), fin = vec4(0.0);
        for (int i = 0; i < MAXPANES; i++) {
            if (i >= nPanes) break;
            int o = PANES + i * 6, at = W(o);
            if (i == 0 && side && slide.x != 0.0) { known = true; continue; }
            if (!moving && (qc.x < (at >> 12) || qc.y < (at & 0xfff))) continue;   // most panes stop here
            int wh = W(o + 1);
            ivec4 b = ivec4(at >> 12, at & 0xfff, (wh >> 14) & 0x3ff, (wh >> 4) & 0x3ff);
            if (float(b.x + b.z) > GRID.x + 0.5 || float(b.y + b.w) > GRID.y + 0.5) return;   // not a pane of this window
            if (!moving && (qc.x >= b.x + b.z || qc.y >= b.y + b.w)) continue;
            vec4 n = px(vec4(b)), r = n;
            known = known || inside(q, n);
            float a = moving ? age(W(o + 4) >> 8) : 1e6;
            if (a < MOVE) r = floor(mix(px(rectOf(W(o + 2), W(o + 3))), n, ease(a, MOVE)) + 0.5);
            if (inside(q, r)) { hit = i; now = r; fin = n; ghost = (wh & 1) != 0; break; }
        }
        if (hit < 0) {
            // Uncovered for a moment while panes move. A place that no pane will have is one we were not told of.
            if (known) col = PAPER;
        } else {
            int o = PANES + hit * 6, sb = W(o + 4), sv = W(o + 5), st = (sb >> 4) & 0xf;
            vec2 s = q - now.xy + fin.xy;                             // same pixel of the settled pane
            text = !ghost && inside(s, textOf(fin));
            float turn = ease(ra, MOVE), front = !FOCUSED ? 0.0 : hit == actI ? turn : swA >= MOVE && fin == px(rectOf(W(5), W(6))) ? 1.0 - turn : 0.0;   // the pane that was in front lets go as the next one lights up
            float low = dropOf(now);
            if (s.y < fin.y + CELL.y + low) s.y -= low;               // the title comes down with its line
            bool shown = inside(s, fin) && !ghost;
            float label = float(sv & 0xff), note = noteCells(hit, sb);
            vec2 at = (s - fin.xy) / CELL, c = floor(at), n = floor((fin.zw - fin.xy) / CELL + 0.5);
            bool top = c.y < 0.5, rim = top || c.y > n.y - 1.5 || c.x < 0.5 || c.x > n.x - 1.5;
            bool lab = top && c.x < n.x - 2.0 && ((c.x >= 2.0 && c.x < 2.0 + label) || at.x >= n.x - 2.0 - note);
            if (!shown || (rim && !lab)) col = PAPER;                 // the cell-drawn line gives way to ours
            else if (lab && lift <= 0.0) col = plain(title(s));
            else {
                col = lift > 0.0 ? soft(s, fin, pop, popOpen, lift) : src(s);
                if (text && (W(o + 1) & 4) != 0 && neonAt(s)) col = neon(col, s, lift > 0.0 ? 0.0 : front);
                if (text && lift <= 0.0) col = selected(col, s, front);
                if (text && hit == 0 && side) col = litRow(col, s, textOf(fin), false);
            }
            if (shown && lab && st >= 1 && st <= 5 && label > 16.0) {
                float sa = age(sv >> 8);
                if (sa < MOVE && c.x >= 2.0 && c.x < 18.0) col = mix(mix(behind(col), vec3(1.0), letter(col)), col, ease(sa, MOVE));   // a new state flares up
                float word = st == 4 ? 15.0 : st == 5 ? 16.0 : 18.0;  // face, mark and word, in the state's own hues
                bool logo = LOGOS && (c.x == 9.0 || c.x == 10.0);
                if (logo) col = PAPER + logoOf(col - PAPER, (at.x - 9.0) * 0.5, st);
                else if (isNews(st) && c.x >= 3.0 && c.x < word) col = mix(behind(col), stateHue(st, at.x / 14.0), letter(col));
            }
            col = mix(PAPER, col, fade);
        }

        // ---- lines -----------------------------------------------------------------------------
        // Well inside a pane that stands still only its own light can reach, and deeper than 60
        // pixels none does. Most of the screen stops here, whatever the number of panes.
        vec2 into = hit >= 0 ? min(q - now.xy, now.zw - q) : vec2(0.0);
        float deep = min(into.x, into.y), free;
        int o_ = PANES + max(hit, 0) * 6;
        bool ripple = ((W(o_ + 4) >> 4) & 0xf) == 3 && age(W(o_ + 5) >> 8) < 700.0;      // the one light that crosses text
        if (hit >= 0 && deep <= 60.0 + CELL.y && (moving || !text || ripple)) {          // light stays in its own pane
            int o = PANES + hit * 6, g = W(o + 4), sv = W(o + 5);
            float a = moving ? age(g >> 8) : 1e6;
            vec4 r = px(rectOf(W(o), W(o + 1)));
            if (a < MOVE) r = mix(px(rectOf(W(o + 2), W(o + 3))), r, ease(a, MOVE));
            vec4 L = lineOf(r);
            float d = edge(q, r, L, gapOf(r, sv), noteOf(r, noteCells(hit, g)), free), sd = sdRound(q, L, CELL.x * 0.8);
            if (ghost) {                                              // a closing pane: its light goes out
                float u = 1.0 - ease(a, MOVE);
                col = shine(col, mix(vec3(0.5, 0.5, 0.62), cycle(DRIFT), 0.5), u * u * ((sd < 0.0 ? 0.10 : 0.0) + exp(-d / 6.0) * 0.6));
            } else if (d <= 60.0) {
                bool act = hit == actI && FOCUSED;
                int st = (g >> 4) & 0xf, was = W(o + 3) & 0xf;
                float sa = age(sv >> 8), u = ease(sa, MOVE), per = around(q, L);
                if (!act && !isNews(st)) col = ink(col, field(q) * DIMMED, aa(d, HAIR) * free * fade);   // the quiet line
                if (u < 1.0 && was != st) col = stateLine(col, was, 1e6, 1.0 - u, d, sd, per, free, act, hit);
                col = stateLine(col, st, sa, 1.0, d, sd, per, free, act, hit);
            }
        }

        // ---- the ring round the pane in front, flying from the last one ---------------------------
        if (ring && (moving || ra < MOVE || (hit == actI && deep < 60.0 + CELL.y && !text))) {
            int o = PANES + actI * 6;
            vec4 to = ringTo, L = ringL;
            if (abs(sdRound(q, L, CELL.x * 0.8)) < 60.0) {       // further off none of it can be seen
                float d = edge(q, ringR, L, gapOf(to, W(o + 5)), noteOf(to, noteCells(actI, W(o + 4))), free);
                // while it flies over other panes, their titles stay clear too
                if (hit >= 0 && hit != actI && q.y < now.y + dropOf(now) + CELL.y) { vec2 g = gapOf(now, W(PANES + hit * 6 + 5)); free *= 1.0 - smoothstep(0.0, CELL.x * 0.8, min(q.x - g.x, g.y - q.x)); }
                vec3 rc = field(q);
                col = stroke(col, rc, aa(d, HAIR) * free, halo(d) * free * LEVEL);
                if (((W(o + 4) >> 4) & 0xf) == 2) col = workLine(col, d, around(q, L), true, free, 1.0, actI);
            }
            if (smear > 0.0 && inside(q, L)) col = shine(col, cycle(DRIFT + (q.x + q.y) / 2600.0), smear * 0.10);   // the travelling pane of light
        }
        if (lift > 0.0) {
            NAME = vec4(0.0);
            if (popOpen && FOCUSED) { NAME = vec4(ORG.x + hi12(W(14)) * CELL.x, pop.y, ORG.x + lo12(W(14)) * CELL.x, pop.y + CELL.y); NAMEAGE = 1e6; }
            col = popup(col, p, pop, popOpen, lift, popSince & 127, float(popBox & 0xf) * 2.0);
        }
    }
#endif
    fragColor = vec4(col, rawA.a);
}
