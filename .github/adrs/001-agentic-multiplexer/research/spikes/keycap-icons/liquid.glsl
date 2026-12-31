// Liquid glass and its glyphs, drawn by the shader: what would go into shader/phactory.glsl. A trial, run by
// proof.py on the real shader, with no picture sent to the terminal at all.
float sdGlyph(int g, vec2 v) {                  // in units of half its height
    #define L(a, b, c, d) sdSeg(v, vec2(a, b), vec2(c, d))
    #define O(x, y, r) abs(length(v - vec2(x, y)) - r)
    #define A(x, y, r, m, h) sdArc(v - vec2(x, y), r, vec2(cos(radians(m)), sin(radians(m))), radians(h))
    if (g > 0 && g < 10) v.x /= 0.86;
    if (g == 9) { v = -v; g = 6; }
    if (g == 1) return min(L(-.42, -.58, .08, -1.), L(.08, -1., .08, 1.));
    if (g == 2) return min(A(0., -.46, .54, 290., 100.), min(L(.468, -.19, -.56, 1.), L(-.56, 1., .60, 1.)));
    if (g == 3) return min(A(-.02, -.50, .50, 327.5, 122.5), A(-.02, .46, .54, 32.5, 122.5));
    if (g == 4) return min(L(.30, 1., .30, -1.), min(L(.30, -1., -.62, .42), L(-.62, .42, .66, .42)));
    if (g == 5) return min(min(L(.52, -1., -.42, -1.), L(-.42, -1., -.50, -.10)), min(L(-.50, -.10, -.408, -.031), A(-.02, .40, .58, 4., 136.)));
    if (g == 6) return min(O(0., .43, .56), min(L(.34, -1., -.10, -.62), min(L(-.10, -.62, -.44, -.10), L(-.44, -.10, -.55, .40))));
    if (g == 7) return min(L(-.58, -1., .58, -1.), L(.58, -1., -.18, 1.));
    if (g == 8) return min(O(0., -.52, .46), O(0., .45, .55));
    if (g == 10) return min(L(-1., 0., 1., 0.), L(0., -1., 0., 1.));                                                      // new
    if (g == 11) return min(O(0., 0., 1.), min(L(0., -.55, 0., .04), L(0., .04, .42, .30)));                              // automations
    if (g == 12) return min(min(L(-1., .78, -1., -.74), L(-1., -.74, -.28, -.74)), min(min(L(-.28, -.74, .04, -.40), L(.04, -.40, 1., -.40)), min(L(1., -.40, 1., .78), L(1., .78, -1., .78))));
    if (g == 13 || g == 14) return min(abs(sdSeg(v, vec2(-.36, 0.), vec2(.36, 0.)) - .64), length(v - vec2(g == 13 ? -.36 : .36, 0.)) - .45);   // the switch
    if (g == 15) { float a = mod(atan(v.y, v.x) + TAU / 16., TAU / 8.) - TAU / 16.; return min(O(0., 0., .58), sdSeg(length(v) * vec2(cos(a), sin(a)), vec2(.66, 0.), vec2(1., 0.))); }
    return min(min(A(0., -.48, .52, 282.5, 102.5), L(.471, -.26, .12, .10)), min(L(.12, .10, 0., .38), L(0., .98, 0., 1.)));   // keys
}
// v: from the middle of the cap, S: how many pixels it has each way, p: where in the window.
vec3 cap(vec3 col, vec2 v, float S, vec2 p, int g, bool lit) {
    float h = S * 0.5, u = S / 23.0, sd = sdRound(v, vec4(-h, -h, h, h), S * 0.38), in_ = aa(sd, 0.0), deep = max(-sd, 0.0);
    if (sd > 1.0) return col;
    float dim = lit ? 1.0 : DIMMED, pale = lit ? 0.0 : 0.30, w = max(2.1 * u, 1.5), r = (12.5 * u - w) * 0.5;
    vec3 c = mix(field(p), vec3(1.0), pale), beside = mix(cycle(DRIFT + 0.10 + (p.x + p.y) / SPAN), vec3(1.0), pale);
    float way = dot(v / (length(v) + 1e-4), vec2(-0.62, -0.78)), rim = aa(abs(sd + 0.75 * u), 0.75 * u);
    col = mix(col, c * 0.30 * dim, in_ * 0.55);
    col = mix(col, beside * dim, in_ * exp(-deep / (2.6 * u)) * 0.80);           // an edge of glass shows what is beside it
    col = mix(col, vec3(dim), rim * (pow(max(way, 0.0), 2.2) * 0.95 + pow(max(-way, 0.0), 4.0) * 0.70));
    return mix(col, mix(c, vec3(1.0), 0.88) * dim, aa(sdGlyph(g, v / r) * r, w * 0.5));
}
