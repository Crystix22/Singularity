#version 330
#extension GL_ARB_separate_shader_objects : require

#include <singularity:hole.glsl>

// The black hole. Each pixel's light ray is bent step by step around it,
// collecting the disk, haze and jets it passes through.
layout(location = 0) in vec2 texCoord;
layout(location = 0) out vec4 fragColor;

const float RI = 3.7;
const float RO = 11.8;

float gas(float a, float r, float t) {
    float b = a - t * 5.5 * pow(r, -1.5);
    vec3 q = vec3(cos(b) * 1.9, sin(b) * 1.9, r * 2.3);
    return noise(q) * 0.5 + noise(q * vec3(2.1, 2.1, 2.7) + 5.0) * 0.3 + noise(q * vec3(4.0, 4.0, 6.0) + 9.0) * 0.2;
}

vec4 disk(vec3 p, vec3 v) {
    float r = length(p.xz);
    if (r < RI || r > RO) {
        return vec4(0.0);
    }
    float a = atan(p.z, p.x);
    // Two copies of the pattern fade into each other so it never winds up too tightly
    float cycle = 26.0;
    float t1 = mod(Time, cycle);
    float t2 = mod(Time + cycle * 0.5, cycle);
    float g = mix(gas(a, r, t1), gas(a + 2.4, r, t2), abs(t1 / cycle * 2.0 - 1.0));
    float k = (r - RI) / (RO - RI);
    float e = ss(0.0, 0.06, k) * pow(1.0 - k, 1.5);
    g = ss(0.29, 0.85, g + 0.14 * (1.0 - k));
    // Gas coming towards us is brighter and bluer, gas going away is dimmer and redder
    float dop = 1.0 / (1.0 + 0.62 * sqrt(2.6 / r) * dot(vec3(-p.z, 0.0, p.x) / r, normalize(v)));
    vec3 side = mix(K2.rgb, K1.rgb, ss(0.74, 1.3, dop));
    vec3 col = mix(side, K0.rgb, (1.0 - ss(0.0, 0.34, k)) * ss(0.45, 1.3, 1.05 - 0.35 * dop + 0.45 * g));
    float i = e * (0.1 + 1.55 * g * g) * pow(dop, 2.5) * (1.75 - 1.1 * k) * (1.0 + Flare * 1.5);
    return vec4(col * i, clamp(e * (0.2 + g) * 1.05, 0.0, 0.95));
}

vec3 sky(vec3 d0) {
    float c0 = cos(Az);
    float s0 = sin(Az);
    vec3 d = vec3(c0 * d0.x + s0 * d0.z, d0.y, -s0 * d0.x + c0 * d0.z);
    vec3 c = vec3(0.0);
    for (int i = 0; i < 3; i++) {
        vec3 q = d * (i == 0 ? 34.0 : i == 1 ? 62.0 : 118.0);
        vec3 id = floor(q);
        vec3 f = fract(q) - 0.5;
        float r = hash(id + float(i) * 31.0);
        if (r > 0.962) {
            float b = (r - 0.962) / 0.038;
            float twinkle = 0.8 + 0.2 * sin(Time * (1.0 + 3.0 * hash(id + 9.0)) + r * 900.0);
            float width = i == 0 ? 0.075 : 0.13;
            vec3 tint = mix(vec3(0.62, 0.76, 1.0), vec3(1.0, 0.8, 0.62), hash(id + 3.0));
            c += tint * ss(width, 0.0, length(f)) * (b * b * b * 8.0 + 0.2) * twinkle;
        }
    }
    vec3 w = d * 1.7 + vec3(Time * 0.004, 0.0, Time * 0.003);
    float n = fbm(w + fbm(w * 1.6) * 1.4);
    c += K3.rgb * 1.25 * pow(ss(0.43, 0.92, n), 1.5);
    c += K2.rgb * 0.05 * ss(0.5, 0.95, noise(w * 1.6 + 9.0)) * n;
    c += K1.rgb * 0.05 * ss(0.5, 0.95, noise(w * 1.3 + 21.0)) * n;
    return c;
}

