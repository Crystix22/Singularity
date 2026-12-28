use super::*;
use crate::data::Account;
use crate::pages::feedback::Tab;
use crate::settings::IntroMode;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};

use eframe::egui::{
    Context, FullOutput, Modifiers, RawInput, TexturesDelta, ViewportId,
    accesskit::{Role as Kind, TreeUpdate},
};
use singularity_engine::{Error, Game, Progress, Setup, Stage};

const WINDOW: [f32; 2] = [1280.0, 800.0];

/// A download that only does what the test tells it to.
struct Pretend {
    order: Wanted,
    progress: Arc<Progress>,
    result: Sender<Result<Game, Error>>,
}

/// The launcher without a real window, driven by a pretend mouse and keyboard.
struct Tester {
    ctx: Context,
    app: App,
    time: f64,
    focused: bool,
    minimised: bool,
    size: [f32; 2],
    /// What a screen reader would see. Used to find buttons by name.
    tree: Option<TreeUpdate>,
    /// Text and icons for the camera, if there is one.
    photos: bool,
    textures: Vec<TexturesDelta>,
    downloads: Rc<RefCell<Vec<Pretend>>>,
}

impl Tester {
    /// Signed in with the test account.
    fn new(intro: IntroMode) -> Self {
        let mut tester = Self::signed_out(intro);
        tester.app.data.account = Some(Account::test());
        tester
    }

    fn signed_out(intro: IntroMode) -> Self {
        let ctx = Context::default();
        theme::install(&ctx);
        ctx.enable_accesskit();
        let settings = Settings {
            intro,
            ..Default::default()
        };
        let mut app = App::with(settings, Data::default(), None);
        let downloads = Rc::new(RefCell::new(Vec::new()));
        let started = downloads.clone();
        app.install = Box::new(move |order| {
            let progress = Arc::new(Progress::default());
            let (result, receive) = channel();
            started.borrow_mut().push(Pretend {
                order,
                progress: progress.clone(),
                result,
            });
            Install::new(progress, receive)
        });
        Self {
            ctx,
            app,
            downloads,
            time: 0.0,
            focused: true,
            minimised: false,
            size: WINDOW,
            tree: None,
            photos: false,
            textures: Vec::new(),
        }
    }

