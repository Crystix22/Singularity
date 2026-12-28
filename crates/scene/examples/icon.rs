//! Draws the app icon by bending light around a small black hole, no graphics card needed.
//!
//! `cargo run --release -p singularity-scene --example icon -- assets/icon`
//!
//! Every size is drawn on its own, because shrinking the big one turns the disk to mush.
use std::{fs, io::Write, path::PathBuf};

type V = [f32; 3];

const SIZES: [usize; 9] = [16, 20, 24, 32, 40, 48, 64, 128, 256];
/// Distances are in black hole widths, so the edge of no return is at 1.
const DISK_IN: f32 = 2.7;

struct Look {
    /// How much space fits across half the icon.
    zoom: f32,
    /// How far above the disk we are, in degrees.
    above: f32,
    disk_out: f32,
    /// How much the disk is split into fine rings.
    rings: f32,
    bright: f32,
    /// Samples along each side of a pixel.
    samples: usize,
    stars: bool,
}

fn look(size: usize) -> Look {
    // 0 at 16 pixels, 1 at 128 and up
    let t = ((size as f32 / 16.0).log2() / 3.0).min(1.0);
    let mix = |small: f32, big: f32| small + (big - small) * t;
    Look {
        zoom: mix(5.7, 7.9),
        above: mix(13.0, 11.0),
        disk_out: mix(5.5, 7.5),
        rings: mix(0.0, 0.5),
        bright: mix(2.4, 1.9),
        samples: if size >= 128 { 5 } else { 12 },
        stars: size >= 64,
    }
}

