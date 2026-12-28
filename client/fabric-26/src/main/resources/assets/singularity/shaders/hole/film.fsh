#version 330
#extension GL_ARB_separate_shader_objects : require

#include <singularity:hole.glsl>

// The final picture: glow, light shafts, lens effects, colour and grain
uniform sampler2D SceneSampler;
uniform sampler2D BloomSampler;
uniform sampler2D WideSampler;
uniform sampler2D RaysSampler;

layout(location = 0) in vec2 texCoord;
layout(location = 0) out vec4 fragColor;

vec3 aces(vec3 x) {
    return clamp(x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14), vec3(0.0), vec3(1.0));
}

vec3 scene(vec2 uv) {
    return textureLod(SceneSampler, uv, 0.0).rgb;
}

vec3 wide(vec2 uv) {
    return textureLod(WideSampler, uv, 0.0).rgb;
}

void main() {
    vec2 uv = texCoord;
    vec2 c = uv - 0.5;
    vec2 hole = Centre / Size;
    vec2 fringe = c * dot(c, c) * 0.0045 * Film;
    vec3 col = vec3(scene(uv + fringe).r, scene(uv).g, scene(uv - fringe).b);
    vec2 aspect = vec2(OutSize.x / OutSize.y, 1.0);
    // Glow is held back inside the hole so it stays properly black
    float dark = mix(0.16, 1.0, ss(0.62, 1.12, length((uv - hole) * aspect) / (Radius * Zoom / Size.y)));
    col += textureLod(BloomSampler, uv, 0.0).rgb * 0.075 * dark;
    float fog = 0.45 + 0.9 * fbm(vec3((uv - hole) * aspect * 3.2 + vec2(Time * 0.02, 0.0), Time * 0.05));
    col += textureLod(RaysSampler, uv, 0.0).rgb * fog * 0.30 * dark;
    if (Film > 0.0) {
        vec3 streak = vec3(0.0);
        for (int i = -14; i < 15; i++) {
            streak += wide(uv + vec2(float(i) * 0.03, 0.0)) * exp(-abs(float(i)) * 0.2);
        }
        col += streak * mix(vec3(0.4, 0.6, 1.0), K1.rgb, 0.4) * 0.0034 * dark;
        vec3 ghosts = vec3(0.0);
        for (int i = 0; i < 4; i++) {
            vec2 g = 0.5 + c * (i == 0 ? -0.55 : i == 1 ? -1.35 : i == 2 ? 0.42 : -2.1);
            ghosts += wide(g) * ss(0.62, 0.1, length(g - 0.5)) * (i == 1 ? vec3(0.5, 0.7, 1.0) : vec3(0.8, 0.6, 1.0));
        }
        col += ghosts * 0.007 * dark;
    }
    col *= 1.0 - 0.62 * ss(0.35, 1.02, length(c * vec2(1.12, 1.0) * 1.25));
    // Darker behind the words
    col *= 1.0 - Words * 0.8 * ss(0.40, 0.06, uv.x);
    col *= 1.0 - Dim;
    col = pow(aces(col * 0.8), vec3(0.4545 * 1.06));
    float grain = fract(sin(dot(gl_FragCoord.xy + fract(Time) * 61.0, vec2(12.9898, 78.233))) * 43758.5453) - 0.5;
    col += grain * (0.008 + 0.034 * Film * (1.0 - 0.6 * dot(col, vec3(0.33))));
    fragColor = vec4(col, 1.0);
}