    fn input(&self, events: Vec<Input>) -> RawInput {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size.into())),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let window = input.viewports.entry(ViewportId::ROOT).or_default();
        window.focused = Some(self.focused);
        window.minimized = Some(self.minimised);
        input
    }

    fn run(&mut self, input: RawInput) -> FullOutput {
        self.time += 0.05;
        // Pretend a whole frame has gone by
        self.app.last = Instant::now()
            .checked_sub(Duration::from_millis(50))
            .unwrap();
        let mut output = self.ctx.run_ui(input, |ui| {
            self.app.check_pause(ui.ctx());
            self.app.show(ui);
        });
        if self.photos {
            self.textures
                .push(std::mem::take(&mut output.textures_delta));
        } else {
            output.textures_delta.clear();
        }
        if let Some(tree) = output.platform_output.accesskit_update.take() {
            self.tree = Some(tree);
        }
        output
    }

    fn frame(&mut self, events: Vec<Input>) {
        let input = self.input(events);
        self.run(input);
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

    /// Where the button, tab or field called `name` is. The highest one, if there are several.
    fn find(&self, name: &str) -> Option<Pos2> {
        let nodes = &self.tree.as_ref()?.nodes;
        let b = nodes
            .iter()
            .map(|(_, node)| node)
            .filter(|node| node.role() != Kind::Label && node.label() == Some(name))
            .filter_map(|node| node.bounds())
            .min_by(|a, b| a.y0.total_cmp(&b.y0))?;
        Some(pos2(
            ((b.x0 + b.x1) / 2.0) as f32,
            ((b.y0 + b.y1) / 2.0) as f32,
        ))
    }

    fn press(&mut self, name: &str) {
        let Some(at) = self.find(name) else {
            panic!("there is no \"{name}\" to press")
        };
        let inside = Rect::from_min_size(Pos2::ZERO, self.size.into()).contains(at);
        assert!(inside, "\"{name}\" is outside the window at {at:?}");
        self.click(at);
        self.wait(0.6);
    }

    fn end_download(&self, result: Result<Game, Error>) {
        self.downloads
            .borrow()
            .last()
            .unwrap()
            .result
            .send(result)
            .unwrap();
    }

    fn write(&mut self, field: &str, words: &str) {
        self.press(field);
        self.frame(vec![Input::Text(words.into())]);
        self.frame(vec![]);
    }

    fn key(&mut self, key: Key) {
        for pressed in [true, false] {
            self.frame(vec![Input::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.wait(0.6);
    }

    /// Whether `words` are on screen anywhere.
    fn shows(&self, words: &str) -> bool {
        let nodes = &self.tree.as_ref().unwrap().nodes;
        nodes.iter().any(|(_, node)| {
            [node.label(), node.value()]
                .into_iter()
                .flatten()
                .any(|text| text.contains(words))
        })
    }
}

#[test]
fn the_fall_follows_the_download() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    t.press("Older servers");
    t.press("Setup");
    t.press("Shaders");
    t.press("Play");
    let progress = {
        let started = t.downloads.borrow();
        let order = &started[0].order;
        assert_eq!(started.len(), 1);
        assert_eq!(
            (order.minecraft.as_str(), order.setup, order.full_check),
            ("1.21.11", Setup::Shaders, false)
        );
        assert_eq!(order.profile, "older-servers-2");
        started[0].progress.clone()
    };
    t.wait(5.0);
    assert_eq!(t.app.scene.fall, 0.0, "it fell without downloading");
    assert!(t.find("New profile").is_none(), "the page is still there");

    progress.begin(Stage::Downloading, 700_000_000);
    progress.add(350_000_000);
    t.wait(4.0);
    let fall = t.app.scene.fall;
    assert!((0.45..0.55).contains(&fall), "fell to {fall}");
    let (big, small) = t.app.play.as_ref().unwrap().words().unwrap();
    assert!(big == "51%" || big == "52%", "{big}");
    assert_eq!(small, "350 of 700 MB");
    t.wait(10.0);
    assert!((t.app.scene.fall - fall).abs() < 0.02, "it kept falling");

    t.end_download(Ok(Game::pretend(3)));
    t.wait(3.0);
    assert!(t.app.scene.flash > 0.3, "no flash");
    t.wait(3.0);
    assert!(t.app.play.is_none());
    assert_eq!((t.app.scene.fall, t.app.scene.flash), (0.0, 0.0));
    assert!(t.app.say.as_ref().unwrap().0.contains("26.4.1 is ready"));
    assert!(
        t.find("New profile").is_some(),
        "the page did not come back"
    );
}

/// Downloads the real thing: `GAME=D:/somewhere cargo test real_download -- --ignored`
#[test]
#[ignore = "downloads hundreds of megabytes"]
fn a_real_download_ends_with_a_game() {
    let mut t = Tester::new(IntroMode::Off);
    t.app.install = Box::new(singularity_engine::start);
    let folder = PathBuf::from(std::env::var("GAME").expect("GAME says where to put it"));
    t.app.settings.folder = Some(folder.clone());
    t.wait(2.0);
    t.press("Play");
    let begun = Instant::now();
    let mut said = String::new();
    while t.app.play.is_some() {
        assert!(begun.elapsed() < Duration::from_secs(300), "it got stuck");
        t.wait(0.1);
        std::thread::sleep(Duration::from_millis(90));
        if let Some((big, small)) = t.app.play.as_ref().and_then(Play::words)
            && said != small
        {
            println!("{:5.1} s  {big:>4}  {small}", begun.elapsed().as_secs_f32());
            said = small;
        }
    }
    let result = &t.app.say.as_ref().unwrap().0;
    println!("{:5.1} s  {result}", begun.elapsed().as_secs_f32());
    assert!(result.contains("is ready"));
    assert!(folder.join("profiles/survival-1").is_dir());
}

#[test]
fn a_download_can_be_cancelled_and_carried_on() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    for escape in [false, true] {
        t.press("Play");
        let progress = t.downloads.borrow().last().unwrap().progress.clone();
        progress.begin(Stage::Downloading, 100);
        progress.add(60);
        t.wait(3.0);
        assert!(t.app.scene.fall > 0.4 && !progress.is_cancelled());
        if escape {
            t.key(Key::Escape);
        } else {
            t.press("Cancel");
        }
        assert!(progress.is_cancelled());
        t.wait(2.0);
        assert!(t.app.play.is_none() && t.app.scene.fall == 0.0);
        assert!(t.find("Cancel").is_none());
        assert!(t.app.say.as_ref().unwrap().0.starts_with("Cancelled"));
    }
    assert_eq!(t.downloads.borrow().len(), 2);
}

#[test]
fn a_failed_download_says_why() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    t.press("Play");
    t.wait(1.0);
    t.end_download(Err(Error::Offline("Mojang")));
    t.wait(2.0);
    assert!(t.app.play.is_none() && t.app.scene.flash == 0.0);
    assert!(t.app.say.as_ref().unwrap().0.contains("reach Mojang"));
    t.press("Notifications");
    assert!(t.shows("The download didn't finish") && t.shows("reach Mojang"));
}

