// ---- the ground ---------------------------------------------------------------------------------------------------
// TRIAL: light behind the panes that says what the agents do. It knows nothing of a picture: it is added to what is
// there, whatever that is, and gives way to letters. One idea is one function. It is asked once for the window, where it
// rises from the foot as agents work, once more for a pane that has news, in the colour of that, and once hanging from
// the tab of a pane that is not on screen.
//
// q: where, in rows, from the left of the box and up from its foot. size: the box, in rows. tall: how high it stands, 0 to 1.
// n: agents at work. kind: 0 work, else the state. t: seconds. Gives how much light, and where in the turn its colour is.
float hump(float x, float t, float k) { return 0.55 * sin(x / 8.3 - t * 0.42 + k * 2.1) + 0.27 * sin(x / 3.7 + t * 0.27 + k * 1.3) + 0.45 * sin(x / 19.0 + t * 0.16 + k * 0.8); }

vec2 gSwell(vec2 q, vec2 size, float tall, float n, int kind, float t) {      // three slow surfaces, one behind the other
    float a = 0.0, high = size.y * tall, big = min(high * 0.30, 0.6 + 0.9 * min(n, 3.0) / 3.0);
    for (int i = 0; i < 3; i++) {
        float k = float(i), y = high * (1.0 - 0.27 * k) + big * hump(q.x, t, k), s = big * (hump(q.x + 0.1, t, k) - hump(q.x, t, k)) / 0.1, d = (y - q.y) / sqrt(1.0 + s * s);
        a += (d > 0.0 ? exp(-d / (1.0 + 0.45 * high)) * 0.46 : 0.0) * smoothstep(0.0, 0.10, d) + exp(-abs(d) / 0.30) * 0.14 + aa(abs(d) * CELL.y, 0.6) * (0.22 - 0.05 * k);
    }
    return vec2(a, q.x / 46.0 + q.y / 30.0);
}
vec2 gAurora(vec2 q, vec2 size, float tall, float n, int kind, float t) {     // two curtains that stand on the foot, with fine rays
    float a = 0.0;
    for (int i = 0; i < 2; i++) {
        float k = float(i), x = q.x + 1.6 * sin(q.y / 5.0 + t * 0.25 + k * 2.0), top = size.y * tall * (0.45 + 0.95 * noise(x / 5.5 - t * (0.13 - 0.22 * k) + k * 31.0)) + 0.3;
        float ray = 0.55 + 0.45 * noise(x * 1.25 + t * (0.55 - 1.0 * k) + k * 17.0), u = q.y / top;
        a += exp(-u * u * 1.6) * ray * (0.72 - 0.22 * k);
    }
    return vec2(a, q.x / 52.0 + q.y / 24.0);
}
// The strings of flow=waves, let down into the window: they run along the foot and climb to where that piece is. One more
// of them is lit for each agent at work.
float climb(float x, vec2 size, float tall, float k, float t, float n) {
    float u = clamp(x / size.x, 0.0, 1.0), far = u * u * (1.6 - 0.6 * u);
    return size.y * (0.03 + tall * mix(0.10, 0.97, far)) - k * (0.35 + 1.0 * far * tall) + (0.30 + (0.5 + 0.4 * min(n, 3.0)) * tall * (1.0 - far * far * 0.7)) * 1.5 * hump(x, t, k * 0.35);
}
vec2 gStrings(vec2 q, vec2 size, float tall, float n, int kind, float t) {
    float a = 0.0;
    for (int i = 0; i < 5; i++) {
        float k = float(i), on = kind > 0 ? 0.9 - 0.15 * k : i == 0 ? 0.70 + 0.65 * min(n, 1.0) - 0.35 * clamp((n - 1.0) * 0.5, 0.0, 1.0) : clamp(n - k, 0.0, 1.0) * (1.0 - 0.08 * k) + 0.10;     // one alone is the brighter for it
        float y = climb(q.x, size, tall, k, t, n), s = (climb(q.x + 0.1, size, tall, k, t, n) - y) / 0.1, d = abs(q.y - y) / sqrt(1.0 + s * s) * CELL.y;
        a += on * (aa(d, 0.8) * 0.42 + exp(-d / 8.0) * 0.22 + exp(-d / 50.0) * 0.26);
    }
    return vec2(a, q.x / 40.0 + q.y / 40.0);
}
vec2 gTide(vec2 q, vec2 size, float tall, float n, int kind, float t) {       // light that climbs the sides of a pane from its foot
    q = clamp(q, vec2(0.0), size); float side = min(q.x, size.x - q.x), level = size.y * tall, d = min(side, q.y);
    float up = level < 0.05 ? 0.0 : 1.0 - smoothstep(level * 0.55, level + 0.2, q.y + 0.35 * sin(t * 0.9 + q.x));
    float near = exp(-side / 0.55) * 0.75 + exp(-side / 2.2) * 0.45, foot = (exp(-q.y / 0.55) * 0.75 + exp(-q.y / 2.2) * 0.45) * min(0.25 + tall * 2.0, 1.0);
    float crest = exp(-pow((q.y - level) / 0.5, 2.0)) * exp(-side / 0.8) * 0.35 * min(tall * 4.0, 1.0);
    return vec2(max(near * up, foot) + crest, q.x / 60.0 + q.y / 30.0);
}
float land(vec2 q, vec2 size, int kind, float t) {
    float w = 0.9 * sin(q.x / 6.1 + t * 0.10) + 0.7 * sin(q.y / 3.7 - q.x / 11.0 + t * 0.13) + 0.5 * sin(q.x / 3.3 + q.y / 5.1 - t * 0.09);
    if (kind == 0) return w * 0.75 + q.y / 2.4 - t * 0.22;
    return -sdRound(q, vec4(0.0, 0.0, size), 3.0) / 1.25 + w * 0.16 - t * 0.30;           // news: rings that go inwards
}
vec2 gContours(vec2 q, vec2 size, float tall, float n, int kind, float t) {   // the lines of a map whose land moves
    float f = land(q, size, kind, t), e = 0.05; vec2 g = vec2(land(q + vec2(e, 0.0), size, kind, t) - f, land(q + vec2(0.0, e), size, kind, t) - f) / e;
    float d = abs(fract(f) - 0.5) / max(length(g), 0.12) * CELL.y, u = q.y / (size.y * tall + 0.4), in_ = min(min(q.x, size.x - q.x), min(q.y, size.y - q.y)) / (0.5 + 9.0 * tall);
    float a = (aa(d, 0.7) * 0.85 + exp(-d / 5.0) * 0.32) * (kind == 0 ? exp(-u * u * 1.4) : exp(-in_ * in_ * 1.3));
    return vec2(a, q.x / 50.0 + q.y / 26.0);
}
vec2 gDots(vec2 p, vec2 q, vec2 size, float tall, float n, int kind, float t) {   // points on the corners of the cells, where no letter is
    vec2 g = (p - ORG) / CELL, c = floor(g * vec2(0.5, 1.0) + 0.5) * vec2(2.0, 1.0), v = (g - c) * CELL, m = q - v * vec2(1.0, -1.0) / CELL.y;
    float u = m.y / (size.y * tall + 0.4), wave = 0.5 + 0.5 * sin(m.y * 0.62 - t * 1.25 + 1.7 * sin(m.x / 7.0 + t * 0.22) + 0.8 * sin(m.x / 3.1 - t * 0.17)), a;
    if (kind == 0) a = exp(-u * u * 1.2) * (0.22 + 0.78 * wave * wave);
    else {                                                                        // news: from the middle of the pane, inwards while it waits
        vec2 o = m - size * 0.5; float l = length(o * vec2(1.0, 1.25)), far = l / (length(size) * 0.5);
        wave = 0.5 + 0.5 * sin(l * 0.75 + t * 1.4); a = exp(-u * u * 0.9) * (0.40 + 0.60 * wave * wave);
    }
    float l = length(v);
    return vec2(a * (aa(l, 0.7 + 1.1 * a) * 1.7 + exp(-l / 4.0) * 0.30), m.x / 50.0 + m.y / 26.0);
}
// So that every idea has the same contrast over a picture, by check.py tone.
const float GAIN[7] = float[7](0.0, 0.80, 0.85, 0.80, 1.9, 0.85, 1.10);
vec2 idea(int which, vec2 p, vec2 q, vec2 size, float tall, float n, int kind, float t) {
    vec2 l = which == 1 ? gSwell(q, size, tall, n, kind, t) : which == 2 ? gAurora(q, size, tall, n, kind, t) : which == 3 ? gStrings(q, size, tall, n, kind, t)
        : which == 4 ? gTide(q, size, tall, n, kind, t) : which == 5 ? gContours(q, size, tall, n, kind, t) : gDots(p, q, size, tall, n, kind, t);
    // One wide soft light under all of them. The eye reads a state from it at once, and it has no edge, so it adds no contrast.
    float u = q.y / (size.y * tall * 0.9 + 1.0);
    l.x = l.x * GAIN[which] + exp(-u * u) * (kind > 0 ? 0.50 : which == 3 || which > 4 ? 0.20 * min(n, 1.0) : 0.0);
    return l;
}
// How high the light of a state stands, and how strong it is, `a` ms after it came. Waiting comes up and holds. Done goes
// up once, drains and leaves a trace until he has been there. Failed is there at once and sinks to a third.
vec2 stand(int st, float a) {
    if (st == 3) return vec2(0.60 * ease(a, 900.0), 1.0) * vec2(1.0, 0.75 + 0.25 * breathe(a));
    if (st == 4) { float d = smoothstep(450.0, 1600.0, a); return vec2(mix(0.95 * ease(a, 550.0), 0.10, d), mix(0.85, 0.60, d)); }
    float d = smoothstep(350.0, 1000.0, a); return vec2(mix(0.95 * ease(a, 200.0), 0.26, d), mix(1.05, 0.95, d));
}
// How much letter is round here, asked at two points of 15 cells and drawn as one soft shape.
float lettersAt(vec2 s, vec4 text) {        // text: where the pane's letters are. Outside it the cells draw a line, which ours replaces.
    vec2 g = (s - ORG) / CELL, c0 = floor(g); float sum = 0.0;
    for (int y = -1; y <= 1; y++) for (int x = -2; x <= 2; x++) {
        vec2 c = c0 + vec2(x, y), d = max(1.0 - abs(g - c - 0.5) / vec2(2.5, 1.5), 0.0); d = d * d * (3.0 - 2.0 * d);
        vec2 o = ORG + c * CELL; if (!inside(o + 1.0, text)) continue;
        sum += d.x * d.y * max(letter(src(o + CELL * vec2(0.36, 0.56))), letter(src(o + CELL * vec2(0.62, 0.44))));
    }
    return smoothstep(0.0, 1.1, sum);
}
// p: the pixel; q: the same in a pane that slides; s: in the pane where it will stand, for its letters; e: the pane.
vec3 ground(vec3 col, vec2 p, vec2 q, vec2 s, vec4 e, int i, bool act, vec4 win, int nTabs) {
    int w7 = W(7), which = (w7 >> 4) & 0xf, says; if (which == 0) return col;
    if (which == 7) { which = 3; says = 4; } else says = which;       // rise: strings for the work, a tide in the pane that has news
    float much = (w7 & 0xf) == 0 ? 0.60 : (w7 & 0xf) == 1 ? 1.0 : 1.2, t = float(W(21)) / 250.0;
    int o = PANES + i * 6, st = (W(o + 4) >> 4) & 0xf, was = W(o + 3) & 0xf;
    float sa = age(W(o + 5) >> 8), in_ = smoothstep(0.0, 1200.0, sa), n = float((W(231) >> 14) & 0x3ff) / 64.0;
    vec3 add = vec3(0.0); float news = isNews(st) ? smoothstep(0.0, 350.0, sa) : isNews(was) && was != st ? 1.0 - in_ : 0.0;
    // Work: from the foot of the window, higher with every agent. The tide is the pane's own.
    vec4 b = which == 4 ? lineOf(e) : win; vec2 at = which == 4 ? q : p;
    float here = st == 2 ? in_ : was == 2 ? 1.0 - in_ : 0.0, tall = which == 4 ? here * (0.62 + 0.13 * sin(t * 0.55 + float(i) * 1.9)) : which == 3 ? 0.05 + 0.97 * (1.0 - exp(-0.95 * n)) : 0.05 + 0.80 * (1.0 - exp(-0.50 * n));
    vec2 l = idea(which, p, vec2(at.x - b.x, b.w - at.y) / CELL.y, (b.zw - b.xy) / CELL.y, tall, which == 4 ? here : n, 0, t);
    add += mix(cycle(DRIFT + l.y), vec3(1.0), 0.08) * l.x * mix(0.80, 1.0, min(which == 4 ? here : n, 1.0)) * (1.0 - news) * mix(0.75, 1.0, LEVEL);
    if (news > 0.0) {
        int k = isNews(st) ? st : was; vec2 h = isNews(st) ? stand(st, sa) : stand(was, 1e6) * vec2(1.0 - in_, 1.0);
        b = lineOf(e); l = idea(says, p, vec2(q.x - b.x, b.w - q.y) / CELL.y, (b.zw - b.xy) / CELL.y, h.x, 1.0, k, t * (k == 3 ? 0.7 : 0.5));
        add += stateHue(k, l.y) * l.x * h.y * news * 1.15 * (act ? 0.75 : 1.0) * exp(-max(sdRound(q, b, CELL.x * 0.8), 0.0) / 2.0);     // it stays in its pane
    }
    // News in another tab hangs down from that tab.
    float down = (p.y - win.y) / CELL.y; int front = W(10) & 0xff;
    if (down < 11.0) for (int j = 0; j < 16; j++) {
        if (j >= nTabs) break;
        int f = W(TABS + j * 4), v = W(TABS + j * 4 + 2), ts = (v >> 4) & 0xf; if (j == front || !isNews(ts)) continue;
        float ta = age(v >> 8), wide = max(lo12(f) * CELL.x / CELL.y * 0.75, 4.0), x = (p.x - ORG.x - (hi12(f) + lo12(f) * 0.5) * CELL.x) / CELL.y, side = exp(-x * x / (wide * wide)); if (side < 0.01) continue;
        vec2 h = stand(ts, ta); h.x = max(h.x, 0.5); vec2 size = vec2(wide * 4.0, 7.0); l = idea(says, p, vec2(says == 4 ? size.x * 0.5 : x + size.x * 0.5, down), size, h.x, 1.0, ts, t * 0.6);
        add = add * (1.0 - side * 0.8) + stateHue(ts, l.y) * l.x * h.y * side * 1.4 * smoothstep(0.0, 350.0, ta) * (1.0 - smoothstep(8.0, 11.0, down));
    }
    add *= much * 0.085;
    if (inkOf(add) < 0.002) return col;
    add *= (1.0 - 0.75 * lettersAt(s, textOf(e + (s - q).xyxy))) * (1.0 - letter(col));
    return col + add * (1.0 - col * 0.7) + grain(p) * 2.0 * min(inkOf(add) * 60.0, 1.0);
}
