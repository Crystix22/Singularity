// Glowing points, dust, and floating rocks
struct Glow { @builtin(position) pos: vec4f, @location(0) at: vec2f, @location(1) tint: vec4f }
const HIDDEN = vec4f(9.0, 9.0, 9.0, 1.0);

@vertex fn vs_point(@builtin(vertex_index) i: u32, @location(0) pos: vec3f, @location(1) size: f32, @location(2) tint: vec4f) -> Glow {
    let c = corner(i);
    let p = project(pos);
    if (p.depth < 0.6) { return Glow(HIDDEN, c, tint); }
    let px = clamp(size * u.radius * u.zoom * CAM / FOV / p.depth, 1.4, 900.0);
    return Glow(vec4f(p.ndc.xy + c * px / u.size, p.ndc.z, 1.0), c, tint);
}

fn rand(n: f32) -> f32 { return fract(sin(n * 127.1) * 43758.5453); }

// Near specks are large and soft, like an out of focus lens
@vertex fn vs_dust(@builtin(vertex_index) i: u32, @builtin(instance_index) id: u32) -> Glow {
    let n = f32(id);
    let c = corner(i);
    let b = vec3f(rand(n + 0.1), rand(n + 0.2), rand(n + 0.3)) * 2.0 - 1.0;
    var w = vec3f(wrap(b.x * 20.0 + u.time * (0.10 + 0.22 * rand(n + 0.4)) + 20.0, 40.0) - 20.0,
                  wrap(b.y * 11.0 + u.time * 0.05 * (rand(n + 0.5) - 0.3) + 11.0, 22.0) - 11.0,
                  b.z * 22.0);
    let edge = ss(20.0, 16.0, abs(w.x));
    w *= 1.0 - 0.93 * u.fall * u.fall * (0.5 + 0.5 * rand(n + 0.6));
    let p = project(w);
    let close = p.depth < 7.0;
    let size = (0.012 + 0.03 * rand(n + 0.7)) * select(1.0, 1.9, close);
    let px = clamp(size * u.radius * u.zoom * CAM / FOV / max(p.depth, 0.5), 1.2, 46.0);
    let lit = 2.4 / (1.0 + dot(w, w) * 0.035);
    let words = 1.0 - u.left * 0.92 * ss(-0.3, -0.48, p.ndc.x);
    let a = edge * (0.05 + lit * 0.5) * select(1.0, 0.2, close) * (1.0 + u.fall * 3.0) * words;
    let tint = vec4f(mix(u.k2.rgb, u.k1.rgb, ss(-5.0, 5.0, w.x)) * 0.6 + 0.3, a);
    if (p.depth < 1.2) { return Glow(HIDDEN, c, tint); }
    return Glow(vec4f(p.ndc.xy + c * px / u.size, p.ndc.z, 1.0), c, tint);
}

@fragment fn fs_glow(in: Glow) -> @location(0) vec4f {
    let r = length(in.at);
    if (r > 1.0) { discard; }
    return vec4f(in.tint.rgb * in.tint.a * pow(1.0 - r, 2.2), 0.0);
}

struct Rock {
    @builtin(position) pos: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) surface: vec2f,
    @location(3) fade: f32,
}
@vertex fn vs_rock(@location(0) pos: vec3f, @location(1) normal: vec3f, @location(2) surface: vec2f,
                   @location(3) c0: vec4f, @location(4) c1: vec4f, @location(5) c2: vec4f, @location(6) at: vec4f) -> Rock {
    let m = mat3x3f(c0.xyz, c1.xyz, c2.xyz);
    let world = m * pos * at.w + at.xyz;
    let p = project(world);
    let clip = select(vec4f(p.ndc, 1.0), HIDDEN, p.depth < 0.0);
    return Rock(clip, world, m * normal, surface, c0.w);
}
@fragment fn fs_rock(in: Rock) -> @location(0) vec4f {
    let n = normalize(in.normal);
    let l = normalize(-in.world);
    let v = normalize(CAM * vec3f(0.0, sin(u.elev), cos(u.elev)) - in.world);
    // Boxes touch each other, so skip the hidden sides or they flicker through
    if (dot(n, v) <= 0.0) { discard; }
    let light = mix(u.k2.rgb, u.k1.rgb, ss(-7.0, 7.0, in.world.x));
    let facing = max(dot(n, l), 0.0);
    let rim = pow(1.0 - max(dot(n, v), 0.0), 2.2) * (0.35 + 0.65 * ss(-0.35, 0.5, dot(n, l)));
    let glow = light * (facing * 1.3 + rim * 1.5) * 16.0 / (9.0 + dot(in.world, in.world) * 0.07);
    var c = in.surface.x * (glow + (u.k3.rgb * 0.16 + 0.006) * (0.6 + 0.4 * n.y));
    // Surface above 1.5 is the probe's warning light, up to 1 is glowing crystal
    if (in.surface.y > 1.5) { c += vec3f(6.0, 0.4, 0.25) * u.blink; } else { c += light * in.surface.y * 3.0; }
    return vec4f(c * in.fade, 1.0);
}
