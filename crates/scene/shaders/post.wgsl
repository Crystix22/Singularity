// Bloom and light shafts
@group(1) @binding(0) var samp: sampler;
@group(1) @binding(1) var img: texture_2d<f32>;

fn pick(uv: vec2f) -> vec3f { return textureSampleLevel(img, samp, uv, 0.0).rgb; }

fn soften(uv: vec2f) -> vec3f {
    let px = 0.5 / vec2f(textureDimensions(img));
    return (pick(uv + px * vec2f(-1.0, -1.0)) + pick(uv + px * vec2f(1.0, -1.0)) + pick(uv + px * vec2f(-1.0, 1.0)) + pick(uv + px)) * 0.25;
}

@fragment fn fs_bright(in: Full) -> @location(0) vec4f {
    let c = soften(in.uv);
    let l = max(c.r, max(c.g, c.b));
    return vec4f(c * ss(0.45, 1.8, l) * min(1.0, 14.0 / max(l, 0.01)), 1.0);
}

@fragment fn fs_down(in: Full) -> @location(0) vec4f { return vec4f(soften(in.uv), 1.0); }

@fragment fn fs_up(in: Full) -> @location(0) vec4f {
    let px = 1.0 / vec2f(textureDimensions(img));
    let a = px * vec2f(1.0, 0.0);
    let b = px * vec2f(0.0, 1.0);
    var c = pick(in.uv) * 4.0;
    c += (pick(in.uv + a) + pick(in.uv - a) + pick(in.uv + b) + pick(in.uv - b)) * 2.0;
    c += pick(in.uv + a + b) + pick(in.uv - a - b) + pick(in.uv + a - b) + pick(in.uv - a + b);
    return vec4f(c / 16.0 * 0.95, 1.0);
}

@fragment fn fs_rays(in: Full) -> @location(0) vec4f {
    let stride = (u.seen / u.size - in.uv) / 44.0;
    var p = in.uv + stride * fract(sin(dot(in.pos.xy, vec2f(12.9, 78.2))) * 43758.5);
    var c = vec3f(0.0);
    var w = 1.0;
    for (var i = 0; i < 40; i++) {
        c += min(pick(p), vec3f(2.6)) * w;
        w *= 0.952;
        p += stride;
    }
    return vec4f(c / 40.0 * ss(0.9, 0.3, u.yaw), 1.0);
}
