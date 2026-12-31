from mk import *
S='.github/adrs/001-agentic-multiplexer/research/spikes/perf-100x-a/'
T=open('shader/phactory.glsl').read()
def rep(a,b,n=1):
    global T
    assert T.count(a)>=1,a; T=T.replace(a,b,n)
i=T.index('        // Text with no line, no neon and nothing else of ours near it'); j=T.index('        int hit = -1;\n'); T=T[:i]+T[j:]
# what holds for the whole picture is worked out before any pixel's own question
i=T.index('        int sw = W(17);\n'); j=T.index('        int hit = -1;\n'); old=T[i:j]
new='''        vec2 slide = p.x < sideEnd ? vec2(0.0) : slideAll;           // the sidebar, the first box if there is one, is of no tab and stays
        float fade = p.x < sideEnd ? 1.0 : fadeAll;
        if (p.x < sideEnd && sideFree) lift = 0.0;                    // what floats beside it leaves it clear: a zoomed pane does for hours
        vec2 q = p - slide;
        ivec2 qc = ivec2(floor((q - ORG) / CELL));
'''
T=T[:i]+new+T[j:]
uni='''#if PART == 1
    // ---- what is the same for every pixel ------------------------------------------------------
    // The compiler does this once for a picture and not for each pixel, as long as it needs no pixel to say it.
    int sw = W(17);
    float swA = age(sw >> 8), ra = age(W(7) >> 8), smear = 0.0, fadeAll = 1.0;
    vec2 slideAll = vec2(0.0);
    if (swA < MOVE) {           // a tab switch: the new tab's panes glide in from its side
        float u = ease(swA, MOVE);
        slideAll.x = floor((1.0 - u) * 5.0 * CELL.x) * ((sw & 3) == 2 ? 1.0 : -1.0);
        fadeAll = mix(0.15, 1.0, u);
    }
    bool side = (W(PANES + 1) & 3) == 2;
    float sideEnd = side ? ORG.x + float((W(PANES) >> 12) + ((W(PANES + 1) >> 14) & 0x3ff)) * CELL.x : -1e6;
    bool sideFree = side && pop.x >= sideEnd - 0.5;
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
    // Text with no line, no neon and nothing else of ours near it is most of the screen, and it is done here: as it
    // is, or while a tab comes in or the ring flies with only what those do to it. Each box is two vectors by now.
    bool calm = !moving && (W(PICK + 3) & 3) == 0, flat_ = lift <= 0.0, in_ = false;
    vec2 v;
    float rim = PAD > 0 ? 2.0 : 1.0, litY = ORG.y + float(W(23) >> 12) / 16.0 * CELL.y, litH = float((W(23) >> 5) & 127) / 16.0 * CELL.y;
    vec2 row = side && (W(23) & 1) == 0 ? vec2(litY + litH * 0.5, litH * 0.5 + 2.0) : vec2(-1e5, 0.0);
#define BOX(i, more) { \\
        int at = W(PANES + i * 6), wh = W(PANES + i * 6 + 1); \\
        bool ok = calm && i < nPanes && (flat_ || (i == 0 && sideFree)) && !(((W(PANES + i * 6 + 4) >> 4) & 0xf) == 3 && age(W(PANES + i * 6 + 5) >> 8) < 700.0); \\
        vec4 e = px(vec4(at >> 12, at & 0xfff, (wh >> 14) & 0x3ff, (wh >> 4) & 0x3ff)) + vec4(rim, rim, -rim, -rim) * CELL.xyxy; \\
        if (i > 0 || !side) { e.xz += slideAll.x; e.x = max(e.x, sideEnd); } \\
        vec2 mid = ok ? (e.xy + e.zw) * 0.5 : vec2(-1e6), h = ok ? (e.zw - e.xy) * 0.5 : vec2(0.0); \\
        v = abs(p - mid); in_ = in_ || (v.x < h.x && v.y < h.y more); }
    BOX(0, && abs(p.y - row.x) > row.y)
    BOX(1, ) BOX(2, )
    if (nPanes > 3) { BOX(3, ) BOX(4, ) BOX(5, ) }
    if (!flat_) {               // a popup that is there and still: its own text
        bool ok = calm && popOpen && lift >= 1.0 && ((W(23) & 1) == 0 || (W(23) & 0xfe0) == 0);
        vec2 h = ok ? (pop.zw - pop.xy) * 0.5 - CELL : vec2(0.0);
        v = abs(p - (pop.xy + pop.zw) * 0.5); in_ = in_ || (v.x < h.x && v.y < h.y);
    }
    if (in_ && !((W(NEONROWS) | W(NEONROWS + 1) | W(NEONROWS + 2) | W(NEONROWS + 3) | W(NEONROWS + 4) | W(NEONROWS + 5) | int(nPanes == MAXPANES)) != 0 && neonAt(p))) {
        bool flies = ring && ra < MOVE && flat_;
        if (swA >= MOVE && !flies) return;
        vec2 q = p.x < sideEnd ? p : p - slideAll;
        float sd = flies ? sdRound(q, ringL, CELL.x * 0.8) : 1e3;
        if (abs(sd) >= 60.0) {
            if (swA < MOVE && p.x >= sideEnd) col = mix(PAPER, src(q), fadeAll);
            if (smear > 0.0 && inside(q, ringL)) col = shine(col, cycle(DRIFT + (q.x + q.y) / 2600.0), smear * 0.10);
            fragColor = vec4(col, rawA.a);
            return;
        }
    }
#endif

#if PART == 2
    // The middle of the window is none of this file's.
    if (body && ((hdr & 48) == 0 || !FOCUSED || !nearCursor(p))) return;
'''
rep('#if PART == 2\n',uni)
pathlib.Path(S+'lean.glsl').write_text(T); w('L1',T); w('L2',T.replace('#define PART 1','#define PART 2',1))
