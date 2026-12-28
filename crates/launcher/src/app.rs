//! The launcher window: the scene, the bar along the top, the Play button and the intro title.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Area, Color32, CursorIcon, Event as Input, Id, Key, Mesh, Order, PointerButton,
    Popup, Pos2, Rect, Response, Role, Sense, Ui, UiBuilder, ViewportCommand, WidgetInfo,
    emath::TSTransform, pos2, vec2,
};
use singularity_engine::{Install, Order as Wanted};
use singularity_scene::{Event, Layout, Scene};

use crate::data::{Data, version};
use crate::pages::feedback::Feedback;
use crate::pages::home::Home;
use crate::pages::sign_in::SignIn;
use crate::pages::{Action, Page, notifications, settings as settings_page};
use crate::play::{Outcome, Play, SWALLOW};
use crate::settings::Settings;
use crate::sound::Sound;
use crate::theme::{self, DIM, WHITE, icon};
use crate::{picture, window};

const BAR: f32 = 68.0;
const MARGIN: f32 = 34.0;
const FOOTER: f32 = 46.0;
/// Where the launcher keeps [`Data`].
const DATA_KEY: &str = "data";
/// Seconds without input before the camera starts making its own film.
const IDLE: f32 = 45.0;

/// Windows we ask Windows to open, once the frame is drawn.
enum Browse {
    ForLog,
    ForFolder,
    Show(PathBuf),
}

