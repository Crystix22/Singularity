//! What is happening in the scene: the camera, random events and the fall into the hole.
//! Time only moves when [`Scene::update`] is called, so pausing the launcher pauses everything.

use crate::events::{Event, Events};
use crate::intro::Intro;
use crate::math::{Random, approach, ease, mix, seg};
use crate::renderer::{Frame, Uniforms};
use crate::star::{Gas, Star};

/// Core, side coming towards us, side going away, and fog.
type Colours = [[f32; 3]; 4];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Palette {
    #[default]
    Doppler,
    TheEnd,
    Ember,
    Eclipse,
}

impl Palette {
    fn colours(self) -> Colours {
        match self {
            Self::Doppler => [
                [1.0, 0.95, 0.88],
                [0.42, 0.70, 1.0],
                [1.0, 0.27, 0.07],
                [0.035, 0.055, 0.13],
            ],
            Self::TheEnd => [
                [1.0, 0.93, 1.0],
                [0.74, 0.50, 1.0],
                [0.58, 0.08, 0.66],
                [0.075, 0.03, 0.15],
            ],
            Self::Ember => [
                [1.0, 0.90, 0.72],
                [1.0, 0.60, 0.24],
                [0.86, 0.15, 0.03],
                [0.10, 0.035, 0.025],
            ],
            Self::Eclipse => [
                [1.0, 1.0, 1.0],
                [0.80, 0.84, 0.90],
                [0.42, 0.42, 0.46],
                [0.045, 0.048, 0.055],
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quality {
    /// Starts high and drops if the frame rate does.
    #[default]
    Auto,
    High,
    Medium,
    Low,
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub palette: Palette,
    pub quality: Quality,
    pub film: bool,
    pub soft_flashes: bool,
}

/// Where things are in the window, in points.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub size: [f32; 2],
    pub hole: [f32; 2],
    pub hole_radius: f32,
    pub pixels_per_point: f32,
    /// Darken the left side so words are readable there.
    pub words: bool,
    /// Darken the lower half, for pages with a grid there.
    pub grid: bool,
    /// Mouse position, from -0.5 to 0.5 in each direction.
    pub pointer: [f32; 2],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Camera {
    pub zoom: f32,
    pub elev: f32,
    pub roll: f32,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
}

/// The parts of the black hole that change over time.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hole {
    pub grow: f32,
    pub jet: f32,
    pub flare: f32,
    pub ignition: f32,
    pub ignition_angle: f32,
    pub window: f32,
    pub nebula: f32,
    pub dark: f32,
}

impl Default for Hole {
    fn default() -> Self {
        Self {
            grow: 1.0,
            jet: 0.0,
            flare: 0.0,
            ignition: 2.0,
            ignition_angle: 0.0,
            window: 0.0,
            nebula: 1.0,
            dark: 0.0,
        }
    }
}

struct Shot {
    zoom: f32,
    elev: f32,
    roll: f32,
    x: f32,
    y: f32,
}

/// Far enough round that only stars are left in view.
const AWAY_ANGLE: f32 = 1.2;
const AWAY_TIME: f32 = 4.0;
const BACK_TIME: f32 = 1.5;

const SHOT_TIME: f32 = 13.0;
#[rustfmt::skip]
const SHOTS: [Shot; 5] = [
    Shot { zoom: 1.7, elev: 0.09, roll: 0.10, x: 0.50, y: 0.50 },
    Shot { zoom: 0.95, elev: 0.95, roll: -0.35, x: 0.50, y: 0.50 },
    Shot { zoom: 3.3, elev: 0.20, roll: 0.42, x: 0.27, y: 0.60 },
    Shot { zoom: 0.62, elev: 0.33, roll: 0.18, x: 0.63, y: 0.42 },
    Shot { zoom: 2.1, elev: -0.17, roll: -0.30, x: 0.66, y: 0.50 },
];

pub struct Scene {
    pub options: Options,
    /// How far we have fallen in after pressing Play, from 0 to 1.
    pub fall: f32,
    /// White flash over everything, from 0 to 1.
    pub flash: f32,
    /// 1 while the mouse is over Play.
    pub hover: f32,
    /// Jumps to 1 for big moments, then fades. Drives the deep boom.
    pub boom: f32,
    pub(crate) clock: f32,
    pub(crate) random: Random,
    pub(crate) camera: Camera,
    pub(crate) hole: Hole,
    pub(crate) star: Option<Star>,
    pub(crate) turn: f32,
    gas: Gas,
    events: Events,
    intro: Option<Intro>,
    cinema: Option<f32>,
    /// Whether the camera should look away from the hole, and how far round it is, from 0 to 1.
    away: (bool, f32),
    pointer: [f32; 2],
    colours: Colours,
    hover_now: f32,
    chrome: f32,
    words: f32,
    grid: f32,
    scale: f32,
    pace: (f32, u32, u32),
}

impl Scene {
    pub fn new(seed: u64) -> Self {
        let mut random = Random::new(seed);
        Self {
            options: Options {
                palette: Palette::default(),
                quality: Quality::default(),
                film: true,
                soft_flashes: false,
            },
            fall: 0.0,
            flash: 0.0,
            hover: 0.0,
            boom: 0.0,
            clock: 0.0,
            camera: Camera {
                zoom: 1.0,
                elev: 0.27,
                roll: 0.3,
                x: 0.0,
                y: 0.0,
                radius: 100.0,
            },
            hole: Hole::default(),
            star: None,
            turn: 0.0,
            gas: Gas::new(&mut random),
            events: Events::default(),
            intro: None,
            cinema: None,
            away: (false, 0.0),
            pointer: [0.0; 2],
            colours: Palette::default().colours(),
            hover_now: 0.0,
            chrome: 0.0,
            words: 0.0,
            grid: 0.0,
            scale: 0.9,
            pace: (0.0, 0, 0),
            random,
        }
    }

    pub fn clock(&self) -> f32 {
        self.clock
    }

    /// Caption for the event that is happening, if any.
    pub fn caption(&self) -> Option<&'static str> {
        self.events.caption(self.clock)
    }

    pub fn play_intro(&mut self, short: bool) {
        self.star = None;
        self.events.clear(self.clock + 22.0);
        self.hole = Hole::default();
        self.cinema = None;
        self.intro = Some(Intro::new(short));
    }

    pub fn end_intro(&mut self) {
        self.intro = None;
        self.star = None;
        self.hole = Hole::default();
        self.fall = 0.0;
        self.flash = 0.0;
    }

    /// Seconds into the intro, or `None` when it is not playing.
    pub fn intro_time(&self) -> Option<f32> {
        self.intro.as_ref().map(Intro::time)
    }

    /// True while the title should be on screen.
    pub fn show_title(&self) -> bool {
        self.intro.as_ref().is_some_and(Intro::show_title)
    }

    /// True once the intro is far enough along for the menu to appear.
    pub fn show_menu(&self) -> bool {
        self.cinema.is_none()
            && !self.away.0
            && self.away.1 < 0.5
            && self.intro.as_ref().is_none_or(Intro::show_menu)
    }

    pub fn set_cinema(&mut self, on: bool) {
        self.cinema = on.then_some(self.clock);
    }

    /// Turns the camera away to empty stars, or back to the hole.
    pub fn look_away(&mut self, away: bool) {
        self.away.0 = away;
    }

    /// How far the camera has turned away, from 0 to 1.
    pub fn away(&self) -> f32 {
        self.away.1
    }

    pub fn cinema(&self) -> bool {
        self.cinema.is_some()
    }

    pub fn fire(&mut self, event: Event, layout: &Layout) {
        let star = &mut self.star;
        self.events
            .fire(event, self.clock, layout, &mut self.random, star);
    }

    /// Moves everything on by `dt` seconds.
    pub fn update(&mut self, dt: f32, layout: &Layout) {
        self.keep_pace(dt);
        self.clock += dt;
        self.turn += dt * 0.006;
        let step = if self.away.0 {
            dt / AWAY_TIME
        } else {
            -dt / BACK_TIME
        };
        self.away.1 = (self.away.1 + step).clamp(0.0, 1.0);
        for i in 0..2 {
            approach(&mut self.pointer[i], layout.pointer[i], 2.0, dt);
        }
        approach(&mut self.hover_now, self.hover, 6.0, dt);
        let chrome = if self.show_menu() { 1.0 } else { 0.0 };
        approach(&mut self.chrome, chrome, 2.0, dt);
        approach(
            &mut self.words,
            if layout.words { 1.0 } else { 0.0 },
            4.0,
            dt,
        );
        approach(&mut self.grid, if layout.grid { 1.0 } else { 0.0 }, 4.0, dt);
        let goal = self.options.palette.colours();
        for (now, goal) in self.colours.iter_mut().flatten().zip(goal.iter().flatten()) {
            approach(now, *goal, 3.0, dt);
        }

        if let Some(mut intro) = self.intro.take() {
            if intro.update(self, dt, layout) {
                self.end_intro();
            } else {
                self.intro = Some(intro);
            }
        } else {
            self.fly(dt, layout);
            if self.fall == 0.0 && self.away.1 == 0.0 {
                self.events
                    .maybe_fire(self.clock, layout, &mut self.random, &mut self.star);
            }
        }

        self.hole.flare *= (-dt * 0.8).exp();
        self.boom *= (-dt * 1.1).exp();
        if let Some(star) = &mut self.star {
            self.hole.flare = self.hole.flare.max(star.step(dt.min(0.034)));
            if star.finished() {
                self.star = None;
            }
        }
        self.hole.jet = self.events.step(dt);
        self.hole.flare = self.hole.flare.max(self.hole.jet * 0.3);
    }

    /// Everyday camera: a slow drift that follows the mouse, or a set of film shots.
    fn fly(&mut self, dt: f32, layout: &Layout) {
        let (t, [width, height]) = (self.clock, layout.size);
        let mut zoom = 1.0;
        let mut elev = 0.27 + (t * 0.11).sin() * 0.035 - self.pointer[1] * 0.07;
        let mut roll = 0.3 + (t * 0.073).sin() * 0.05 + self.pointer[0] * 0.05;
        let ([mut x, mut y], mut radius, mut turn_rate, mut move_rate) =
            (layout.hole, layout.hole_radius, 2.6, 6.0);
        if let Some(since) = self.cinema {
            let shot = &SHOTS[((t - since) / SHOT_TIME) as usize % SHOTS.len()];
            let k = (t - since) % SHOT_TIME / SHOT_TIME;
            zoom = shot.zoom * (1.0 + k * 0.16);
            elev = shot.elev + (k - 0.5) * 0.09;
            roll = shot.roll + (k - 0.5) * 0.12;
            (x, y, radius) = (width * shot.x, height * shot.y, height * 0.155);
            (turn_rate, move_rate) = (0.75, 0.9);
        }
        let c = &mut self.camera;
        for (now, goal, rate) in [
            (&mut c.zoom, zoom, turn_rate),
            (&mut c.elev, elev, turn_rate),
            (&mut c.roll, roll, turn_rate),
            (&mut c.x, x, move_rate),
            (&mut c.y, y, move_rate),
            (&mut c.radius, radius, move_rate),
        ] {
            approach(now, goal, rate, dt);
        }
    }

    /// Lowers the resolution if this computer cannot keep up.
    fn keep_pace(&mut self, dt: f32) {
        self.scale = match self.options.quality {
            Quality::High => 1.15,
            Quality::Medium => 0.8,
            Quality::Low => 0.5,
            Quality::Auto => self.scale.min(0.9),
        };
        let (time, frames, slow) = &mut self.pace;
        *time += dt;
        *frames += 1;
        if *time >= 1.0 {
            *slow = if (*frames as f32 / *time) < 42.0 {
                *slow + 1
            } else {
                0
            };
            if *slow > 2 && self.options.quality == Quality::Auto && self.scale > 0.5 {
                self.scale -= 0.15;
                *slow = 0;
            }
            (*time, *frames) = (0.0, 0);
        }
    }

    /// Describes this moment for the renderer.
    pub fn frame(&mut self, layout: &Layout) -> Frame {
        let [width, height] = layout.size;
        let ppp = layout.pixels_per_point;
        let scale = self.scale * ppp;
        let size = [width, height].map(|v| (v * scale).round().max(64.0));
        let (hole, camera, fall) = (self.hole, self.camera, self.fall);
        let far = width.hypot(height) / camera.radius;
        let shake = fall * fall * 3.0;
        let centre = [camera.x, camera.y].map(|v| (v + self.random.range(-shake, shake)) * scale);
        let radius = camera.radius * scale;
        let zoom = camera.zoom * (1.0 + fall * 0.3 + far * 1.15 * fall.powf(3.2));
        let inside = hole.window > 0.0;
        // The hole slides out along the tilt of the disk
        let yaw = ease(self.away.1) * AWAY_ANGLE;
        let slide = -yaw.tan() * 26.0 / 2.68 * radius * zoom;
        let roll = camera.roll + fall * fall * 1.5;
        let seen = [
            centre[0] + slide * roll.cos(),
            centre[1] - slide * roll.sin(),
        ];
        let calm = 1.0 - fall;

        let mut points = Vec::new();
        let mut rocks: [Vec<_>; crate::mesh::COUNT] = Default::default();
        if !inside {
            if let Some(star) = &self.star {
                star.points(&self.gas, &mut points);
            }
            self.events.points(&mut points);
            if hole.grow > 0.3 && fall < 0.6 {
                let fade = seg(hole.grow, 0.4, 0.9) * (1.0 - seg(fall, 0.35, 0.6));
                let size = (1.0 - self.grid) * (1.0 - ease(self.away.1));
                self.events
                    .rocks(&mut rocks, self.clock, &camera, fade, size);
            }
        }
        let [k0, k1, k2, k3] = self.colours.map(|[r, g, b]| [r, g, b, 1.0]);
        Frame {
            uniforms: Uniforms {
                size,
                centre,
                radius,
                zoom,
                elev: camera.elev,
                roll,
                time: self.clock % 5200.0,
                az: self.turn + self.pointer[0] * 0.05,
                mass: 1.0,
                grow: hole.grow,
                jet: hole.jet,
                flare: hole.flare,
                hover: self.hover_now,
                ign: hole.ignition,
                iga: hole.ignition_angle,
                win: hole.window,
                neb: hole.nebula,
                fall,
                left: self.words * self.chrome * calm,
                top: self.chrome * calm,
                low: self.grid * self.chrome,
                expo: 0.8 * (1.0 - hole.dark),
                flash: self.flash,
                film: if self.options.film { 1.0 } else { 0.0 },
                hr: if inside { 0.0 } else { radius * zoom / size[1] },
                blink: if self.clock % 1.6 < 0.12 { 1.0 } else { 0.0 },
                out_size: [width * ppp, height * ppp],
                yaw,
                seen,
                palette: [k0, k1, k2, k3],
                ..Default::default()
            },
            size: size.map(|v| v as u32),
            points,
            rocks,
            dust: !inside,
        }
    }

    pub(crate) fn flash_strength(&self) -> f32 {
        if self.options.soft_flashes { 0.2 } else { 0.55 }
    }

    /// Progress of the pretend or real download: falls in, then flashes white.
    pub fn dive(&mut self, progress: f32) {
        self.fall = progress.clamp(0.0, 1.0);
    }

    /// Smoothly mixes two camera settings, used by the intro.
    pub(crate) fn blend(a: f32, b: f32, t: f32, from: f32, to: f32) -> f32 {
        mix(a, b, ease(seg(t, from, to)))
    }
}
