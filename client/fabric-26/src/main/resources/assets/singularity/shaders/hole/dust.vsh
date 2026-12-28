#version 330
#extension GL_ARB_separate_shader_objects : require

#include <singularity:hole.glsl>

// Specks floating around the hole. Near ones are large and soft, like an out of focus lens.
layout(location = 0) out vec2 at;
layout(location = 1) out vec4 tint;

float rand(float n) {
    return fract(sin(n * 127.1) * 43758.5453);
}

void main() {
    float n = float(gl_VertexIndex / 6);
    int corner = gl_VertexIndex % 6;
    at = vec2(corner == 1 || corner == 2 || corner == 4 ? 1.0 : -1.0, corner == 2 || corner == 4 || corner == 5 ? 1.0 : -1.0);
    vec3 b = vec3(rand(n + 0.1), rand(n + 0.2), rand(n + 0.3)) * 2.0 - 1.0;
    vec3 w = vec3(mod(b.x * 20.0 + Time * (0.10 + 0.22 * rand(n + 0.4)) + 20.0, 40.0) - 20.0,
                  mod(b.y * 11.0 + Time * 0.05 * (rand(n + 0.5) - 0.3) + 11.0, 22.0) - 11.0,
                  b.z * 22.0);
    float edge = ss(20.0, 16.0, abs(w.x));
    w *= 1.0 - 0.93 * Fall * Fall * (0.5 + 0.5 * rand(n + 0.6));

    // To the screen, with a cheap version of the light bending for things behind the hole
    vec3 o = CAM * vec3(0.0, sin(Elev), cos(Elev));
    vec3 y = vec3(0.0, cos(Elev), -sin(Elev));
    vec3 r = w - o;
    float depth = dot(r, -o / CAM);
    vec2 v = vec2(r.x, dot(r, y)) / max(depth, 0.05) * CAM / FOV;
    bool hidden = depth < 1.2;
    if (depth > CAM) {
        float l = length(v) + 1e-4;
        float e = 2.0 * (depth - CAM) * CAM / (depth * FOV * FOV);
        v *= 0.5 * (l + sqrt(l * l + 4.0 * e)) / l;
        hidden = length(v) < 1.02;
    }
    float c = cos(Roll);
    float s = sin(Roll);
    v = vec2(c * v.x - s * v.y, s * v.x + c * v.y);
    vec2 place = (Centre + Radius * Zoom * v) / Size * 2.0 - 1.0;

    bool close = depth < 7.0;
    float size = (0.012 + 0.03 * rand(n + 0.7)) * (close ? 1.9 : 1.0);
    float px = clamp(size * Radius * Zoom * CAM / FOV / max(depth, 0.5), 1.2, 46.0);
    float lit = 2.4 / (1.0 + dot(w, w) * 0.035);
    float words = 1.0 - Words * 0.92 * ss(-0.3, -0.48, place.x);
    float a = edge * (0.05 + lit * 0.5) * (close ? 0.2 : 1.0) * (1.0 + Fall * 3.0) * words;
    tint = vec4(mix(K2.rgb, K1.rgb, ss(-5.0, 5.0, w.x)) * 0.6 + 0.3, a);
    gl_Position = hidden ? vec4(9.0, 9.0, 0.5, 1.0) : vec4(place + at * px / Size, 0.5, 1.0);
}
