// The launcher's black hole, see crates/scene/shaders. World distances are in black hole radii.
// On screen, a distance of 1 is the radius of the hole's shadow. Everything counts from the bottom left.
layout(std140) uniform Hole {
    vec2 Size;
    vec2 Centre;
    float Radius;
    float Zoom;
    float Elev;
    float Roll;
    float Time;
    float Az;
    float Jet;
    float Flare;
    float Fall;
    float Words;
    float Dim;
    float Film;
    vec2 OutSize;
    vec2 Spare;
    vec4 K0;
    vec4 K1;
    vec4 K2;
    vec4 K3;
};

const float CAM = 26.0;
const float FOV = 2.68;

// Like smoothstep, but the edges may be given in either order
float ss(float a, float b, float x) {
    float t = clamp((x - a) / (b - a), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

float sq(float x) {
    return x * x;
}

// Random number for a grid cell. Uses whole numbers so that neighbouring pixels always agree,
// otherwise rounding leaves visible seams in the fog.
float hash(vec3 p) {
    uvec3 v = uvec3(ivec3(floor(p))) * 1664525u + 1013904223u;
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v ^= v >> 16u;
    v.x += v.y * v.z;
    return float(v.x >> 8u) / 16777216.0;
}

float noise(vec3 x) {
    vec3 i = floor(x);
    vec3 f = fract(x);
    f = f * f * (3.0 - 2.0 * f);
    vec2 e = vec2(0.0, 1.0);
    return mix(
        mix(mix(hash(i), hash(i + e.yxx), f.x), mix(hash(i + e.xyx), hash(i + e.yyx), f.x), f.y),
        mix(mix(hash(i + e.xxy), hash(i + e.yxy), f.x), mix(hash(i + e.xyy), hash(i + e.yyy), f.x), f.y),
        f.z);
}

float fbm(vec3 p) {
    return noise(p) * 0.52 + noise(p * 2.03 + 3.1) * 0.27 + noise(p * 4.1 + 7.7) * 0.14 + noise(p * 8.3 + 1.3) * 0.07;
}
