//! The intro film, about 16 seconds:
//! 1. stars bend around something dark, 2. a star is torn apart, 3. its gas sets the disk alight,
//! 4. the camera dives in, 5. it bursts out again and the title appears.
//!
//! The short version is only the last part.

use crate::math::{ease, mix, seg};
use crate::scene::{Hole, Layout, Scene};
use crate::star::Star;

const IGNITION: f32 = 6.2;
const BLACK: f32 = 10.4;
const ESCAPE: f32 = 12.0;
const END: f32 = 15.8;

pub(crate) struct Intro {
    t: f32,
    short: bool,
    ignited: bool,
}

impl Intro {
    pub fn new(short: bool) -> Self {
        Self {
            t: if short { ESCAPE } else { 0.0 },
            short,
            ignited: false,
        }
    }

    pub fn time(&self) -> f32 {
        self.t
    }

    pub fn show_title(&self) -> bool {
        self.t > 12.7 && self.t < 14.4
    }

    pub fn show_menu(&self) -> bool {
        self.t > END - 0.8
    }

    /// Returns true when the film is over.
    pub fn update(&mut self, scene: &mut Scene, dt: f32, layout: &Layout) -> bool {
        self.t += dt;
        scene.flash = 0.0;
        scene.hole.window = 0.0;
        if self.t < BLACK {
            self.star_and_dive(scene, dt, layout);
        } else if self.t < ESCAPE {
            self.looking_out(scene, layout);
        } else {
            self.pull_back(scene, layout);
        }
        self.t > END
    }

    fn star_and_dive(&mut self, scene: &mut Scene, dt: f32, layout: &Layout) {
        let (t, [width, height]) = (self.t, layout.size);
        scene.turn += dt * 0.13 * (1.0 - 0.8 * seg(t, 4.5, 7.0));
        scene.hole.nebula = mix(1.9, 1.0, seg(t, 5.6, 7.4));
        scene.hole.dark = 1.0 - ease(seg(t, 0.2, 1.8));
        let camera = &mut scene.camera;
        camera.zoom = Scene::blend(0.80, 1.12, t, 0.5, 6.4);
        camera.elev = Scene::blend(0.07, 0.36, t, 1.8, 6.6);
        camera.roll = Scene::blend(-0.30, 0.22, t, 0.0, 8.4);
        camera.x = width * Scene::blend(0.56, 0.5, t, 2.0, 6.5);
        camera.y = height * 0.5;
        camera.radius = height * 0.15;
        if scene.star.is_none() && (1.5..3.0).contains(&t) {
            scene.star = Some(Star::new(&mut scene.random, true));
        }

        let lit = t - IGNITION;
        if lit < 0.0 {
            scene.hole.grow = 0.0;
            scene.hole.ignition = 0.0;
        } else {
            if !self.ignited {
                self.ignited = true;
                scene.boom = 1.0;
                if let Some(star) = &scene.star {
                    scene.hole.ignition_angle = star.landing_angle();
                }
            }
            if let Some(star) = &mut scene.star {
                star.gone = ease(seg(lit, 0.35, 1.7));
            }
            scene.hole.grow = mix(0.34, 1.0, 1.0 - (1.0 - seg(lit, 0.0, 2.0)).powi(3));
            scene.hole.ignition = if lit > 1.75 {
                2.0
            } else {
                1.4 * seg(lit, 0.0, 1.75).powf(0.9)
            };
            scene.hole.flare = scene.hole.flare.max(0.55 * (-lit * 1.3).exp());
            let shake = 7.0 * (-lit * 2.2).exp();
            scene.camera.x += scene.random.range(-shake, shake);
            scene.camera.y += scene.random.range(-shake, shake);
        }
        scene.fall = seg(t, 8.1, 10.1).powf(1.15);
        if t > 9.95 {
            scene.hole.dark = seg(t, 9.95, 10.15);
        }
    }

    fn looking_out(&mut self, scene: &mut Scene, layout: &Layout) {
        let (t, [width, height]) = (self.t, layout.size);
        let k = seg(t, 10.7, ESCAPE);
        let radius = height * 0.15;
        scene.star = None;
        scene.fall = 0.0;
        let camera = &mut scene.camera;
        (camera.zoom, camera.elev, camera.roll) = (1.0, 0.2, 0.2 + k * 0.5);
        (camera.x, camera.y, camera.radius) = (width / 2.0, height / 2.0, radius);
        scene.hole = Hole {
            nebula: 1.9,
            dark: if t < 10.7 { 1.0 } else { 0.0 },
            window: 0.02 + 0.16 * k + width.hypot(height) / radius * 0.75 * k.powf(4.2),
            ..Default::default()
        };
        if t > 11.8 {
            scene.flash = scene.flash_strength() * seg(t, 11.8, ESCAPE);
            scene.boom = scene.boom.max(0.7);
        }
    }

    fn pull_back(&mut self, scene: &mut Scene, layout: &Layout) {
        let (t, [width, height]) = (self.t, layout.size);
        let k = seg(t, ESCAPE, 14.8);
        let settle = ease(seg(t, 14.1, 15.7));
        scene.hole.grow = 1.0;
        scene.hole.ignition = 2.0;
        scene.hole.nebula = mix(1.6, 1.0, k);
        if self.short {
            scene.hole.dark = 1.0 - seg(t, ESCAPE, 12.5);
        } else {
            scene.hole.dark = 0.0;
            scene.flash = scene.flash_strength() * (1.0 - seg(t, ESCAPE, 12.6)).powi(2);
        }
        scene.fall = 0.66 * (1.0 - k).powf(2.4);
        let camera = &mut scene.camera;
        camera.zoom = mix(1.25, 1.0, settle);
        camera.elev = mix(0.12, 0.27, ease(k));
        camera.roll = mix(-0.55, 0.3, ease(k));
        camera.radius = mix(height * 0.15, layout.hole_radius, settle);
        camera.x = mix(width / 2.0, layout.hole[0], settle);
        camera.y = mix(height * 0.47, layout.hole[1], settle);
    }
}
