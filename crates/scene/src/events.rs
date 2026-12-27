//! Things that happen now and again: rocks and a probe flying past, meteors, supernovas and jets.

use crate::math::{Random, Vec3, ease, seg};
use crate::mesh::{COUNT, PROBE};
use crate::renderer::{Point, Rock};
use crate::scene::{Camera, Layout};
use crate::star::Star;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Star,
    Rocks,
    Meteors,
    Supernova,
    Jets,
}

impl Event {
    pub const ALL: [Self; 5] = [
        Self::Star,
        Self::Rocks,
        Self::Meteors,
        Self::Supernova,
        Self::Jets,
    ];

    fn caption(self) -> &'static str {
        match self {
            Self::Star => "A star has strayed too close",
            Self::Rocks => "Debris passing",
            Self::Meteors => "Meteor shower",
            Self::Supernova => "Distant supernova",
            Self::Jets => "Relativistic jets firing",
        }
    }
}

/// Something crossing in front of the camera.
struct Flyer {
    shape: usize,
    depth: f32,
    x: f32,
    y: f32,
    speed: f32,
    end: f32,
    scale: f32,
    age: f32,
    angle: f32,
    spin: f32,
}

struct Meteor {
    age: f32,
    life: f32,
    pos: Vec3,
    vel: Vec3,
}

#[derive(Default)]
pub(crate) struct Events {
    flyers: Vec<Flyer>,
    meteors: Vec<Meteor>,
    supernovas: Vec<(f32, Vec3)>,
    jet: Option<f32>,
    next: Option<f32>,
    /// Shuffled list of what is coming, so nothing repeats too soon.
    bag: Vec<Event>,
    caption: Option<(Event, f32)>,
}

impl Events {
    pub fn clear(&mut self, next: f32) {
        *self = Self {
            next: Some(next),
            ..Default::default()
        };
    }