#[test]
fn files_can_be_repaired_from_settings() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    t.press("Settings");
    t.press("Game");
    t.press("Check and repair");
    assert!(t.downloads.borrow()[0].order.full_check);
    t.wait(2.0);
    t.end_download(Ok(Game::pretend(2)));
    t.wait(2.0);
    assert!(t.app.play.is_none() && t.app.scene.flash == 0.0);
    assert!(
        t.app
            .say
            .as_ref()
            .unwrap()
            .0
            .starts_with("Repaired 2 files")
    );
    assert!(t.find("Check and repair").is_some(), "it left the page");
}

#[test]
fn the_game_gets_a_folder_of_its_own() {
    for (picked, used) in [
        ("D:/Games", "D:/Games/Singularity"),
        ("D:/Singularity", "D:/Singularity"),
    ] {
        assert_eq!(own_folder(picked.into()), PathBuf::from(used));
    }
}

#[test]
fn in_the_background_it_looks_away_then_stops_and_comes_back() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    let play = t.find("Play").unwrap();
    let new_profile = t.find("New profile").unwrap();
    t.focused = false;
    t.wait(2.0);
    assert!(!t.app.paused, "it should still be turning away");
    t.wait(3.0);
    assert!(t.app.paused && t.app.scene.away() == 1.0 && t.app.menu < 0.01);
    let clock = t.app.scene.clock();
    t.wait(20.0);
    assert_eq!(t.app.scene.clock(), clock, "the scene kept moving");

    // The click that brings it back must not press anything hidden
    t.focused = true;
    t.click(play);
    t.click(new_profile);
    assert!(!t.app.paused && t.app.play.is_none());
    assert_eq!(t.app.data.profiles.len(), 2);
    t.wait(3.0);
    assert_eq!(t.app.scene.away(), 0.0);
    t.press("Play");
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
    t.press("Sound");
    assert_ne!(t.app.settings.sound, sound, "the sound button did nothing");
    t.press("Cinematic view");
    assert!(t.app.scene.cinema(), "the cinematic button did nothing");
}

#[test]
fn a_click_skips_the_intro_without_pressing_play() {
    let mut t = Tester::new(IntroMode::AlwaysFull);
    t.wait(1.0);
    assert!(t.app.scene.intro_time().is_some());
    t.click(pos2(820.0, 411.0));
    assert!(t.app.scene.intro_time().is_none(), "the intro did not skip");
    assert!(t.app.play.is_none(), "skipping also pressed Play");
}

#[test]
fn it_films_itself_when_left_alone_and_stops_when_you_come_back() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    let play = t.find("Play").unwrap();
    t.wait(IDLE);
    assert!(t.app.scene.cinema());
    t.click(play);
    assert!(!t.app.scene.cinema());
    assert!(t.app.play.is_none(), "waking it up also pressed Play");

    // Someone reading a page should not have it taken away
    t.wait(2.0);
    t.press("Feedback");
    t.wait(IDLE + 5.0);
    assert!(!t.app.scene.cinema());
}

#[test]
fn you_have_to_sign_in_and_the_test_account_gets_you_in() {
    let mut t = Tester::signed_out(IntroMode::Off);
    t.wait(2.0);
    assert!(t.find("Play").is_none() && t.find("Home").is_none());
    t.press("Sign in");
    assert!(t.shows("Enter your email or username") && t.app.data.account.is_none());
    t.write("Email or username", "nobody");
    t.write("Password", "whatever");
    t.press("Sign in");
    assert!(t.shows("No account with that name"));
    t.press("Use the test account");
    assert_eq!(t.app.data.account, Some(Account::test()));
    t.wait(1.0);
    assert!(t.find("Play").is_some());
}