pub struct App {
    scene: Scene,
    sound: Option<Sound>,
    settings: Settings,
    data: Data,
    page: Page,
    /// Seconds since the page changed, to ease it in.
    page_age: f32,
    home: Home,
    feedback: Feedback,
    settings_tab: settings_page::Tab,
    sign_in: SignIn,
    /// A short message at the bottom, and how long it has left.
    say: Option<(String, f32)>,
    browse: Option<Browse>,
    last: Instant,
    /// How visible the menu is, from 0 to 1.
    menu: f32,
    title: f32,
    bars: f32,
    play: Option<Play>,
    /// Starts a download. Tests put a pretend one here.
    install: Box<dyn Fn(Wanted) -> Install>,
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
        let data = cc
            .storage
            .and_then(|s| eframe::get_value(s, DATA_KEY))
            .unwrap_or_default();
        Self::with(settings, data, Sound::new())
    }

    fn with(mut settings: Settings, mut data: Data, sound: Option<Sound>) -> Self {
        data.prepare(&version());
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
            data,
            page: Page::Home,
            page_age: 0.0,
            home: Home::default(),
            feedback: Feedback::default(),
            settings_tab: Default::default(),
            sign_in: SignIn::default(),
            say: None,
            browse: None,
            last: Instant::now(),
            menu: 0.0,
            title: 0.0,
            bars: if intro.is_some() { 1.0 } else { 0.0 },
            play: None,
            install: Box::new(singularity_engine::start),
            idle: 0.0,
            paused: false,
            been_active: false,
            background: false,
        }
    }

    fn on_home(&self) -> bool {
        self.page == Page::Home && self.data.account.is_some()
    }

    fn open(&mut self, page: Page) {
        if page != self.page {
            self.page = page;
            self.page_age = 0.0;
        }
    }

    /// The part of the window a page can use. The black hole gets the rest.
    fn page_rect(&self, all: Rect) -> Rect {
        let width = if self.on_home() {
            home_width(all)
        } else if self.data.account.is_none() {
            (all.width() * 0.4).clamp(340.0, 420.0)
        } else {
            (all.width() * 0.52).clamp(560.0, 680.0)
        };
        Rect::from_min_max(
            pos2(all.left() + MARGIN, all.top() + BAR + 14.0),
            pos2(all.left() + MARGIN + width, all.bottom() - FOOTER),
        )
    }

    fn layout(&self, ui: &Ui, all: Rect) -> Layout {
        let pointer = ui.input(|i| i.pointer.latest_pos()).map_or([0.0; 2], |p| {
            let from_centre = (p - all.center()) / all.size();
            [
                from_centre.x.clamp(-0.5, 0.5),
                from_centre.y.clamp(-0.5, 0.5),
            ]
        });
        // The hole sits in the middle of whatever the page leaves free
        let left = self.page_rect(all).right() - all.left() + 20.0;
        let radius = (all.height() * 0.1275).clamp(80.0, 120.0);
        let (x, radius) = if self.on_home() {
            ((left + all.width() - MARGIN) / 2.0, radius)
        } else {
            ((left + all.width()) / 2.0 + 20.0, radius * 0.85)
        };
        Layout {
            size: [all.width(), all.height()],
            hole: [x, (BAR + all.height() - FOOTER) / 2.0],
            hole_radius: radius,
            pixels_per_point: ui.pixels_per_point(),
            words: true,
            grid: false,
            pointer,
        }
    }

    fn step(&mut self, dt: f32, layout: &Layout) {
        self.scene.options = self.settings.scene_options();
        if let Some(play) = &mut self.play {
            let outcome = play.step(dt);
            let (fall, flash) = play.picture();
            let bright = if self.settings.soft_flashes {
                0.55
            } else {
                1.0
            };
            self.scene.dive(fall);
            self.scene.flash = bright * flash;
            if let Some(outcome) = outcome {
                self.play = None;
                self.page_age = 0.0;
                self.finish(outcome);
            }
        }
        self.scene.update(dt, layout);
        self.idle += dt;
        self.page_age += dt;
        if let Some((_, left)) = &mut self.say {
            *left -= dt;
            if *left <= 0.0 {
                self.say = None;
            }
        }
        if self.idle > IDLE
            && self.on_home()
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
            let on = self.settings.sound && !self.background;
            sound.set(
                if on { self.settings.volume } else { 0.0 },
                self.scene.fall,
                self.scene.boom,
            );
        }
    }

    /// Downloads whatever the current profile still needs. `repair` reads every file to be sure.
    fn start(&mut self, repair: bool) {
        let profile = self.data.profile();
        let install = (self.install)(Wanted {
            root: self.settings.game_folder(),
            minecraft: profile.version.clone(),
            setup: profile.setup(),
            profile: profile.folder.clone(),
            full_check: repair,
        });
        self.say = None;
        self.play = Some(Play::new(install, repair));
    }

    fn finish(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::Ready(game) => self.tell(&format!(
                "Minecraft {} is ready. It can start once Microsoft approves our sign-in.",
                game.minecraft()
            )),
            Outcome::Repaired(0) => self.tell("Every file is fine."),
            Outcome::Repaired(1) => self.tell("Repaired 1 file. Everything else is fine."),
            Outcome::Repaired(n) => {
                self.tell(&format!("Repaired {n} files. Everything else is fine."));
            }
            Outcome::Cancelled => self.tell("Cancelled. Press Play to carry on from here."),
            Outcome::Failed(error) => {
                let words = error.to_string();
                self.data.notify("The download didn't finish", &words);
                self.say = Some((words, 12.0));
            }
        }
    }

    fn tell(&mut self, words: &str) {
        self.say = Some((words.into(), 6.0));
    }

    /// Keys on the Home page: 1 to 5 fire events, I and S replay the intro, C is cinematic view, P changes the colours, M mutes.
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
        if let Some(play) = &mut self.play {
            if keys.contains(&Key::Escape) {
                play.cancel();
            }
            return;
        }
        // Letters typed into a box are not shortcuts
        if ui.ctx().text_edit_focused() || Popup::is_any_open(ui.ctx()) {
            return;
        }
        if !self.on_home() {
            if self.data.account.is_some() && keys.contains(&Key::Escape) {
                self.open(Page::Home);
            }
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
        // Jets and supernovas can be as bright as the words
        let mut dark = Mesh::default();
        for (y, alpha) in [
            (all.top(), 130),
            (all.top() + BAR, 80),
            (all.top() + BAR * 2.4, 0),
        ] {
            for x in [all.left(), all.right()] {
                let colour = Color32::from_black_alpha(alpha).gamma_multiply(self.menu);
                dark.colored_vertex(pos2(x, y), colour);
            }
        }
        fill_strips(&mut dark);
        painter.add(dark);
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

        if self.data.account.is_some() {
            self.navigation(ui, all, y);
        }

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

    fn navigation(&mut self, ui: &Ui, all: Rect, y: f32) {
        const GAP: f32 = 26.0;
        let painter = ui.painter();
        let words = Page::ALL.map(|(page, name)| {
            let words =
                painter.layout_no_wrap(name.into(), theme::body(15.0), Color32::PLACEHOLDER);
            (page, name, words)
        });
        let width = words.iter().map(|w| w.2.size().x + GAP).sum::<f32>() - GAP;
        let mut x = all.center().x - width / 2.0;
        let mut open = None;
        for (page, name, words) in words {
            let size = words.size();
            let rect = Rect::from_min_size(pos2(x, y - 18.0), vec2(size.x, 36.0));
            let response = ui
                .interact(
                    rect.expand2(vec2(GAP / 2.0, 0.0)),
                    Id::unique(name),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            let current = page == self.page;
            response.widget_info(|| WidgetInfo::selected(Role::Tab, true, current, name));
            let bright = current || response.hovered() || response.has_focus();
            let colour = if bright { WHITE } else { DIM }.gamma_multiply(self.menu);
            painter.galley(pos2(x, y - size.y / 2.0), words, colour);
            if page == Page::Notifications && self.data.unread() > 0 {
                let dot = pos2(rect.right() + 6.0, y - 6.0);
                painter.circle_filled(dot, 3.0, WHITE.gamma_multiply(self.menu));
            }
            if current {
                // The line slides along to the page you pick
                let id = Id::unique("page line");
                let from = ui.ctx().animate_value_with_time(id, x, 0.25);
                let wide = ui
                    .ctx()
                    .animate_value_with_time(id.with("width"), size.x, 0.25);
                painter.rect_filled(
                    Rect::from_min_size(pos2(from, rect.bottom() - 1.0), vec2(wide, 1.5)),
                    0.0,
                    WHITE.gamma_multiply(self.menu),
                );
            }
            if response.clicked() {
                open = Some(page);
            }
            x += size.x + GAP;
        }
        if let Some(page) = open {
            self.open(page);
        }
    }

    fn icon_button(&self, ui: &Ui, centre: Pos2, icon: char, name: &str) -> Response {
        let rect = Rect::from_center_size(centre, vec2(34.0, 36.0));
        let response = ui
            .interact(rect, Id::unique(name), Sense::click())
            .on_hover_text(name)
            .on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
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

    /// The current page, on its own layer so it can slide in and be pulled into the hole.
    fn show_page(&mut self, ui: &Ui, all: Rect, layout: &Layout) {
        let ease_out = |t: f32| 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3);
        let come = ease_out(self.page_age / 0.45);
        let mut opacity = self.menu * come;
        let mut place = TSTransform::from_translation(vec2(0.0, 16.0 * (1.0 - come)));
        if let Some(play) = &self.play {
            let t = play.age / SWALLOW;
            if t >= 1.0 {
                return;
            }
            let hole = all.min + vec2(layout.hole[0], layout.hole[1]);
            let size = 1.0 - t * t * t;
            place = TSTransform::new(hole.to_vec2() * (1.0 - size), size);
            opacity = 1.0 - ((t - 0.6) / 0.4).max(0.0);
        }
        let rect = self.page_rect(all);
        let (page, signed_in) = (self.page, self.data.account.is_some());
        let mut out = Vec::new();
        let area = Area::new(Id::unique("page"))
            .order(Order::Middle)
            // No bigger than the page, or it would cover the bar along the top
            .fixed_pos(rect.min)
            .constrain(false)
            .movable(false)
            .fade_in(false)
            .enabled(self.play.is_none() && self.menu > 0.5);
        let layer = area.layer();
        area.show(ui.ctx(), |ui| {
            ui.set_opacity(opacity);
            // Each page keeps its own scroll positions
            let builder = UiBuilder::new()
                .max_rect(rect)
                .id_salt((page as u8, signed_in));
            ui.scope_builder(builder, |ui| {
                if !signed_in {
                    if let Some(account) = self.sign_in.show(ui, &mut self.data) {
                        self.say = Some((format!("Welcome, {}", account.username), 5.0));
                        self.data.account = Some(account);
                        self.page = Page::Home;
                        self.page_age = 0.0;
                    }
                    return;
                }
                match page {
                    Page::Home => self.home.show(ui, &mut self.data, &mut out),
                    Page::Feedback => self.feedback.show(ui, &mut self.data, &mut out),
                    Page::Notifications => notifications::show(ui, &mut self.data),
                    Page::Settings => settings_page::show(
                        ui,
                        &mut self.settings_tab,
                        &mut self.settings,
                        &mut self.data,
                        &mut out,
                    ),
                }
            });
        });
        ui.ctx().set_transform_layer(layer, place);
        for action in out {
            match action {
                Action::Say(words) => self.tell(&words),
                Action::Fire(event) => self.scene.fire(event, layout),
                Action::Intro(short) => self.scene.play_intro(short),
                Action::BrowseForLog => self.browse = Some(Browse::ForLog),
                Action::BrowseForFolder => self.browse = Some(Browse::ForFolder),
                Action::OpenFolder(profile) => {
                    let mut folder = self.settings.game_folder();
                    if let Some(profile) = profile {
                        folder = folder.join("profiles").join(profile);
                    }
                    self.browse = Some(Browse::Show(folder));
                }
                Action::Repair => self.start(true),
                Action::Deleted(folder) => {
                    let folder = self.settings.game_folder().join("profiles").join(folder);
                    if folder.exists() {
                        self.tell("Profile deleted. Its worlds are still in the game folder.");
                    }
                }
                Action::SignOut => {
                    self.data.account = None;
                    self.page = Page::Home;
                    self.page_age = 0.0;
                }
            }
        }
    }

    /// A log dropped on the window goes into a crash report.
    fn take_dropped_file(&mut self, ui: &Ui) {
        let Some(file) = ui.input(|i| i.raw.dropped_files.first().cloned()) else {
            return;
        };
        if self.data.account.is_some() && self.play.is_none() {
            self.open(Page::Feedback);
            self.feedback.attach(file.path());
        }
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
        button.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Play"));
        self.scene.hover = f32::from(u8::from(over));
        if over {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if button.clicked_by(PointerButton::Primary)
            && self.play.is_none()
            && !Popup::is_any_open(ui.ctx())
        {
            self.start(false);
        }
        let (big, small, alpha) = match &self.play {
            Some(play) => match play.words() {
                Some((big, small)) => (big, small, 1.0),
                None => return,
            },
            None => (
                "PLAY".to_owned(),
                self.data.profile().summary(),
                self.menu * (self.page_age / 0.45).min(1.0),
            ),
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
        self.cancel_button(ui, centre + vec2(0.0, r * 0.4));
    }

    /// Only there while something is downloading.
    fn cancel_button(&mut self, ui: &Ui, centre: Pos2) {
        let Some(play) = self.play.as_mut().filter(|play| play.can_cancel()) else {
            return;
        };
        let response = ui
            .interact(
                Rect::from_center_size(centre, vec2(84.0, 34.0)),
                Id::unique("cancel"),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Cancel"));
        let bright = response.hovered() || response.has_focus();
        ui.painter().text(
            centre,
            Align2::CENTER_CENTER,
            "Cancel",
            theme::body(15.0),
            if bright { WHITE } else { DIM },
        );
        if response.clicked() {
            play.cancel();
        }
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
        let legal = ui.painter().text(
            pos2(all.left() + MARGIN, y),
            Align2::LEFT_CENTER,
            settings_page::LEGAL,
            theme::body(13.0),
            Color32::from_rgb(0x8B, 0x8F, 0x9B).gamma_multiply(self.menu),
        );
        let said = self.say.as_ref().map(|(words, _)| words.as_str());
        if let Some(caption) = said.or(self.scene.caption()) {
            let white = WHITE.gamma_multiply(self.menu);
            let words = ui
                .painter()
                .layout_no_wrap(caption.to_owned(), theme::body(13.0), white);
            let mut place =
                Align2::RIGHT_CENTER.anchor_size(pos2(all.right() - MARGIN, y), words.size());
            // In a small window it goes above the legal line, never over it
            if place.left() < legal.right() + 20.0 {
                place = place.translate(vec2(0.0, -30.0));
                let back = theme::PANEL.gamma_multiply(self.menu * 0.9);
                ui.painter()
                    .rect_filled(place.expand2(vec2(12.0, 5.0)), 4.0, back);
            }
            ui.painter().galley(place.min, words, white);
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
            if !self.on_home() {
                shade(
                    ui,
                    all,
                    self.page_rect(all),
                    self.menu * (self.page_age / 0.45).min(1.0),
                );
            }
            self.top_bar(ui, all);
            self.footer(ui, all);
        }
        if !intro {
            self.take_dropped_file(ui);
            if self.play.is_some() || (self.on_home() && self.menu > 0.5) {
                self.play_button(ui, &layout);
            }
            if self.menu > 0.01 || self.play.is_some() {
                self.show_page(ui, all, &layout);
            }
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.check_pause(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        self.show(ui);
        match self.browse.take() {
            None => {}
            Some(Browse::ForLog) => {
                let picked = rfd::FileDialog::new()
                    .set_title("Choose a Minecraft log")
                    .add_filter("Logs", &["log", "txt"])
                    .set_parent(frame)
                    .pick_file();
                if let Some(path) = picked {
                    self.feedback.attach(&path);
                }
            }
            Some(Browse::ForFolder) => {
                let picked = rfd::FileDialog::new()
                    .set_title("Choose where to keep the game")
                    .set_parent(frame)
                    .pick_folder();
                if let Some(folder) = picked {
                    self.settings.folder = Some(own_folder(folder));
                }
            }
            Some(Browse::Show(folder)) => {
                let opened = std::fs::create_dir_all(&folder)
                    .and_then(|()| std::process::Command::new("explorer").arg(&folder).spawn());
                if let Err(e) = opened {
                    self.tell(&format!("Couldn't open {}: {e}", folder.display()));
                }
            }
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.settings);
        eframe::set_value(storage, DATA_KEY, &self.data);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 1.0]
    }
}

/// Our files get a folder of their own inside the one that was picked.
fn own_folder(picked: PathBuf) -> PathBuf {
    let ours = picked.file_name().is_some_and(|name| name == "Singularity");
    if ours {
        picked
    } else {
        picked.join("Singularity")
    }
}

fn home_width(all: Rect) -> f32 {
    (all.width() * 0.27).clamp(280.0, 340.0)
}

/// Darkens the scene behind a wide page so the words are easy to read.
fn shade(ui: &Ui, all: Rect, page: Rect, strength: f32) {
    let mut mesh = Mesh::default();
    for (x, dark) in [
        (all.left(), 190),
        (page.right() - 60.0, 165),
        (page.right() + 170.0, 0),
    ] {
        for y in [all.top(), all.bottom()] {
            mesh.colored_vertex(
                pos2(x, y),
                Color32::from_black_alpha(dark).gamma_multiply(strength),
            );
        }
    }
    fill_strips(&mut mesh);
    ui.painter().add(mesh);
}

/// Joins six corners, given in pairs, into two strips.
fn fill_strips(mesh: &mut Mesh) {
    for i in [0, 2] {
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 2, i + 3);
    }
}

#[cfg(test)]
mod tests;