    pub fn caption(&self, clock: f32) -> Option<&'static str> {
        self.caption
            .filter(|(_, until)| clock < *until)
            .map(|(event, _)| event.caption())
    }

    pub fn maybe_fire(
        &mut self,
        clock: f32,
        layout: &Layout,
        random: &mut Random,
        star: &mut Option<Star>,
    ) {
        if clock < *self.next.get_or_insert(clock + 7.0) {
            return;
        }
        if self.bag.is_empty() {
            self.bag = vec![
                Event::Rocks,
                Event::Star,
                Event::Meteors,
                Event::Jets,
                Event::Rocks,
                Event::Supernova,
            ];
            for i in (1..self.bag.len()).rev() {
                self.bag.swap(i, random.below(i + 1));
            }
        }
        if let Some(event) = self.bag.pop() {
            self.fire(event, clock, layout, random, star);
        }
        self.next = Some(clock + random.range(13.0, 24.0));
    }

    pub fn fire(
        &mut self,
        event: Event,
        clock: f32,
        layout: &Layout,
        random: &mut Random,
        star: &mut Option<Star>,
    ) {
        match event {
            Event::Star if star.is_some() => return,
            Event::Jets if self.jet.is_some() => return,
            Event::Star => *star = Some(Star::new(random, false)),
            Event::Jets => self.jet = Some(0.0),
            Event::Rocks => self.rocks_or_probe(layout, random),
            Event::Meteors => {
                for _ in 0..9 {
                    let speed = random.range(0.8, 1.15);
                    self.meteors.push(Meteor {
                        age: -random.range(0.0, 4.5),
                        life: random.range(1.1, 1.7),
                        pos: [
                            random.range(-12.0, 16.0),
                            random.range(5.0, 11.0),
                            random.range(-16.0, -4.0),
                        ],
                        vel: [-11.0 * speed, -5.5 * speed, 1.0],
                    });
                }
            }
            Event::Supernova => {
                let side = if random.chance(0.3) { -1.0 } else { 1.0 };
                self.supernovas.push((
                    0.0,
                    [
                        random.range(5.0, 13.0) * side,
                        random.range(3.0, 8.0),
                        -18.0,
                    ],
                ));
            }
        }
        self.caption = Some((event, clock + if event == Event::Star { 22.0 } else { 7.0 }));
    }

    fn rocks_or_probe(&mut self, layout: &Layout, random: &mut Random) {
        let side = if random.chance(0.5) { -1.0 } else { 1.0 };
        let probe = random.chance(0.28);
        let count = if probe { 1 } else { 1 + random.below(3) };
        for i in 0..count {
            let i = i as f32;
            let depth = if probe {
                11.0
            } else {
                random.range(4.5, 9.0) + i * 1.6
            };
            let edge = depth * 0.42 * layout.size[0] / layout.size[1] + 2.6;
            self.flyers.push(Flyer {
                shape: if probe { PROBE } else { random.below(PROBE) },
                depth,
                x: -side * (edge + i * 1.8),
                y: random.range(-1.0, 1.0) * depth * 0.17,
                speed: side * if probe { 0.95 } else { random.range(1.1, 1.9) },
                end: edge + 9.0,
                scale: if probe {
                    0.9
                } else {
                    random.range(1.0, 1.7) / (1.0 + i * 0.55)
                },
                age: 0.0,
                angle: random.range(0.0, 6.0),
                spin: random.range(0.1, 0.3),
            });
        }
    }

    /// Moves everything on and returns how strong the jets are.
    pub fn step(&mut self, dt: f32) -> f32 {
        for f in &mut self.flyers {
            f.age += dt;
            f.x += f.speed * dt;
        }
        self.flyers.retain(|f| f.x.abs() < f.end);
        for m in &mut self.meteors {
            m.age += dt;
        }
        self.meteors.retain(|m| m.age < m.life);
        for (age, _) in &mut self.supernovas {
            *age += dt;
        }
        self.supernovas.retain(|(age, _)| *age < 7.0);
        self.jet = self.jet.map(|age| age + dt).filter(|age| *age < 8.6);
        self.jet.map_or(0.0, |age| {
            ease(seg(age, 0.0, 1.6)) * (1.0 - ease(seg(age, 5.5, 8.5)))
        })
    }

    pub fn points(&self, out: &mut Vec<Point>) {
        for m in self.meteors.iter().filter(|m| m.age > 0.0) {
            let bright = (std::f32::consts::PI * m.age / m.life).sin() * 1.1;
            for i in 0..70 {
                let (i, back) = (i as f32, m.age - i as f32 * 0.0065);
                out.push(Point {
                    pos: std::array::from_fn(|j| m.pos[j] + m.vel[j] * back),
                    size: 0.16 * (1.0 - i / 90.0),
                    tint: [0.8, 0.9, 1.0, bright * (1.0 - i / 70.0).powi(2)],
                });
            }
        }
        for &(age, pos) in &self.supernovas {
            let bright = (age * 5.0).min(1.0) * (-age * 0.75).exp();
            out.push(Point {
                pos,
                size: 1.0,
                tint: [1.0, 0.95, 0.9, 26.0 * bright],
            });
            out.push(Point {
                pos,
                size: 1.0 + age * 2.2,
                tint: [0.6, 0.75, 1.0, 0.8 * bright],
            });
            // Four thin spikes, like a bright star through a telescope
            for i in 1..46 {
                let q = i as f32 / 46.0;
                let far = i as f32 * 0.1 * (0.4 + bright);
                let tint = [0.75, 0.86, 1.0, 2.2 * bright * (1.0 - q).powi(2)];
                for [x, y] in [[far, 0.0], [-far, 0.0], [0.0, far * 0.7], [0.0, -far * 0.7]] {
                    out.push(Point {
                        pos: [pos[0] + x, pos[1] + y, pos[2]],
                        size: 0.2 * (1.1 - q),
                        tint,
                    });
                }
            }
        }
    }

    pub fn rocks(
        &self,
        out: &mut [Vec<Rock>; COUNT],
        clock: f32,
        camera: &Camera,
        fade: f32,
        size: f32,
    ) {
        // Small rocks that are always there, slowly circling
        for i in 0..7 {
            let n = i as f32;
            let distance = 12.5 + n * 1.5;
            let angle = n * 2.1 + 0.6 - clock * (0.02 + 0.013 * (i % 3) as f32);
            let height = (1.2 + n * 0.42) * if i % 2 == 1 { 1.0 } else { -1.0 };
            let scale = (0.2 + (i * 7 % 5) as f32 * 0.07) * size;
            if scale > 0.01 {
                let pos = [angle.cos() * distance, height, angle.sin() * distance];
                out[i % 3].push(rock(
                    clock * 0.05 + n * 2.1 + 0.6,
                    0.3 + clock * 0.03,
                    pos,
                    scale,
                    fade,
                ));
            }
        }
        // Flyers move across the screen, so their path is turned to match the camera
        let (rs, rc) = camera.roll.sin_cos();
        let (es, ec) = camera.elev.sin_cos();
        for f in &self.flyers {
            let (x, y) = (rc * f.x + rs * f.y, -rs * f.x + rc * f.y);
            let back = 26.0 - f.depth;
            let pos = [x, es * back + ec * y, ec * back - es * y];
            out[f.shape].push(rock(
                f.angle + f.age * f.spin,
                0.35 + f.age * f.spin * 0.6,
                pos,
                f.scale,
                fade,
            ));
        }
    }
}

fn rock(a: f32, b: f32, pos: Vec3, scale: f32, fade: f32) -> Rock {
    let ((s, c), (e, d)) = (a.sin_cos(), b.sin_cos());
    Rock {
        turn: [
            [c, s * e, -s * d, fade],
            [0.0, d, e, 0.0],
            [s, -c * e, c * d, 0.0],
        ],
        at: [pos[0], pos[1], pos[2], scale],
    }
}