#[test]
fn an_account_can_be_made_signed_out_of_and_back_into_with_a_code() {
    let mut t = Tester::signed_out(IntroMode::Off);
    t.wait(2.0);
    t.press("Create an account");
    t.write("Email", "jo.example.com");
    t.write("Username", "Jo Smith");
    t.write("Password", "short");
    t.press("Create account");
    for problem in [
        "Enter an email address",
        "Use only letters",
        "Use at least 10",
    ] {
        assert!(t.shows(problem), "did not say \"{problem}\"");
    }
    t.app.sign_in = SignIn::default();
    t.wait(0.2);
    t.press("Create an account");
    t.write("Email", "jo@example.com");
    t.write("Username", "Jo_Smith");
    t.write("Password", "made-up-secret");
    t.press("Two-step sign-in (optional)");
    t.press("Create account");
    let account = t.app.data.account.clone().expect("not signed in");
    assert!(account.username == "Jo_Smith" && account.two_step);
    let saved = format!("{:?}", t.app.data);
    assert!(!saved.contains("made-up-secret"), "the password was kept");

    t.press("Settings");
    t.press("Account");
    t.press("Sign out");
    assert!(t.app.data.account.is_none());
    t.write("Email or username", "jo_smith");
    t.write("Password", "anything");
    t.key(Key::Enter);
    assert!(t.app.data.account.is_none(), "it skipped the code");
    t.write("Code", "12345");
    t.press("Continue");
    assert!(t.shows("Enter the six digits"));
    t.write("Code", "6");
    t.press("Continue");
    assert_eq!(t.app.data.account, Some(account));
}

#[test]
fn every_page_opens_and_escape_goes_home() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    for (page, name) in Page::ALL {
        t.press(name);
        assert_eq!(t.app.page, page);
        assert_eq!(t.find("Play").is_some(), page == Page::Home);
    }
    t.key(Key::Escape);
    assert_eq!(t.app.page, Page::Home);
}

#[test]
fn typing_does_not_set_off_shortcuts() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    t.press("Rename");
    let (sound, palette) = (t.app.settings.sound, t.app.settings.palette);
    for key in [Key::M, Key::P, Key::C, Key::I] {
        t.key(key);
    }
    assert_eq!(
        (t.app.settings.sound, t.app.settings.palette),
        (sound, palette)
    );
    assert!(!t.app.scene.cinema() && t.app.scene.intro_time().is_none());
    t.key(Key::Enter);
    t.key(Key::M);
    assert_ne!(t.app.settings.sound, sound, "shortcuts should work again");
}

#[test]
fn profiles_can_be_changed_made_renamed_and_deleted() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    t.press("Version");
    t.press("26.1.2");
    t.press("Setup");
    t.press("Vanilla");
    assert_eq!(t.app.data.profile().summary(), "26.1.2");
    t.press("Older servers");
    assert_eq!(t.app.data.profile().summary(), "1.21.11 with Fabric");

    t.press("New profile");
    t.frame(vec![Input::Text(" for mods".into())]);
    t.key(Key::Enter);
    assert_eq!(t.app.data.profile().name, "Profile 3 for mods");
    assert_eq!(t.app.data.profile().folder, "profile-3-3");
    t.press("Version");
    t.press("26.4");
    t.press("Setup");
    t.press("Shaders");
    assert!(!t.shows("Nobody has made shaders"));
    t.app.data.profile_mut().version = "1.16.4".into();
    t.wait(0.2);
    assert!(t.shows("Nobody has made shaders"));
    t.press("Delete profile");
    assert_eq!(t.app.data.profiles.len(), 3, "deleted without asking");
    t.press("Delete");
    assert_eq!(t.app.data.profiles.len(), 2);
    t.press("Delete profile");
    t.press("Delete");
    assert_eq!(t.app.data.profiles.len(), 1);
    assert!(t.find("Delete profile").is_none(), "one has to be left");
    assert_eq!(t.app.data.profile().summary(), "26.1.2");
}

#[test]
fn feedback_needs_a_minecraft_name_and_is_saved() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    t.press("Feedback");
    t.press("Bug report");
    t.write("Title", "It broke");
    t.write("Details", "I pressed a thing");
    t.press("Save report");
    assert!(t.shows("Enter a username") && t.app.data.reports.is_empty());
    t.write("Minecraft username", "Steve_01");
    t.press("Save report");
    assert_eq!(t.app.data.reports.len(), 1);
    assert!(t.shows("It broke") && !t.shows("Enter a username"));
    t.press("Delete report");
    t.press("Delete");
    assert!(t.app.data.reports.is_empty());
}

