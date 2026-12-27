//! A star that strays too close. Its real path around the hole is worked out once,
//! then its gas is stretched along that path into a long ribbon.

use crate::math::{Random, Vec3, cross, dot, ease, length, mix, seg};
use crate::renderer::Point;

const GRAVITY: f32 = 30.0;
const STEPS: usize = 2400;
const STEP: f32 = 0.015;
/// Closer than this the star starts to come apart.
const TEARS_AT: f32 = 13.0;

/// Where each bit of gas sits inside the star, and how far ahead or behind it ends up.
#[derive(Clone, Debug)]
pub struct Gas(Vec<[f32; 4]>);

impl Gas {
    pub fn new(random: &mut Random) -> Self {
        let one = |_| {
            let (angle, up) = (
                random.range(0.0, std::f32::consts::TAU),
                random.range(-1.0, 1.0),
            );
            let out = random.unit().cbrt() * 0.6;
            let flat = (1.0 - up * up).sqrt() * out;
            [
                flat * angle.cos(),
                up * out,
                flat * angle.sin(),
                random.unit() + random.unit() - 1.0,
            ]
        };
        Self((0..5600).map(one).collect())
    }
}

#[derive(Clone, Debug)]
pub struct Star {
    path: Vec<Vec3>,
    colour: Vec3,
    /// Time along the path.
    t: f32,
    age: f32,
    torn_at: f32,
    end: f32,
    spread: f32,
    /// In the intro everything happens faster and closer to the camera.
    film: bool,
    /// How much of the gas has been swallowed by the lit disk.
    pub gone: f32,
}

impl Star {
    pub fn new(random: &mut Random, film: bool) -> Self {
        let right = film || random.chance(0.5);
        let angle = match (film, right) {
            (true, _) => -0.62,
            (_, true) => random.range(-1.0, -0.45),
            _ => std::f32::consts::PI + random.range(0.45, 1.0),
        };
        let closest = if film { 7.0 } else { random.range(7.2, 8.2) };
        let tilt: f32 = if film { 0.62 } else { random.range(0.7, 0.95) };

        // A tilted orbit, so the ribbon crosses dark space above the disk
        let start = 21.0;
        let flat = [angle.cos(), 0.0, angle.sin()];
        let l = 1.0f32.hypot(tilt);
        let normal = [flat[0] * tilt / l, -1.0 / l, flat[2] * tilt / l];
        let lean = dot(normal, flat);
        let raw: Vec3 = std::array::from_fn(|i| flat[i] - normal[i] * lean);
        let out = raw.map(|c| c / length(raw));
        let along = cross(normal, out);
        let speed = (2.0 * GRAVITY / start).sqrt() * 0.98;
        let sideways = (2.0 * GRAVITY * closest).sqrt() / start;
        let inwards = -(speed * speed - sideways * sideways).sqrt();

        let mut pos = out.map(|c| c * start);
        let mut vel: Vec3 = std::array::from_fn(|i| out[i] * inwards + along[i] * sideways);
        let mut path = Vec::with_capacity(STEPS);
        let (mut torn_at, mut past) = (None, 0.0);
        for i in 0..STEPS {
            path.push(pos);
            let r = length(pos);
            if r < TEARS_AT && torn_at.is_none() {
                torn_at = Some(i as f32 * STEP);
            }
            if r < 1.6 {
                break;
            }
            let pull = -GRAVITY / (r * r * r);
            let outwards = dot(pos, vel) / r;
            // After its closest point the gas slows down, settles into the disk and spirals in
            if outwards > 0.0 || past > 0.0 {
                past += STEP;
            }
            let (drag, settle, brake) = if past > 0.0 {
                (0.05 + 0.012 * past, (past * 0.12).min(1.0), 0.9)
            } else {
                (0.0, 0.0, 0.0)
            };
            for j in 0..3 {
                vel[j] += (pos[j] * pull - vel[j] * drag - pos[j] / r * outwards * brake) * STEP;
            }
            vel[1] -= (vel[1] * 0.5 + pos[1] * 0.12) * settle * STEP;
            for j in 0..3 {
                pos[j] += vel[j] * STEP;
            }
        }
        let torn_at = torn_at.unwrap_or(0.0);
        Self {
            end: (path.len() - 1) as f32 * STEP,
            path,
            colour: if right {
                [1.0, 0.56, 0.2]
            } else {
                [0.36, 0.68, 1.0]
            },
            t: if film {
                (torn_at - 1.9 * 1.55).max(0.0)
            } else {
                0.0
            },
            age: 0.0,
            torn_at,
            spread: 0.0,
            film,
            gone: 0.0,
        }
    }

