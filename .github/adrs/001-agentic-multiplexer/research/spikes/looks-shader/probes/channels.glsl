// Every channel from a program to a shader, checked in the shader itself: one square per check at the
// top right, green when the number arrived exactly, red when not. channels.py sends the numbers.
float lin(float x) { return x <= 0.04045 ? x / 12.92 : pow((x + 0.055) / 1.055, 2.4); }
float enc(float x) { return x <= 0.0031308 ? 12.92 * x : 1.055 * pow(x, 1.0 / 2.4) - 0.055; }
vec3 toSrgb(vec3 p) {   // the picture is in Display P3
    vec3 c = vec3(lin(p.r), lin(p.g), lin(p.b));
    c = mat3(1.2249, -0.0420, -0.0197, -0.2247, 1.0419, -0.0786, 0.0, 0.0, 1.0979) * c;
    return vec3(enc(max(c.r, 0.0)), enc(max(c.g, 0.0)), enc(max(c.b, 0.0)));
}
bool eq(vec3 a, vec3 b) { return all(lessThan(abs(a * 255.0 - b), vec3(0.5))); }
bool check(int k) {
    if (k == 0) { bool ok = true; for (int i = 16; i < 256; i++) ok = ok && eq(iPalette[i], vec3(float((i * 7) % 256), float((i * 31 + 5) % 256), float(255 - i))); return ok; }
    if (k == 1) return eq(iCurrentCursorColor.rgb, vec3(18.0, 52.0, 87.0));
    if (k == 2) return eq(iCursorColor, vec3(18.0, 52.0, 87.0));
    if (k == 3) return eq(iForegroundColor, vec3(201.0, 202.0, 203.0));
    if (k == 4) return eq(iBackgroundColor, vec3(1.0, 2.0, 3.0));
    if (k == 5) return iCurrentCursorStyle == CURSORSTYLE_BAR;
    if (k == 6) return iCursorVisible == 0;
    if (k == 7) return iTime - iTimeCursorChange < 1.5;
    if (k == 8 || k == 9) {   // 100 cells of row 2 as data: 4 bits a channel, then 8 bits a channel
        bool ok = true; vec2 cell = vec2(16.0, 33.0);
        for (int i = 0; i < 100; i++) {
            vec3 c = toSrgb(texture(iChannel0, (vec2(float(i) + 0.5, float(k - 7) + 0.5) * cell) / iResolution.xy).rgb) * 255.0;
            ivec3 w = k == 8 ? ivec3(i * 5, i * 3 + 1, i * 11 + 7) & 15 : ivec3(i * 5, i * 13 + 1, i * 11 + 7) & 255;
            if (k == 8) ok = ok && ivec3(c / 17.0 + 0.5) == w; else ok = ok && ivec3(c + 0.5) == w;
        }
        return ok;
    }
    if (k == 10) return eq(iSelectionBackgroundColor, vec3(9.0, 8.0, 7.0));
    return false;
}
void mainImage(out vec4 o, in vec2 p) {
    o = texture(iChannel0, p / iResolution.xy);
    if (p.y > 120.0 && p.y < 160.0) { int k = int(p.x / 40.0); if (k < 11) o.rgb = check(k) ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0); }
}
