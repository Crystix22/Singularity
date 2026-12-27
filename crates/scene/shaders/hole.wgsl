// The black hole. Each pixel's light ray is bent step by step around it,
// collecting the disk, haze and jets it passes through.
const RI = 3.7;

fn gas(a: f32, r: f32, t: f32) -> f32 {
    let b = a - t * 5.5 * pow(r, -1.5);
    let q = vec3f(cos(b) * 1.9, sin(b) * 1.9, r * 2.3);
    return noise(q) * 0.5 + noise(q * vec3f(2.1, 2.1, 2.7) + 5.0) * 0.3 + noise(q * vec3f(4.0, 4.0, 6.0) + 9.0) * 0.2;
}

fn disk(p: vec3f, v: vec3f, ro: f32) -> vec4f {
    let r = length(p.xz);
    if (r < RI || r > ro) { return vec4f(0.0); }
    let a = atan2(p.z, p.x);
    // Two copies of the pattern fade into each other so it never winds up too tightly
    let cycle = 26.0;
    let t1 = wrap(u.time, cycle);
    let t2 = wrap(u.time + cycle * 0.5, cycle);
    var g = mix(gas(a, r, t1), gas(a + 2.4, r, t2), abs(t1 / cycle * 2.0 - 1.0));
    let k = (r - RI) / (ro - RI);
    var e = ss(0.0, 0.06, k) * pow(1.0 - k, 1.5);
    g = ss(0.29, 0.85, g + 0.14 * (1.0 - k));
    // Gas coming towards us is brighter and bluer, gas going away is dimmer and redder
    var dop = 1.0 / (1.0 + 0.62 * sqrt(2.6 / r) * dot(vec3f(-p.z, 0.0, p.x) / r, normalize(v)));
    let side = mix(u.k2.rgb, u.k1.rgb, ss(0.74, 1.3, dop));
    var col = mix(side, u.k0.rgb, (1.0 - ss(0.0, 0.34, k)) * ss(0.45, 1.3, 1.05 - 0.35 * dop + 0.45 * g));
    var hot = 0.0;
    // Ignition: two fronts of fire race around the disk from where the star's gas lands
    if (u.ign <= 1.5) {
        let front = abs(fract((a - u.iga - (r - RI) * 0.16) / 6.28318 + 0.5) - 0.5) * 2.0 + (gas(a, r, 0.0) - 0.5) * 0.16;
        let lit = ss(u.ign + 0.02, u.ign - 0.26, front);
        hot = exp(-sq((front - u.ign + 0.10) * 9.0)) * ss(0.0, 0.1, u.ign) * ss(1.25, 1.0, u.ign);
        col = mix(col, vec3f(1.0, 0.93, 0.82), hot * 0.8);
        e *= max(lit, hot);
        dop *= 1.0 + hot * 0.55;
    }
    let i = e * (0.1 + 1.55 * g * g + hot * 1.1) * pow(dop, 2.5) * (1.75 - 1.1 * k) * (1.0 + u.hover * 0.25 + u.flare * 1.5);
    return vec4f(col * i, clamp(e * (0.2 + g) * 1.05, 0.0, 0.95));
}

fn sky(d0: vec3f) -> vec3f {
    let c0 = cos(u.az);
    let s0 = sin(u.az);
    let d = vec3f(c0 * d0.x + s0 * d0.z, d0.y, -s0 * d0.x + c0 * d0.z);
    var c = vec3f(0.0);
    var scales = array<f32, 3>(34.0, 62.0, 118.0);
    for (var i = 0; i < 3; i++) {
        let q = d * scales[i];
        let id = floor(q);
        let f = fract(q) - 0.5;
        let r = hash(id + f32(i) * 31.0);
        if (r > 0.962) {
            let b = (r - 0.962) / 0.038;
            let twinkle = 0.8 + 0.2 * sin(u.time * (1.0 + 3.0 * hash(id + 9.0)) + r * 900.0);
            let width = select(0.13, 0.075, i == 0);
            let tint = mix(vec3f(0.62, 0.76, 1.0), vec3f(1.0, 0.8, 0.62), hash(id + 3.0));
            c += tint * ss(width, 0.0, length(f)) * (b * b * b * 8.0 + 0.2) * twinkle;
        }
    }
    let w = d * 1.7 + vec3f(u.time * 0.004, 0.0, u.time * 0.003);
    let n = fbm(w + fbm(w * 1.6) * 1.4);
    c += (u.k3.rgb * 1.25 + (u.k1.rgb * 0.05 + u.k3.rgb) * (u.neb - 1.0)) * pow(ss(0.43, 0.92, n), 1.5) * u.neb;
    c += u.k2.rgb * 0.05 * ss(0.5, 0.95, noise(w * 1.6 + 9.0)) * n;
    c += u.k1.rgb * 0.05 * ss(0.5, 0.95, noise(w * 1.3 + 21.0)) * n;
    return c;
}

// Looking out from inside the hole: the whole sky squeezed into one circle
fn from_inside(p: vec2f, l: f32, f: vec3f, x: vec3f, y: vec3f) -> vec3f {
    let e = l / u.win;
    let q = p / (l + 1e-4);
    let side = mix(u.k2.rgb, u.k1.rgb, 0.5 + 0.5 * q.x);
    var c = vec3f(0.0);
    if (e < 1.0) {
        let a = e * 2.1;
        c = sky(f * cos(a) + (x * q.x + y * q.y) * sin(a)) * (1.6 + 2.0 * e * e) + u.k1.rgb * 0.05 + side * pow(e, 9.0) * 2.6;
    } else {
        c = side * exp(-(e - 1.0) * 5.0) * 0.35;
    }
    let t = noise(vec3f(q * 3.0, u.time * 1.5));
    return c + mix(side, vec3f(1.0), 0.45) * exp(-sq((e - 1.0) * (17.0 + 9.0 * t))) * (3.0 + 5.0 * t);
}