#[test]
fn a_log_dropped_on_the_window_starts_a_crash_report() {
    #[derive(Debug)]
    struct Dropped(std::path::PathBuf);
    impl egui::DroppedFile for Dropped {
        fn path(&self) -> &std::path::Path {
            &self.0
        }
        fn bytes(&self) -> Result<Vec<u8>, String> {
            Err("not used".into())
        }
    }
    let path = std::env::temp_dir().join(format!("singularity-drop-{}.log", std::process::id()));
    std::fs::write(&path, "Connecting to 10.0.0.7\nboom").unwrap();
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    let mut input = t.input(vec![]);
    input.dropped_files = vec![std::sync::Arc::new(Dropped(path.clone()))];
    t.run(input);
    std::fs::remove_file(&path).unwrap();
    t.wait(1.0);
    assert!(
        t.app.page == Page::Feedback && t.app.feedback.tab == Tab::Write(crate::data::Kind::Crash)
    );
    assert!(t.shows("boom") && t.shows("[removed]") && !t.shows("10.0.0.7"));
}

#[test]
fn votes_and_notifications_can_be_ticked_off() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    t.press("Feedback");
    t.press("Voting board");
    t.press("Vote");
    assert_eq!(t.app.data.votes.len(), 1);
    t.press("Voted");
    assert!(t.app.data.votes.is_empty());

    assert_eq!(t.app.data.unread(), 1);
    t.press("Notifications");
    assert!(t.shows("Welcome to Singularity"));
    t.press("Mark as read");
    assert_eq!(t.app.data.unread(), 0);
    t.press("Clear all");
    assert!(t.shows("Nothing new"));
}

#[test]
fn settings_change_what_they_say_they_do() {
    let mut t = Tester::new(IntroMode::Off);
    t.wait(2.0);
    t.press("Settings");
    t.press("Colours");
    t.press("Ember");
    t.press("Intro on launch");
    t.press("Short");
    t.press("Softer flashes");
    t.press("Volume");
    let settings = &t.app.settings;
    assert!(settings.palette == 2 && settings.intro == IntroMode::Short && settings.soft_flashes);
    assert!(
        (0.4..0.6).contains(&settings.volume),
        "volume is {}",
        settings.volume
    );
    t.press("Short intro");
    assert!(t.app.scene.intro_time().is_some());
}

#[test]
fn it_all_fits_in_the_smallest_window() {
    let mut t = Tester::new(IntroMode::Off);
    t.size = [900.0, 620.0];
    t.wait(2.0);
    for name in ["Play", "Version", "Setup", "New profile"] {
        let at = t.find(name).unwrap_or_else(|| panic!("no {name}"));
        assert!(at.x < 900.0 && at.y < 620.0 - FOOTER, "{name} is at {at:?}");
    }
    for (_, name) in Page::ALL {
        t.press(name);
    }
}

