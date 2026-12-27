//! The launcher window: the scene, the Play button and the intro title.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CursorIcon, Event as Input, Id, Key, PointerButton, Pos2, Rect,
    Response, Sense, Ui, ViewportCommand, pos2, vec2,
};
use singularity_scene::{Event, Layout, Scene};

use crate::settings::Settings;
use crate::sound::Sound;
use crate::theme::{self, DIM, WHITE, icon};
use crate::{picture, window};

const BAR: f32 = 68.0;
const MARGIN: f32 = 34.0;
/// Seconds without input before the camera starts making its own film.
const IDLE: f32 = 45.0;
/// Seconds the preview dive takes. Later this will follow the real download.
const DIVE: f32 = 7.0;

pub struct App {
    scene: Scene,
    sound: Option<Sound>,
    settings: Settings,
    last: Instant,
    /// How visible the menu is, from 0 to 1.
    menu: f32,
    title: f32,
    bars: f32,
    /// Seconds since Play was pressed.
    play: Option<f32>,
    idle: f32,
    paused: bool,
    /// Windows can open us in the background, so only react to that once we have been in front.
    been_active: bool,
    background: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);
        picture::install(cc);
        let settings = cc
            .storage
            .and_then(|s| eframe::get_value(s, eframe::APP_KEY))
            .unwrap_or_default();
        Self::with(settings, Sound::new())
    }

    fn with(mut settings: Settings, sound: Option<Sound>) -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |t| t.as_millis() as u64);
        let mut scene = Scene::new(seed);
        let intro = settings.intro_to_play();
        if let Some(short) = intro {
            scene.play_intro(short);
            settings.seen_intro = true;
        }
        Self {
            scene,
            sound,
            settings,
            last: Instant::now(),
            menu: 0.0,
            title: 0.0,
            bars: if intro.is_some() { 1.0 } else { 0.0 },
            play: None,
            idle: 0.0,
            paused: false,
            been_active: false,
            background: false,
        }
    }

    fn layout(&self, ui: &Ui, all: Rect) -> Layout {
        let pointer = ui.input(|i| i.pointer.latest_pos()).map_or([0.0; 2], |p| {
            let from_centre = (p - all.center()) / all.size();
            [
                from_centre.x.clamp(-0.5, 0.5),
                from_centre.y.clamp(-0.5, 0.5),
            ]
        });
        Layout {
            size: [all.width(), all.height()],
            hole: [all.width() * 0.5, all.height() * 0.5],
            hole_radius: (all.height() * 0.1275).clamp(80.0, 120.0),
            pixels_per_point: ui.pixels_per_point(),
            words: false,
            grid: false,
            pointer,
        }
    }

    fn step(&mut self, dt: f32, layout: &Layout) {
        self.scene.options = self.settings.scene_options();
        if let Some(t) = &mut self.play {
            *t += dt;
            let bright = if self.settings.soft_flashes {
                0.55
            } else {
                1.0
            };
            let after = *t - DIVE;
            if after < 0.0 {
                self.scene.dive(*t / DIVE);
            } else if after < 1.2 {
                self.scene.flash = bright * (after / 0.9).min(1.0).powi(2);
            } else {
                self.scene.dive(0.0);
                self.scene.flash = bright * (1.0 - (after - 1.2) / 1.4).max(0.0).powi(2);
            }
            if after > 2.6 {
                self.play = None;
                self.scene.flash = 0.0;
            }
        }
        self.scene.update(dt, layout);
        self.idle += dt;
        if self.idle > IDLE
            && self.play.is_none()
            && self.scene.intro_time().is_none()
            && !self.scene.cinema()
        {
            self.scene.set_cinema(true);
        }
        let intro = self.scene.intro_time().is_some();
        let filming = self.scene.cinema() || (intro && !self.scene.show_menu());
        let ease = |now: &mut f32, on: bool, speed: f32| {
            *now += (f32::from(u8::from(on)) - *now) * (dt * speed).min(1.0)
        };
        ease(
            &mut self.menu,
            self.scene.show_menu() && self.play.is_none(),
            4.0,
        );
        ease(&mut self.title, self.scene.show_title(), 2.6);
        ease(&mut self.bars, filming, 3.0);
        if let Some(sound) = &self.sound {
            sound.set(
                self.settings.sound && !self.background,
                self.scene.fall,
                self.scene.boom,
            );
        }
    }

    /// Keys: 1 to 5 fire events, I and S replay the intro, C is cinematic view, P changes the colours, M mutes.
    fn keys(&mut self, ui: &Ui, layout: &Layout) {
        let (acted, moved, keys) = ui.input(|i| {
            let acted = i.events.iter().any(|e| {
                matches!(
                    e,
                    Input::Key { pressed: true, .. } | Input::PointerButton { pressed: true, .. }
                )
            });
            let keys: Vec<Key> = i
                .events
                .iter()
                .filter_map(|e| {
                    if let Input::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        ..
                    } = e
                    {
                        Some(*key)
                    } else {
                        None
                    }
                })
                .collect();
            (acted, i.pointer.delta().length() > 3.0, keys)
        });
        if acted || moved {
            self.idle = 0.0;
        }
        if self.scene.intro_time().is_some() {
            if keys
                .iter()
                .any(|k| matches!(k, Key::Escape | Key::Space | Key::Enter))
            {
                self.scene.end_intro();
            }
            return;
        }
        if self.scene.cinema() && (acted || moved) {
            self.scene.set_cinema(false);
            return;
        }
        for key in keys {
            match key {
                Key::Num1 => self.scene.fire(Event::Star, layout),
                Key::Num2 => self.scene.fire(Event::Rocks, layout),
                Key::Num3 => self.scene.fire(Event::Meteors, layout),
                Key::Num4 => self.scene.fire(Event::Supernova, layout),
                Key::Num5 => self.scene.fire(Event::Jets, layout),
                Key::I => self.scene.play_intro(false),
                Key::S => self.scene.play_intro(true),
                Key::C => self.scene.set_cinema(true),
                Key::P => self.settings.next_palette(),
                Key::M => self.settings.sound = !self.settings.sound,
                _ => {}
            }
        }
    }

    fn top_bar(&mut self, ui: &Ui, all: Rect) {
        let painter = ui.painter();
        let white = WHITE.gamma_multiply(self.menu);
        let y = all.top() + BAR / 2.0;
        theme::logo(
            painter,
            Rect::from_center_size(pos2(all.left() + MARGIN + 18.0, y), vec2(36.0, 36.0)),
            white,
        );
        theme::spaced_text(
            painter,
            pos2(all.left() + MARGIN + 48.0, y),
            Align2::LEFT_CENTER,
            "SINGULARITY",
            theme::title(13.0),
            2.6,
            white,
        );

        let maximised = window::is_maximised(ui.ctx());
        let sound = if self.settings.sound {
            icon::SOUND_ON
        } else {
            icon::SOUND_OFF
        };
        let grow = if maximised {
            icon::RESTORE
        } else {
            icon::MAXIMISE
        };
        let mut x = all.right() - MARGIN;
        let mut button = |icon: char, name: &str, gap: f32| {
            let response = self.icon_button(ui, pos2(x, y), icon, name);
            x -= 34.0 + gap;
            response.clicked()
        };
        let close = button(icon::CLOSE, "Close", 0.0);
        let resize = button(grow, if maximised { "Restore" } else { "Maximise" }, 0.0);
        let minimise = button(icon::MINIMISE, "Minimise", 14.0);
        let mute = button(sound, "Sound", 0.0);
        let cinema = button(icon::CINEMA, "Cinematic view", 0.0);
        if close {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
        if resize {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Maximized(!maximised));
        }
        if minimise {
            ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        if mute {
            self.settings.sound = !self.settings.sound;
        }
        if cinema {
            self.scene.set_cinema(true);
        }
    }

    fn icon_button(&self, ui: &Ui, centre: Pos2, icon: char, name: &str) -> Response {
        let rect = Rect::from_center_size(centre, vec2(34.0, 36.0));
        let response = ui
            .interact(rect, Id::unique(name), Sense::click())
            .on_hover_text(name)
            .on_hover_cursor(CursorIcon::PointingHand);
        let colour = if response.hovered() || response.has_focus() {
            WHITE
        } else {
            DIM
        };
        ui.painter().text(
            centre,
            Align2::CENTER_CENTER,
            icon,
            theme::icons(18.0),
            colour.gamma_multiply(self.menu),
        );
        response
    }

    fn play_button(&mut self, ui: &Ui, layout: &Layout) {
        let centre = ui.max_rect().min + vec2(layout.hole[0], layout.hole[1]);
        let r = layout.hole_radius;
        let button = ui.interact(
            Rect::from_center_size(centre, vec2(r, r) * 2.0),
            Id::unique("play"),
            Sense::click(),
        );
        let over = button.hovered()
            && ui
                .input(|i| i.pointer.latest_pos())
                .is_some_and(|p| p.distance(centre) < r);
        self.scene.hover = f32::from(u8::from(over));
        if over {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if button.clicked_by(PointerButton::Primary) && self.play.is_none() {
            self.play = Some(0.0);
        }
        let (big, small, alpha) = match self.play {
            Some(t) if t < DIVE => (format!("{}%", (t / DIVE * 100.0) as u32), "Preview", 1.0),
            Some(_) => return,
            None => ("PLAY".to_owned(), "Preview", self.menu),
        };
        let stretch = ui.ctx().animate_bool_with_time(
            Id::unique("play stretch"),
            over && self.play.is_none(),
            0.35,
        );
        let size = (r * 0.30).clamp(22.0, 34.0);
        let white = WHITE.gamma_multiply(alpha);
        theme::spaced_text(
            ui.painter(),
            centre - vec2(0.0, r * 0.22),
            Align2::CENTER_CENTER,
            &big,
            theme::title(size),
            size * (0.06 + 0.10 * stretch),
            white,
        );
        ui.painter().text(
            centre + vec2(0.0, r * 0.10),
            Align2::CENTER_CENTER,
            small,
            theme::body(14.0),
            Color32::from_rgb(0xC9, 0xCC, 0xD5).gamma_multiply(alpha),
        );
    }

    /// Black bars and the title for the intro and the cinematic view.
    fn film(&self, ui: &Ui, all: Rect) {
        let painter = ui.painter();
        let bar = all.height() * 0.11 * self.bars;
        if bar > 0.5 {
            painter.rect_filled(
                Rect::from_min_max(all.min, pos2(all.right(), all.top() + bar)),
                0.0,
                Color32::BLACK,
            );
            painter.rect_filled(
                Rect::from_min_max(pos2(all.left(), all.bottom() - bar), all.max),
                0.0,
                Color32::BLACK,
            );
        }
        if self.title > 0.01 {
            let size = (all.width() * 0.04).clamp(20.0, 54.0);
            let letters = "SINGULARITY";
            let gap = size * (1.32 + 0.5 * (1.0 - self.title));
            for (i, letter) in letters.chars().enumerate() {
                let from_middle = i as f32 - 5.0;
                // The middle letters arrive first
                let shown = (self.title * 1.9 - from_middle.abs() * 0.18).clamp(0.0, 1.0);
                let at = pos2(
                    all.center().x + from_middle * gap,
                    all.bottom() - all.height() * 0.20,
                );
                painter.text(
                    at,
                    Align2::CENTER_CENTER,
                    letter,
                    theme::title(size),
                    WHITE.gamma_multiply(shown),
                );
            }
        }
        if self.scene.intro_time().is_some_and(|t| t < 15.0) {
            painter.text(
                all.max - vec2(MARGIN, all.height() * 0.055),
                Align2::RIGHT_CENTER,
                "Click to skip",
                theme::body(14.0),
                DIM.gamma_multiply(self.bars),
            );
        }
    }

    fn footer(&self, ui: &Ui, all: Rect) {
        let y = all.bottom() - 23.0;
        let legal = "Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.";
        ui.painter().text(
            pos2(all.left() + MARGIN, y),
            Align2::LEFT_CENTER,
            legal,
            theme::body(13.0),
            Color32::from_rgb(0x8B, 0x8F, 0x9B).gamma_multiply(self.menu),
        );
        if let Some(caption) = self.scene.caption() {
            ui.painter().text(
                pos2(all.right() - MARGIN, y),
                Align2::RIGHT_CENTER,
                caption,
                theme::body(13.0),
                WHITE.gamma_multiply(self.menu),
            );
        }
    }
}

impl App {
    /// In the background the camera drifts off to empty stars, then everything stops until we are back:
    /// scene, timers and sound. When minimised, or during the intro or a dive, it stops straight away.
    fn check_pause(&mut self, ctx: &egui::Context) {
        let active = window::is_active(ctx);
        self.been_active |= active;
        self.background = !active && self.been_active;
        self.scene.look_away(self.background);
        let busy = self.scene.intro_time().is_some() || self.play.is_some();
        let settled = window::is_minimised(ctx) || busy || self.scene.away() >= 1.0;
        let paused = self.background && settled;
        if paused != self.paused {
            self.paused = paused;
            self.last = Instant::now();
            if let Some(sound) = &self.sound {
                sound.pause(paused);
            }
        }
        // Nothing to do while paused. Windows wakes us up when we come back to the front.
        if !paused {
            ctx.request_repaint_after(Duration::from_millis(11));
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        let all = ui.max_rect();
        let layout = self.layout(ui, all);
        // While paused the last picture stays up and nothing moves
        let mut frame = None;
        if !self.paused {
            let dt = self.last.elapsed().as_secs_f32().min(0.05);
            self.last = Instant::now();
            self.keys(ui, &layout);
            self.step(dt, &layout);
            frame = Some(self.scene.frame(&layout));
        }
        picture::show(ui.painter(), all, frame);

        self.film(ui, all);
        let on_edge = window::resize_edges(ui.ctx(), all);
        let intro = self.scene.intro_time().is_some();
        if intro && !on_edge && ui.input(|i| i.pointer.primary_clicked()) {
            self.scene.end_intro();
        }
        if !on_edge {
            window::title_bar(ui, BAR);
        }
        if self.menu > 0.01 && !intro {
            self.top_bar(ui, all);
            self.footer(ui, all);
        }
        if self.play.is_some() || (self.menu > 0.5 && !intro) {
            self.play_button(ui, &layout);
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.check_pause(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.settings);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 1.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::IntroMode;
    use eframe::egui::{Context, Modifiers, RawInput, ViewportId};

    const PLAY: Pos2 = pos2(640.0, 400.0);

    /// The launcher without a real window, driven by a pretend mouse and keyboard.
    struct Tester {
        ctx: Context,
        app: App,
        time: f64,
        focused: bool,
        minimised: bool,
    }

    impl Tester {
        fn new(intro: IntroMode) -> Self {
            let ctx = Context::default();
            theme::install(&ctx);
            let mut settings = Settings::default();
            settings.intro = intro;
            Self {
                ctx,
                app: App::with(settings, None),
                time: 0.0,
                focused: true,
                minimised: false,
            }
        }

        fn frame(&mut self, events: Vec<Input>) {
            self.time += 0.05;
            // Pretend a whole frame has gone by
            self.app.last = Instant::now()
                .checked_sub(Duration::from_millis(50))
                .unwrap();
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0))),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let window = input.viewports.entry(ViewportId::ROOT).or_default();
            window.focused = Some(self.focused);
            window.minimized = Some(self.minimised);
            let mut output = self.ctx.run_ui(input, |ui| {
                self.app.check_pause(ui.ctx());
                self.app.show(ui);
            });
            // There is no screen to draw to
            output.textures_delta.clear();
        }

        fn wait(&mut self, seconds: f32) {
            for _ in 0..(seconds / 0.05) as usize {
                self.frame(vec![]);
            }
        }

        fn click(&mut self, pos: Pos2) {
            let button = |pressed| Input::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            self.frame(vec![Input::PointerMoved(pos)]);
            self.frame(vec![button(true)]);
            self.frame(vec![button(false)]);
        }
    }

    #[test]
    fn pressing_play_dives_in_and_comes_back_to_the_menu() {
        let mut t = Tester::new(IntroMode::Off);
        t.wait(2.0);
        t.click(PLAY);
        assert!(t.app.play.is_some(), "Play did nothing");
        t.wait(5.0);
        assert!(t.app.scene.fall > 0.5, "only fell to {}", t.app.scene.fall);
        t.wait(6.0);
        assert!(t.app.play.is_none());
        assert_eq!((t.app.scene.fall, t.app.scene.flash), (0.0, 0.0));
    }

    #[test]
    fn in_the_background_it_looks_away_then_stops_and_comes_back() {
        let mut t = Tester::new(IntroMode::Off);
        t.wait(2.0);
        t.focused = false;
        t.wait(2.0);
        assert!(!t.app.paused, "it should still be turning away");
        t.wait(3.0);
        assert!(t.app.paused && t.app.scene.away() == 1.0 && t.app.menu < 0.01);
        let clock = t.app.scene.clock();
        t.wait(20.0);
        assert_eq!(t.app.scene.clock(), clock, "the scene kept moving");

        // The click that brings it back must not press the hidden Play button
        t.focused = true;
        t.click(PLAY);
        assert!(!t.app.paused && t.app.play.is_none());
        t.wait(3.0);
        assert_eq!(t.app.scene.away(), 0.0);
        t.click(PLAY);
        assert!(t.app.play.is_some(), "Play did not work after coming back");
    }

    #[test]
    fn minimising_stops_everything_at_once() {
        let mut t = Tester::new(IntroMode::Off);
        t.wait(2.0);
        (t.focused, t.minimised) = (false, true);
        t.frame(vec![]);
        let clock = t.app.scene.clock();
        t.wait(5.0);
        assert!(t.app.paused);
        assert_eq!(t.app.scene.clock(), clock);
    }

    #[test]
    fn the_intro_waits_for_you() {
        let mut t = Tester::new(IntroMode::AlwaysFull);
        t.wait(3.0);
        t.focused = false;
        t.frame(vec![]);
        let intro = t.app.scene.intro_time();
        t.wait(20.0);
        assert_eq!(t.app.scene.intro_time(), intro);
        t.focused = true;
        t.wait(1.0);
        let moved = t.app.scene.intro_time().unwrap() - intro.unwrap();
        assert!((0.8..1.2).contains(&moved), "jumped ahead by {moved}s");
    }

    #[test]
    fn opening_behind_another_window_does_not_leave_it_blank() {
        let mut t = Tester::new(IntroMode::Off);
        t.focused = false;
        t.wait(1.0);
        assert!(!t.app.paused && t.app.scene.clock() > 0.0);
    }

    #[test]
    fn the_buttons_along_the_top_work() {
        let mut t = Tester::new(IntroMode::Off);
        t.wait(2.0);
        let sound = t.app.settings.sound;
        t.click(pos2(1130.0, 34.0));
        assert_ne!(t.app.settings.sound, sound, "the sound button did nothing");
        t.click(pos2(1096.0, 34.0));
        assert!(t.app.scene.cinema(), "the cinematic button did nothing");
    }

    #[test]
    fn a_click_skips_the_intro_without_pressing_play() {
        let mut t = Tester::new(IntroMode::AlwaysFull);
        t.wait(1.0);
        assert!(t.app.scene.intro_time().is_some());
        t.click(PLAY);
        assert!(t.app.scene.intro_time().is_none(), "the intro did not skip");
        assert!(t.app.play.is_none(), "skipping also pressed Play");
    }

    #[test]
    fn it_films_itself_when_left_alone_and_stops_when_you_come_back() {
        let mut t = Tester::new(IntroMode::Off);
        t.wait(IDLE + 1.0);
        assert!(t.app.scene.cinema());
        t.click(PLAY);
        assert!(!t.app.scene.cinema());
        assert!(t.app.play.is_none(), "waking it up also pressed Play");
    }
}