    fn at(&self, t: f32) -> Vec3 {
        let x = t.clamp(0.0, self.end) / STEP;
        let i = (x as usize).min(self.path.len() - 2);
        let f = x - i as f32;
        std::array::from_fn(|j| mix(self.path[i][j], self.path[i + 1][j], f))
    }

    /// Time since it started to come apart.
    fn torn(&self) -> f32 {
        (self.t - self.torn_at) * if self.film { 2.3 } else { 1.0 }
    }

    /// Returns how much the disk should flare up from the gas falling in.
    pub fn step(&mut self, dt: f32) -> f32 {
        self.age += dt;
        self.t += dt * if self.film { 1.55 } else { 1.0 };
        let torn = self.torn();
        self.spread = 7.5 * ease(seg(torn, 0.0, 12.0));
        0.5 * seg(torn, 6.0, 9.0) * (1.0 - seg(torn, 13.0, 20.0))
    }

    pub fn finished(&self) -> bool {
        self.t > self.end + 4.5
    }

    /// The angle around the disk where the front of the gas is landing.
    pub fn landing_angle(&self) -> f32 {
        let p = self.at(self.t + self.spread * 0.35);
        p[2].atan2(p[0])
    }

    pub fn points(&self, gas: &Gas, out: &mut Vec<Point>) {
        let c = self.colour;
        let burst = seg(self.torn(), 0.0, 4.5);
        let whole = (1.0 - burst) * seg(self.age, 0.0, 1.2);
        if whole > 0.0 {
            let pos = self.at(self.t);
            out.push(Point {
                pos,
                size: 3.0,
                tint: [c[0], c[1], c[2], 1.5 * whole],
            });
            let hot = c.map(|v| v * 0.6 + 0.4);
            out.push(Point {
                pos,
                size: 1.05,
                tint: [hot[0], hot[1], hot[2], 11.0 * whole],
            });
        }
        let (wide, tall) = (1.0 + self.spread * 0.10, 1.0 + self.spread * 0.02);
        let (haze, spark) = if self.film { (0.42, 0.3) } else { (1.0, 1.0) };
        for (i, g) in gas.0.iter().enumerate() {
            let q = g[3];
            let t = self.t + q * self.spread;
            if t < 0.0 || t >= self.end {
                continue;
            }
            let p = self.at(t);
            let r = length(p);
            // Uneven lumps, thinner towards both ends
            let lump = 0.5 + 0.5 * (q * 17.0 + self.torn_at).sin() * (q * 7.3 + 1.0).sin();
            let thin = (1.0 - 0.8 * q.abs() * burst)
                * (1.0 - burst * 0.62 * (1.0 - lump))
                * (r / 6.0).min(1.0);
            let heat = seg(9.5 - r, 0.0, 6.0) * 0.7;
            let is_haze = i % 5 != 0;
            let bright = if is_haze {
                (0.05 + 0.19 * burst) * haze
            } else {
                (0.12 + 0.9 * burst) * spark
            };
            let fade = (1.0 - 0.75 * q.abs())
                * (1.0 - self.gone)
                * (0.55 + 0.7 * lump)
                * seg(self.end - t, 0.0, 1.5);
            let size = match (is_haze, self.film) {
                (true, true) => 0.42 + 0.5 * burst,
                (true, false) => 0.42,
                _ => 0.07,
            };
            out.push(Point {
                pos: [
                    p[0] + g[0] * wide * thin,
                    p[1] + g[1] * tall * thin,
                    p[2] + g[2] * wide * thin,
                ],
                size,
                tint: [
                    mix(c[0], 1.0, heat),
                    mix(c[1], 0.9, heat),
                    mix(c[2], 0.8, heat),
                    bright * fade,
                ],
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_star_gets_torn_apart_and_falls_in_or_runs_out() {
        for seed in 1..60 {
            let star = Star::new(&mut Random::new(seed), seed % 5 == 0);
            assert!(star.torn_at > 0.0, "seed {seed} never came close");
            assert!(star.end > star.torn_at);
            assert!(
                star.path
                    .iter()
                    .flatten()
                    .all(|c| c.is_finite() && c.abs() < 40.0),
                "seed {seed} flew off"
            );
        }
    }

    #[test]
    fn a_star_event_always_ends() {
        let mut star = Star::new(&mut Random::new(3), false);
        let mut time = 0.0;
        while !star.finished() {
            star.step(0.02);
            time += 0.02;
            assert!(time < 60.0);
        }
    }
}