fn add(a: V, b: V, k: f32) -> V {
    std::array::from_fn(|i| a[i] + b[i] * k)
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn lerp(a: V, b: V, t: f32) -> V {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Follows one ray of light backwards. Gives its colour, and how much of the sky it still sees.
fn trace(x: f32, y: f32, look: &Look) -> (V, f32) {
    let (sin, cos) = look.above.to_radians().sin_cos();
    let (up, away): (V, V) = ([0.0, cos, -sin], [0.0, -sin, -cos]);
    let mut p = add(add([x, 0.0, 0.0], up, y), away, -24.0);
    let mut v = away;
    let spin = cross(p, v);
    let bend = -1.5 * dot(spin, spin);
    let (mut colour, mut clear) = ([0.0; 3], 1.0_f32);
    for _ in 0..900 {
        let r2 = dot(p, p);
        let r = r2.sqrt();
        if r < 1.0 {
            return (colour, 0.0);
        }
        if r > 26.0 && dot(p, v) > 0.0 {
            break;
        }
        let step = 0.035 * r;
        v = add(v, p, bend / (r2 * r2 * r) * step);
        let next = add(p, v, step);
        if p[1] * next[1] < 0.0 {
            let hit = add(p, add(next, p, -1.0), p[1] / (p[1] - next[1]));
            let (light, solid) = disk(hit, v, look);
            colour = add(colour, light, clear);
            clear *= 1.0 - solid;
        }
        p = next;
    }
    (colour, clear)
}

fn disk(p: V, v: V, look: &Look) -> (V, f32) {
    let r = dot(p, p).sqrt();
    let shape = smooth(DISK_IN - 0.1, DISK_IN + 0.25, r)
        * (1.0 - smooth(look.disk_out * 0.62, look.disk_out, r));
    if shape <= 0.0 {
        return ([0.0; 3], 0.0);
    }
    // The side coming towards us looks brighter and bluer
    let speed = (0.5 / (r - 1.0)).sqrt();
    let around = [-p[2] / r, 0.0, p[0] / r];
    let towards = -dot(around, v) / dot(v, v).sqrt();
    let shift = (1.0 - speed * speed).sqrt() / (1.0 - speed * towards);
    let hot = smooth(0.72, 1.32, shift);
    let orange = [1.0, 0.24, 0.03];
    let cream = [1.0, 0.76, 0.54];
    let blue = [0.66, 0.83, 1.0];
    let colour = if hot < 0.5 {
        lerp(orange, cream, hot * 2.0)
    } else {
        lerp(cream, blue, hot * 2.0 - 1.0)
    };
    let wave =
        (r * 5.3).sin() * 0.45 + (r * 13.7 + 1.0).sin() * 0.3 + (r * 23.0 + 2.0).sin() * 0.25;
    let rings = 1.0 + look.rings * wave;
    let light = shape * (DISK_IN / r).powf(1.5) * shift.powf(2.0) * rings.max(0.1) * look.bright;
    ([0, 1, 2].map(|i| colour[i] * light), shape * 0.8)
}

/// How far outside the rounded tile a point is, in pixels. Less than 0 is inside.
fn tile(x: f32, y: f32, size: f32) -> f32 {
    let (half, round) = (size / 2.0, size * 0.225);
    let q = [x, y].map(|c| ((c - half).abs() - half + round).max(0.0));
    (q[0] * q[0] + q[1] * q[1]).sqrt() - round
}

fn blur(from: &[V], size: usize, radius: f32) -> Vec<V> {
    let reach = (radius * 2.5).ceil() as i32;
    let weights: Vec<f32> = (-reach..=reach)
        .map(|i| (-(i * i) as f32 / (2.0 * radius * radius)).exp())
        .collect();
    let total: f32 = weights.iter().sum();
    let pass = |from: &[V], (dx, dy): (i32, i32)| -> Vec<V> {
        let n = size as i32;
        (0..n * n)
            .map(|at| {
                let mut sum = [0.0; 3];
                for (i, w) in (-reach..=reach).zip(&weights) {
                    let (x, y) = (at % n + i * dx, at / n + i * dy);
                    if (0..n).contains(&x) && (0..n).contains(&y) {
                        sum = add(sum, from[(y * n + x) as usize], w / total);
                    }
                }
                sum
            })
            .collect()
    };
    pass(&pass(from, (1, 0)), (0, 1))
}

fn draw(size: usize) -> Vec<u8> {
    let look = look(size);
    let full = size as f32;
    let n = look.samples;
    // The same tilt as the one in the launcher
    let (sin, cos) = 16_f32.to_radians().sin_cos();
    let mut light = vec![[0.0; 3]; size * size];
    let mut sky = vec![0.0; size * size];
    for at in 0..size * size {
        for i in 0..n * n {
            let sub = |k: usize| (k as f32 + 0.5) / n as f32;
            let x = ((at % size) as f32 + sub(i % n)) / full * 2.0 - 1.0;
            let y = 1.0 - ((at / size) as f32 + sub(i / n)) / full * 2.0;
            let (x, y) = (x * look.zoom, y * look.zoom);
            let (colour, clear) = trace(x * cos + y * sin, y * cos - x * sin, &look);
            let share = 1.0 / (n * n) as f32;
            light[at] = add(light[at], colour, share);
            sky[at] += clear * share;
        }
    }
    let stars: &[(f32, f32, f32)] = &[
        (0.17, 0.20, 1.0),
        (0.31, 0.11, 0.5),
        (0.83, 0.83, 0.8),
        (0.68, 0.90, 0.5),
        (0.11, 0.38, 0.4),
        (0.90, 0.68, 0.4),
        (0.52, 0.15, 0.35),
        (0.42, 0.88, 0.35),
    ];
    let near = blur(&light, size, (full * 0.012).max(0.35));
    let far = blur(&light, size, full * 0.075);
    let mut out = Vec::with_capacity(size * size * 4);
    for at in 0..size * size {
        let (x, y) = ((at % size) as f32 + 0.5, (at / size) as f32 + 0.5);
        let (u, v) = (x / full, y / full);
        // Space: nearly black, a little blue on the bright side and warm on the other
        let mut back = lerp(
            [0.010, 0.004, 0.005],
            [0.005, 0.008, 0.024],
            (u + 1.0 - v) / 2.0,
        );
        if look.stars {
            for (sx, sy, power) in stars {
                let d2 = ((u - sx).powi(2) + (v - sy).powi(2)) * full * full;
                let wide = (full * 0.0035).max(0.45);
                back = add(
                    back,
                    [0.8, 0.9, 1.0],
                    power * (-d2 / (2.0 * wide * wide)).exp(),
                );
            }
        }
        let mut c: V = std::array::from_fn(|i| back[i] * sky[at]);
        c = add(c, light[at], 0.85);
        // The glow stays out of the hole, which has to be the darkest thing here
        let glow = 0.12 + 0.88 * (sky[at] + light[at][0] * 4.0).min(1.0);
        c = add(c, near[at], 0.25 * glow);
        c = add(c, far[at], 0.12 * glow);
        // A thin lit edge, so the tile does not vanish on a dark taskbar
        let out_by = tile(x, y, full);
        let edge = (1.0 - (out_by + 0.75).abs() / 0.75_f32.max(full * 0.004)).clamp(0.0, 1.0);
        c = add(c, [0.045, 0.05, 0.07], edge * smooth(16.0, 48.0, full));
        for part in c {
            let part = 1.0 - (-part * 1.25).exp();
            let part = if part <= 0.003_130_8 {
                part * 12.92
            } else {
                1.055 * part.powf(1.0 / 2.4) - 0.055
            };
            out.push((part * 255.0).round() as u8);
        }
        out.push(((0.5 - out_by).clamp(0.0, 1.0) * 255.0).round() as u8);
    }
    out
}

fn png(rgba: &[u8], size: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, size as u32, size as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_compression(png::Compression::High);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(rgba).unwrap();
    writer.finish().unwrap();
    out
}

/// The older format inside .ico files. Some programs only read this one at small sizes.
fn bitmap(rgba: &[u8], size: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mask = size.div_ceil(32) * 4 * size;
    for value in [40, size as u32, size as u32 * 2, 1 | 32 << 16, 0] {
        out.extend(value.to_le_bytes());
    }
    out.extend(((size * size * 4 + mask) as u32).to_le_bytes());
    out.extend([0; 16]);
    for row in rgba.chunks(size * 4).rev() {
        for p in row.chunks(4) {
            out.extend([p[2], p[1], p[0], p[3]]);
        }
    }
    out.resize(out.len() + mask, 0);
    out
}

fn main() {
    let folder = PathBuf::from(std::env::args().nth(1).expect("say which folder to use"));
    fs::create_dir_all(&folder).unwrap();
    let drawn: Vec<Vec<u8>> = std::thread::scope(|s| {
        let jobs = SIZES.map(|size| s.spawn(move || draw(size)));
        jobs.into_iter().map(|job| job.join().unwrap()).collect()
    });
    let mut files = Vec::new();
    for (&size, rgba) in SIZES.iter().zip(&drawn) {
        let png = png(rgba, size);
        if [48, 256].contains(&size) || std::env::args().nth(2).is_some() {
            fs::write(folder.join(format!("{size}.png")), &png).unwrap();
        }
        files.push(if size >= 128 { png } else { bitmap(rgba, size) });
    }
    let mut ico = fs::File::create(folder.join("singularity.ico")).unwrap();
    let mut head = vec![0, 0, 1, 0, SIZES.len() as u8, 0];
    let mut start = 6 + 16 * SIZES.len();
    for (size, file) in SIZES.iter().zip(&files) {
        // 0 means 256
        head.extend([*size as u8, *size as u8, 0, 0, 1, 0, 32, 0]);
        head.extend((file.len() as u32).to_le_bytes());
        head.extend((start as u32).to_le_bytes());
        start += file.len();
    }
    ico.write_all(&head).unwrap();
    for file in files {
        ico.write_all(&file).unwrap();
    }
}