@fragment fn fs_hole(in: Full) -> @location(0) vec4f {
    var p = (in.pos.xy - u.centre) / u.radius / u.zoom;
    p.y = -p.y;
    let cr = cos(u.roll);
    let sr = sin(u.roll);
    p = vec2f(cr * p.x + sr * p.y, -sr * p.x + cr * p.y);
    // Direction of this pixel's ray, and the same thing as a distance from the hole on screen
    var ray = vec3f(p * FOV / CAM, 1.0);
    if (u.yaw != 0.0) {
        ray = normalize(turned(ray, u.yaw));
        p = vec2f(atan2(ray.x, ray.z), asin(clamp(ray.y, -1.0, 1.0))) * CAM / FOV;
    }
    let l = length(p);
    let o = CAM * vec3f(0.0, sin(u.elev), cos(u.elev));
    let f = -o / CAM;
    let x = vec3f(1.0, 0.0, 0.0);
    let y = vec3f(0.0, cos(u.elev), -sin(u.elev));
    if (u.win > 0.0) { return vec4f(min(from_inside(p, l, f, x, y), vec3f(60.0)), 1.0); }

    var v = normalize(f * ray.z + x * ray.x + y * ray.y);
    let b = dot(o, v);
    let closest = o - v * b;
    // Rays pointing away from the hole can never reach it
    let disc = select(b * b - (CAM * CAM - 256.0), -1.0, b > 0.0);
    let ro = mix(RI + 0.05, 11.8, u.grow);
    var col = vec3f(0.0);
    var tr = 1.0;
    var gone = true;
    if (disc > 0.0 && u.mass > 0.01) {
        gone = false;
        var s = o + v * (-b - sqrt(disc));
        let am = cross(s, v);
        let h2 = dot(am, am) * u.mass;
        var haze = 0.0;
        var jet = 0.0;
        var near = 99.0;
        var hits = 0;
        s += v * hash(vec3f(in.pos.xy, 1.0)) * 0.25;
        for (var i = 0; i < 140; i++) {
            let r = length(s);
            near = min(near, r);
            if (r < 1.02) { break; }
            if (r > 16.1 && dot(s, v) > 0.0) { gone = true; break; }
            let dt = clamp(r * 0.108, 0.06, 1.2);
            v += -1.5 * h2 * s / (r * r * r * r * r) * dt;
            let s0 = s;
            s += v * dt;
            haze += tr * exp(-abs(s.y) * 1.7) * ss(ro + 2.0, RI - 1.0, r) * dt;
            if (u.jet > 0.0) {
                let ax = dot(s.xz, s.xz);
                let ay = abs(s.y);
                let reach = ss(0.9, 2.4, ay) * ss(15.0 * u.jet + 0.5, 15.0 * u.jet - 5.0, ay);
                jet += tr * exp(-ax / (0.03 + ay * ay * 0.0032)) * reach * (0.6 + 0.8 * noise(vec3f(s.xz * 2.0, ay * 1.4 - u.time * 7.0))) * dt;
            }
            // Only the first two passes through the disk are drawn, later ones are thinner than a pixel
            if (s0.y * s.y < 0.0 && hits < 2) {
                hits++;
                var k = disk(mix(s0, s, s0.y / (s0.y - s.y)), v, ro);
                if (hits > 1) { k *= ss(1.53, 1.8, near); }
                col += tr * k.rgb;
                tr *= 1.0 - k.a;
            }
            if (tr < 0.02) { break; }
        }
        col += mix(u.k2.rgb, u.k1.rgb, 0.5 + 0.5 * clamp(p.x * 0.35, -1.0, 1.0)) * haze * 0.03 * u.grow * (1.0 + u.flare);
        col += mix(u.k1.rgb, vec3f(1.0), 0.2) * jet * 1.7 * sin(min(u.jet, 1.0) * 1.5708);
    }
    if (gone) {
        // The steps above only bend light within 16 radii. Add the gentle bending from everywhere else,
        // otherwise there is a visible edge where it starts.
        let miss = length(closest);
        let inside = sqrt(max(256.0 - miss * miss, 0.0));
        let done = inside * (3.0 * miss * miss + 2.0 * inside * inside) / 4096.0;
        v = normalize(v) - closest / (miss * max(miss, 1.0)) * max(1.0 - b / CAM - done, 0.0);
        col += tr * sky(normalize(v)) * mix(1.0, ss(1.0, 1.12, l), step(0.5, u.mass));
    }
    // Drifting fog, brighter near the light
    let fog = fbm(vec3f(p * 0.34 + vec2f(u.time * 0.012, 0.0), u.time * 0.02));
    col += mix(u.k2.rgb, u.k1.rgb, ss(-3.0, 3.0, p.x)) * ss(0.44, 0.9, fog) * 0.085 * exp(-l * 0.26) * u.grow * ss(0.95, 1.7, l);
    col += u.k3.rgb * ss(0.46, 0.95, fog) * 0.13 * ss(0.95, 1.7, l + (1.0 - u.grow) * 2.0);
    return vec4f(min(col, vec3f(60.0)), 1.0);
}