#[test]
fn settings_saved_by_the_first_version_still_load() {
    struct Memory(&'static str);
    impl eframe::Storage for Memory {
        fn get_string(&self, _key: &str) -> Option<String> {
            Some(self.0.into())
        }
        fn set_string(&mut self, _key: &str, _value: String) {}
        fn remove_string(&mut self, _key: &str) {}
        fn flush(&mut self) {}
    }
    let old = "(sound:false,film:true,soft_flashes:true,intro:AlwaysFull,seen_intro:true,palette:2,quality:1)";
    let settings: Settings =
        eframe::get_value(&Memory(old), eframe::APP_KEY).expect("could not load it");
    assert!(!settings.sound && settings.seen_intro && settings.intro == IntroMode::AlwaysFull);
    assert_eq!(
        (settings.palette, settings.quality, settings.volume),
        (2, 1, 1.0)
    );
}

/// Takes a picture of every page. Needs a graphics card, so it only runs when asked:
/// `SHOTS=some-folder cargo test -p singularity-launcher photos -- --ignored`
#[test]
#[ignore = "needs a graphics card"]
fn photos() {
    let folder =
        std::path::PathBuf::from(std::env::var_os("SHOTS").expect("set SHOTS to a folder"));
    let mut camera = Camera::new();
    let mut t = Tester::signed_out(IntroMode::Off);
    t.photos = true;
    let mut shoot =
        |t: &mut Tester, name: &str| camera.shoot(t, &folder.join(format!("{name}.png")));
    t.wait(3.0);
    shoot(&mut t, "sign-in");
    t.press("Create an account");
    t.write("Email", "jo.example.com");
    t.press("Create account");
    shoot(&mut t, "create-account");
    t.app.data.account = Some(Account::test());
    (t.app.page, t.app.page_age) = (Page::Home, 0.0);
    t.wait(2.0);
    shoot(&mut t, "home");
    t.press("Version");
    shoot(&mut t, "home-version");
    t.key(Key::Escape);
    t.press("Feedback");
    shoot(&mut t, "feedback");
    t.app.feedback.attach(&{
        let path = folder.join("crash.log");
        let line = "[12:01:33] [main/INFO]: Connecting to 10.0.0.7 from C:\\Users\\Jo\\mods\n";
        std::fs::write(&path, line.repeat(40)).unwrap();
        path
    });
    t.app.data.player = "Steve_01".into();
    t.wait(0.5);
    shoot(&mut t, "feedback-crash");
    t.press("Roadmap");
    shoot(&mut t, "roadmap");
    t.press("Voting board");
    t.press("Vote");
    shoot(&mut t, "votes");
    t.press("Notifications");
    shoot(&mut t, "notifications");
    t.press("Settings");
    shoot(&mut t, "settings");
    t.press("Game");
    shoot(&mut t, "game");
    t.press("Account");
    shoot(&mut t, "account");
    t.press("About");
    shoot(&mut t, "about");
    t.press("Home");
    let play = t.find("Play").unwrap();
    t.click(play);
    t.wait(1.1);
    shoot(&mut t, "swallowed");
    let progress = t.downloads.borrow()[0].progress.clone();
    progress.begin(Stage::Downloading, 732_000_000);
    progress.add(60_000_000);
    t.wait(2.0);
    shoot(&mut t, "download-start");
    progress.add(400_000_000);
    t.wait(5.0);
    shoot(&mut t, "download-later");
    t.end_download(Err(Error::Offline("Mojang")));
    t.wait(3.0);
    shoot(&mut t, "download-failed");
    t.app.data.profile_mut().version = "1.16.4".into();
    t.app.data.profile_mut().setup = 1;
    t.size = [900.0, 620.0];
    t.wait(1.0);
    shoot(&mut t, "small-home");
    t.press("Feedback");
    shoot(&mut t, "small-feedback");
}

struct Camera {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: egui_wgpu::Renderer,
}

impl Camera {
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

    fn new() -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let options = wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        };
        let adapter = pollster::block_on(instance.request_adapter(&options)).unwrap();
        let (device, queue) =
            pollster::block_on(adapter.request_device(&Default::default())).unwrap();
        let mut renderer = egui_wgpu::Renderer::new(&device, Self::FORMAT, Default::default());
        renderer
            .callback_resources
            .insert(singularity_scene::Renderer::new(&device, Self::FORMAT));
        Self {
            device,
            queue,
            renderer,
        }
    }

    fn shoot(&mut self, t: &mut Tester, path: &std::path::Path) {
        let input = t.input(vec![]);
        let output = t.run(input);
        for mut delta in t.textures.drain(..) {
            for (id, images) in std::mem::take(&mut delta.set) {
                for image in images {
                    self.renderer
                        .update_texture(&self.device, &self.queue, id, &image);
                }
            }
        }
        let [width, height] = t.size.map(|v| v as u32);
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: Self::FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [width, height],
            pixels_per_point: 1.0,
        };
        let shapes = t.ctx.tessellate(output.shapes, 1.0);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.renderer
            .update_buffers(&self.device, &self.queue, &mut encoder, &shapes, &screen);
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations::default(),
                })],
                ..Default::default()
            });
            self.renderer
                .render(&mut pass.forget_lifetime(), &shapes, &screen);
        }
        // The GPU wants rows in blocks of 256 bytes
        let row = (width * 4).next_multiple_of(256);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(row),
            rows_per_image: None,
        };
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout,
            },
            size,
        );
        self.queue.submit([encoder.finish()]);
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.unwrap());
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
        let data = buffer.slice(..).get_mapped_range().unwrap();
        let pixels: Vec<u8> = data
            .chunks(row as usize)
            .flat_map(|line| &line[..(width * 4) as usize])
            .copied()
            .collect();
        let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        let mut encoder = png::Encoder::new(file, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&pixels)
            .unwrap();
    }
}
