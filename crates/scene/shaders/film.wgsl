// The final picture: glow, light shafts, lens effects, colour and grain
@group(1) @binding(0) var samp: sampler;
@group(1) @binding(1) var scene_tex: texture_2d<f32>;
@group(1) @binding(2) var bloom_tex: texture_2d<f32>;
@group(1) @binding(3) var wide_tex: texture_2d<f32>;
@group(1) @binding(4) var rays_tex: texture_2d<f32>;

fn aces(x: vec3f) -> vec3f {
    return clamp(x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14), vec3f(0.0), vec3f(1.0));
}
fn scene(uv: vec2f) -> vec3f { return textureSampleLevel(scene_tex, samp, uv, 0.0).rgb; }
fn wide(uv: vec2f) -> vec3f { return textureSampleLevel(wide_tex, samp, uv, 0.0).rgb; }

@fragment fn fs_film(in: Full) -> @location(0) vec4f {
    let uv = in.uv;
    let c = uv - 0.5;
    let hole = u.centre / u.size;
    let fringe = c * dot(c, c) * 0.0045 * u.film;
    var col = vec3f(scene(uv + fringe).r, scene(uv).g, scene(uv - fringe).b);
    let aspect = vec2f(u.out_size.x / u.out_size.y, 1.0);
    // Glow is held back inside the hole so it stays properly black
    let dark = mix(0.16, 1.0, ss(0.62, 1.12, length((uv - hole) * aspect) / max(u.hr, 0.001)));
    col += textureSampleLevel(bloom_tex, samp, uv, 0.0).rgb * 0.075 * dark;
    let fog = 0.45 + 0.9 * fbm(vec3f((uv - hole) * aspect * 3.2 + vec2f(u.time * 0.02, 0.0), u.time * 0.05));
    col += textureSampleLevel(rays_tex, samp, uv, 0.0).rgb * fog * 0.30 * dark;
    if (u.film > 0.0) {
        var streak = vec3f(0.0);
        for (var i = -14; i < 15; i++) {
            let k = f32(i);
            streak += wide(uv + vec2f(k * 0.03, 0.0)) * exp(-abs(k) * 0.2);
        }
        col += streak * mix(vec3f(0.4, 0.6, 1.0), u.k1.rgb, 0.4) * 0.0034 * dark;
        var ghosts = vec3f(0.0);
        var spots = array<f32, 4>(-0.55, -1.35, 0.42, -2.1);
        for (var i = 0; i < 4; i++) {
            let g = 0.5 + c * spots[i];
            ghosts += wide(g) * ss(0.62, 0.1, length(g - 0.5)) * select(vec3f(0.8, 0.6, 1.0), vec3f(0.5, 0.7, 1.0), i == 1);
        }
        col += ghosts * 0.007 * dark;
    }
    col *= 1.0 - 0.62 * ss(0.35, 1.02, length(c * vec2f(1.12, 1.0) * 1.25));
    // Darker behind the words
    col *= 1.0 - u.left * 0.8 * ss(0.40, 0.06, uv.x);
    col *= 1.0 - u.low * 0.72 * ss(0.38, 0.64, uv.y);
    col *= 1.0 - u.top * 0.7 * ss(0.16, 0.0, uv.y);
    col = mix(aces(col * u.expo), vec3f(1.0, 0.985, 0.96), u.flash);
    col = pow(col, vec3f(0.4545 * 1.06));
    let grain = fract(sin(dot(in.pos.xy + fract(u.time) * 61.0, vec2f(12.9898, 78.233))) * 43758.5453) - 0.5;
    col += grain * (0.008 + 0.034 * u.film * (1.0 - 0.6 * dot(col, vec3f(0.33))));
    if (u.srgb > 0.5) { col = pow(max(col, vec3f(0.0)), vec3f(2.2)); }
    return vec4f(col, 1.0);
}
