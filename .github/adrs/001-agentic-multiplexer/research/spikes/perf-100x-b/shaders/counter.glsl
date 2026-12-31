// Only for measuring: writes how many pictures Ghostty has drawn (iFrame) into the bottom left corner (or the top left, if y runs the other way), as 24
// squares of 8 pixels, white for a 1. Two captures of the window then say how many were drawn between them.
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    fragColor = texture(iChannel0, fragCoord / iResolution.xy);
    vec2 q = vec2(fragCoord.x, iResolution.y - fragCoord.y);
    q.x -= 64.0;                // clear of the round corner of the window
    if (q.y < 8.0 && q.x >= 0.0 && q.x < 192.0) fragColor = vec4(vec3(float((iFrame >> int(q.x / 8.0)) & 1)), 1.0);
}