void main() {
    vec2 p = (texCoord * Size - Centre) / Radius / Zoom;
    float cr = cos(Roll);
    float sr = sin(Roll);
    p = vec2(cr * p.x + sr * p.y, -sr * p.x + cr * p.y);
    float l = length(p);
    vec3 o = CAM * vec3(0.0, sin(Elev), cos(Elev));
    vec3 y = vec3(0.0, cos(Elev), -sin(Elev));
    vec3 v = normalize(-o / CAM + (vec3(p.x, 0.0, 0.0) + y * p.y) * FOV / CAM);
    float b = dot(o, v);
    vec3 closest = o - v * b;
    // Rays pointing away from the hole can never reach it
    float disc = b > 0.0 ? -1.0 : b * b - (CAM * CAM - 256.0);
    vec3 col = vec3(0.0);
    float tr = 1.0;
    bool gone = true;
    if (disc > 0.0) {
        gone = false;
        vec3 s = o + v * (-b - sqrt(disc));
        vec3 am = cross(s, v);
        float h2 = dot(am, am);
        float haze = 0.0;
        float jet = 0.0;
        float near = 99.0;
        int hits = 0;
        s += v * hash(vec3(gl_FragCoord.xy, 1.0)) * 0.25;
        for (int i = 0; i < 140; i++) {
            float r = length(s);
            near = min(near, r);
            if (r < 1.02) {
                break;
            }
            if (r > 16.1 && dot(s, v) > 0.0) {
                gone = true;
                break;
            }
            float dt = clamp(r * 0.108, 0.06, 1.2);
            v += -1.5 * h2 * s / (r * r * r * r * r) * dt;
            vec3 s0 = s;
            s += v * dt;
            haze += tr * exp(-abs(s.y) * 1.7) * ss(RO + 2.0, RI - 1.0, r) * dt;
            if (Jet > 0.0) {
                float ax = dot(s.xz, s.xz);
                float ay = abs(s.y);
                float reach = ss(0.9, 2.4, ay) * ss(15.0 * Jet + 0.5, 15.0 * Jet - 5.0, ay);
                jet += tr * exp(-ax / (0.03 + ay * ay * 0.0032)) * reach * (0.6 + 0.8 * noise(vec3(s.xz * 2.0, ay * 1.4 - Time * 7.0))) * dt;
            }
            // Only the first two passes through the disk are drawn, later ones are thinner than a pixel
            if (s0.y * s.y < 0.0 && hits < 2) {
                hits++;
                vec4 k = disk(mix(s0, s, s0.y / (s0.y - s.y)), v);
                if (hits > 1) {
                    k *= ss(1.53, 1.8, near);
                }
                col += tr * k.rgb;
                tr *= 1.0 - k.a;
            }
            if (tr < 0.02) {
                break;
            }
        }
        col += mix(K2.rgb, K1.rgb, 0.5 + 0.5 * clamp(p.x * 0.35, -1.0, 1.0)) * haze * 0.03 * (1.0 + Flare);
        col += mix(K1.rgb, vec3(1.0), 0.2) * jet * 1.7 * sin(min(Jet, 1.0) * 1.5708);
    }
    if (gone) {
        // The steps above only bend light within 16 radii. Add the gentle bending from everywhere else,
        // otherwise there is a visible edge where it starts.
        float miss = length(closest);
        float inside = sqrt(max(256.0 - miss * miss, 0.0));
        float done = inside * (3.0 * miss * miss + 2.0 * inside * inside) / 4096.0;
        v = normalize(v) - closest / (miss * max(miss, 1.0)) * max(1.0 - b / CAM - done, 0.0);
        col += tr * sky(normalize(v)) * ss(1.0, 1.12, l);
    }
    // Drifting fog, brighter near the light
    float fog = fbm(vec3(p * 0.34 + vec2(Time * 0.012, 0.0), Time * 0.02));
    col += mix(K2.rgb, K1.rgb, ss(-3.0, 3.0, p.x)) * ss(0.44, 0.9, fog) * 0.085 * exp(-l * 0.26) * ss(0.95, 1.7, l);
    col += K3.rgb * ss(0.46, 0.95, fog) * 0.13 * ss(0.95, 1.7, l);
    fragColor = vec4(min(col, vec3(60.0)), 1.0);
}
