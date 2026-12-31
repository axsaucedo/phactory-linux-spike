#version 430 core
layout(binding = 1, std140) uniform Globals {
  vec3 iResolution; float iTime; float iTimeDelta; float iFrameRate; int iFrame; float iChannelTime[4]; vec3 iChannelResolution[4]; vec4 iMouse; vec4 iDate; float iSampleRate;
  vec4 iCurrentCursor; vec4 iPreviousCursor; vec4 iCurrentCursorColor; vec4 iPreviousCursorColor;
  int s0_; int s1_; int s2_; float iTimeCursorChange; float iTimeFocus; int iFocus; float pad0_; float pad1_;
  vec3 iPalette[256]; vec3 iBackgroundColor; vec3 iForegroundColor;
};
layout(binding = 0) uniform sampler2D iChannel0;
layout(location = 0) out vec4 _fragColor;
#define texture2D texture
void mainImage(out vec4 fragColor, in vec2 fragCoord);
void main() { mainImage(_fragColor, gl_FragCoord.xy); }
