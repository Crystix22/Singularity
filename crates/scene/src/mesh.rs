//! Shapes that float past: three broken islands and a small probe, all built from boxes.

use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pos: [f32; 3],
    normal: [f32; 3],
    /// Brightness, then glow. A glow of 2 is the probe's warning light.
    surface: [f32; 2],
}

pub const COUNT: usize = 4;
/// Index of the probe. Everything below it is an island.
pub const PROBE: usize = 3;

pub fn all() -> [Vec<Vertex>; COUNT] {
    [island(1.0), island(5.0), island(9.0), probe()]
}

fn add_box(out: &mut Vec<Vertex>, centre: [f32; 3], half: [f32; 3], surface: [f32; 2]) {
    const CORNERS: [[f32; 2]; 6] = [
        [-1.0, -1.0],
        [1.0, -1.0],
        [1.0, 1.0],
        [-1.0, -1.0],
        [1.0, 1.0],
        [-1.0, 1.0],
    ];
    for axis in 0..3 {
        let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
        for dir in [-1.0, 1.0] {
            let mut normal = [0.0; 3];
            normal[axis] = dir;
            for c in CORNERS {
                let mut pos = centre;
                pos[axis] += dir * half[axis];
                pos[u] += c[0] * half[u];
                pos[w] += c[1] * half[w];
                out.push(Vertex {
                    pos,
                    normal,
                    surface,
                });
            }
        }
    }
}

fn island(seed: f32) -> Vec<Vertex> {
    const SIZE: f32 = 0.14;
    let rand = |x: f32, z: f32| {
        let s = (x * 12.9 + z * 78.2 + seed * 37.7).sin() * 43758.5;
        s - s.floor()
    };
    let mut out = Vec::new();
    for ix in -5..=5 {
        for iz in -4..=4 {
            let (x, z) = (ix as f32, iz as f32);
            let height = 1.0 - (x * x / 26.0 + z * z / 17.0) + (rand(x, z) - 0.5) * 0.5;
            if height <= 0.0 {
                continue;
            }
            let top = i32::from(height > 0.55 && rand(z, x) > 0.72);
            let deep = (height * 6.0 * (0.5 + rand(x + 3.0, z))).round().max(1.0) as i32;
            for iy in -deep..=top {
                let y = iy as f32;
                let shade = if iy == top { 1.0 } else { 0.62 } + 0.14 * rand(x * 3.0 + y, z + y);
                let crystal = if iy < -1 && rand(x + y * 7.0, z * 3.0) > 0.975 {
                    1.0
                } else {
                    0.0
                };
                add_box(
                    &mut out,
                    [x * SIZE, y * SIZE, z * SIZE],
                    [SIZE * 0.5; 3],
                    [shade, crystal],
                );
            }
        }
    }
    out
}

fn probe() -> Vec<Vertex> {
    let mut out = Vec::new();
    add_box(&mut out, [0.0, 0.0, 0.0], [0.16, 0.1, 0.1], [0.9, 0.0]);
    add_box(&mut out, [0.52, 0.0, 0.0], [0.32, 0.012, 0.13], [0.5, 0.0]);
    add_box(&mut out, [-0.52, 0.0, 0.0], [0.32, 0.012, 0.13], [0.5, 0.0]);
    add_box(&mut out, [0.0, 0.2, 0.0], [0.012, 0.12, 0.012], [0.9, 0.0]);
    add_box(&mut out, [0.0, 0.33, 0.0], [0.03; 3], [0.2, 2.0]);
    add_box(&mut out, [0.0, 0.0, 0.16], [0.07, 0.07, 0.05], [1.0, 0.0]);
    out
}
