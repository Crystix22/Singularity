// Shared by every pass. World distances are in black hole radii.
// On screen, a distance of 1 is the radius of the hole's shadow.
struct Uniforms {
    size: vec2f, centre: vec2f,
    radius: f32, zoom: f32, elev: f32, roll: f32,
    time: f32, az: f32, mass: f32, grow: f32,
    jet: f32, flare: f32, hover: f32, ign: f32,
    iga: f32, win: f32, neb: f32, fall: f32,
    left: f32, top: f32, low: f32, expo: f32,
    flash: f32, film: f32, hr: f32, blink: f32,
    out_size: vec2f, srgb: f32, yaw: f32,
    seen: vec2f, spare: vec2f,
    k0: vec4f, k1: vec4f, k2: vec4f, k3: vec4f,
}
@group(0) @binding(0) var<uniform> u: Uniforms;

const CAM = 26.0;
const FOV = 2.68;

// Like smoothstep, but the edges may be given in either order
fn ss(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / (b - a), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}
// Turns a direction (right, up, forward) by the camera's yaw
fn turned(d: vec3f, yaw: f32) -> vec3f {
    let c = cos(yaw);
    let s = sin(yaw);
    return vec3f(c * d.x + s * d.z, d.y, c * d.z - s * d.x);
}
fn sq(x: f32) -> f32 { return x * x; }
fn wrap(a: f32, b: f32) -> f32 { return a - b * floor(a / b); }

// Random number for a grid cell. Uses whole numbers so that neighbouring pixels always agree,
// otherwise rounding leaves visible seams in the fog.
fn hash(p: vec3f) -> f32 {
    var v = bitcast<vec3u>(vec3i(floor(p))) * 1664525u + 1013904223u;
    v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
    v ^= v >> vec3u(16u);
    v.x += v.y * v.z;
    return f32(v.x >> 8u) / 16777216.0;
}
fn noise(x: vec3f) -> f32 {
    let i = floor(x);
    var f = fract(x);
    f = f * f * (3.0 - 2.0 * f);
    let e = vec2f(0.0, 1.0);
    return mix(
        mix(mix(hash(i), hash(i + e.yxx), f.x), mix(hash(i + e.xyx), hash(i + e.yyx), f.x), f.y),
        mix(mix(hash(i + e.xxy), hash(i + e.yxy), f.x), mix(hash(i + e.xyy), hash(i + e.yyy), f.x), f.y),
        f.z);
}
fn fbm(p: vec3f) -> f32 {
    return noise(p) * 0.52 + noise(p * 2.03 + 3.1) * 0.27 + noise(p * 4.1 + 7.7) * 0.14 + noise(p * 8.3 + 1.3) * 0.07;
}

struct Projected { ndc: vec3f, depth: f32 }

// World point to screen, with a cheap version of the light bending for things behind the hole
fn project(w: vec3f) -> Projected {
    let o = CAM * vec3f(0.0, sin(u.elev), cos(u.elev));
    let y = vec3f(0.0, cos(u.elev), -sin(u.elev));
    let r = w - o;
    var depth = dot(r, -o / CAM);
    var v = vec2f(r.x, dot(r, y)) / max(depth, 0.05) * CAM / FOV;
    let z = clamp(depth / 70.0, 0.0, 1.0);
    if (depth > CAM) {
        let l = length(v) + 1e-4;
        let e = 2.0 * (depth - CAM) * CAM / (depth * FOV * FOV);
        v *= 0.5 * (l + sqrt(l * l + 4.0 * e)) / l;
        if (length(v) < 1.02) { depth = -1.0; }
    }
    if (u.yaw != 0.0) {
        let d = turned(vec3f(v * FOV / CAM, 1.0), -u.yaw);
        if (d.z < 0.05) { depth = -1.0; }
        v = d.xy / max(d.z, 0.05) * CAM / FOV;
    }
    let c = cos(u.roll);
    let s = sin(u.roll);
    v = vec2f(c * v.x - s * v.y, s * v.x + c * v.y);
    let q = u.centre + u.radius * u.zoom * vec2f(v.x, -v.y);
    return Projected(vec3f(q.x / u.size.x * 2.0 - 1.0, 1.0 - q.y / u.size.y * 2.0, z), depth);
}

struct Full { @builtin(position) pos: vec4f, @location(0) uv: vec2f }

// One triangle that covers the screen. uv starts at the top left.
@vertex fn vs_full(@builtin(vertex_index) i: u32) -> Full {
    let a = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Full(vec4f(a.x * 2.0 - 1.0, 1.0 - a.y * 2.0, 0.0, 1.0), a);
}
fn corner(i: u32) -> vec2f {
    var c = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
    return c[i];
}
