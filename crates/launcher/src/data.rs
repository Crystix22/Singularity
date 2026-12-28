//! What the launcher knows about you: account, profiles, reports, votes and notifications.
//! It all stays on this computer until there is a server to talk to.

use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use singularity_engine::{Setup, has_shaders};

/// Every release we support, newest first.
#[rustfmt::skip]
pub const VERSIONS: [&str; 39] = [
    "26.4.1", "26.4", "26.3", "26.2", "26.1.2", "26.1.1", "26.1",
    "1.21.11", "1.21.10", "1.21.9", "1.21.8", "1.21.7", "1.21.6", "1.21.5", "1.21.4", "1.21.3", "1.21.2", "1.21.1", "1.21",
    "1.20.6", "1.20.5", "1.20.4", "1.20.3", "1.20.2", "1.20.1", "1.20",
    "1.19.4", "1.19.3", "1.19.2", "1.19.1", "1.19",
    "1.18.2", "1.18.1", "1.18", "1.17.1", "1.17", "1.16.5", "1.16.4", "1.16.3",
];
pub const SETUPS: [&str; 3] = ["Performance", "Shaders", "Vanilla"];
const SHADERS: usize = 1;
const VANILLA: usize = 2;

/// Like 0.2.14. GitHub fills in the last number, builds made at home say "dev".
pub fn version() -> String {
    let (major, minor) = (
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
    );
    match option_env!("SINGULARITY_BUILD") {
        Some(build) => format!("{major}.{minor}.{build}"),
        None => format!("{major}.{minor} dev"),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub version: String,
    /// Position in [`SETUPS`].
    pub setup: usize,
    /// Where its worlds and settings are. Stays the same when the profile is renamed.
    #[serde(default)]
    pub folder: String,
}

impl Profile {
    fn new(name: &str, version: &str) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            setup: 0,
            folder: String::new(),
        }
    }

    pub fn setup(&self) -> Setup {
        match self.setup {
            VANILLA => Setup::Vanilla,
            SHADERS => Setup::Shaders,
            _ => Setup::Performance,
        }
    }

    /// Shaders were picked, but nobody made them for this version.
    pub fn lacks_shaders(&self) -> bool {
        self.setup == SHADERS && !has_shaders(&self.version)
    }

    pub fn summary(&self) -> String {
        if self.setup == VANILLA {
            self.version.clone()
        } else {
            format!("{} with Fabric", self.version)
        }
    }
}

/// There is no password in here on purpose: this version throws it away.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub email: String,
    pub username: String,
    pub two_step: bool,
}

impl Account {
    pub fn test() -> Self {
        Self {
            email: "test@example.com".into(),
            username: "TestPilot".into(),
            two_step: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Feature,
    Bug,
    Crash,
    Interface,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Feature => "Feature request",
            Self::Bug => "Bug report",
            Self::Crash => "Crash / log",
            Self::Interface => "UI feedback",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub kind: Kind,
    pub player: String,
    pub title: String,
    pub details: String,
    /// File name and cleaned text of an attached log.
    pub log: Option<(String, String)>,
    pub time: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Notice {
    pub title: String,
    pub text: String,
    pub time: u64,
    pub read: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Done,
    Now,
    Later,
}

pub const ROADMAP: [(Stage, &str, &str); 8] = [
    (
        Stage::Done,
        "Window and black hole",
        "The scene, intro film, random events and sound.",
    ),
    (
        Stage::Done,
        "Interface",
        "Home, Settings, Feedback, Notifications and sign-in.",
    ),
    (
        Stage::Done,
        "Game engine",
        "Downloads Minecraft, Java, Fabric and performance mods, and repairs broken files.",
    ),
    (
        Stage::Now,
        "Play",
        "Microsoft sign-in, then starting the game, reading its logs and spotting crashes.",
    ),
    (
        Stage::Now,
        "In-game mod",
        "HUD, zoom, FPS boost, black hole menus and video settings. Works on 26.4.1 first, then older versions.",
    ),
    (
        Stage::Later,
        "Installer",
        "A setup file, and updates that install themselves.",
    ),
    (
        Stage::Later,
        "Accounts and feedback online",
        "Real accounts, reports that reach us, and votes that count.",
    ),
    (
        Stage::Later,
        "Whatever wins the vote",
        "Have your say on the voting board.",
    ),
];

pub const IDEAS: [(&str, &str); 8] = [
    ("Mod browser", "Search Modrinth and add mods to a profile."),
    ("Server list", "See who is online and join in one click."),
    (
        "Screenshot gallery",
        "Every screenshot from every profile in one place.",
    ),
    (
        "Skin changer",
        "Try on skins in 3D and swap them without a browser.",
    ),
    (
        "World backups",
        "Automatic copies of your worlds, with restore.",
    ),
    (
        "Share a profile",
        "Send a friend your exact version, mods and settings.",
    ),
    (
        "More black hole colours",
        "New palettes and events for the main menu.",
    ),
    ("Play time stats", "Hours played for each profile."),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    pub account: Option<Account>,
    /// Made on this computer, so you can sign back in after signing out.
    pub known: Vec<Account>,
    pub profiles: Vec<Profile>,
    pub chosen: usize,
    /// Minecraft username used for feedback.
    pub player: String,
    pub reports: Vec<Report>,
    pub votes: BTreeSet<String>,
    pub notices: Vec<Notice>,
    last_version: String,
    /// How many profiles were ever made, so no two get the same folder.
    made: u32,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            account: None,
            known: Vec::new(),
            profiles: vec![
                Profile::new("Survival", VERSIONS[0]),
                Profile::new("Older servers", "1.21.11"),
            ],
            chosen: 0,
            player: String::new(),
            reports: Vec::new(),
            votes: BTreeSet::new(),
            notices: Vec::new(),
            last_version: String::new(),
            made: 0,
        }
    }
}

impl Data {
    /// Call at startup. Puts right anything odd in the saved file and adds news about this version.
    pub fn prepare(&mut self, version: &str) {
        if self.profiles.is_empty() {
            self.profiles = Self::default().profiles;
        }
        self.chosen = self.chosen.min(self.profiles.len() - 1);
        for profile in &mut self.profiles {
            profile.setup = profile.setup.min(SETUPS.len() - 1);
        }
        self.give_folders();
        if self.last_version.is_empty() {
            self.notify(
                "Welcome to Singularity",
                "This is an early preview. Play downloads the game and its mods, but it can't start Minecraft until Microsoft approves our sign-in.",
            );
        } else if self.last_version != version {
            self.notify(
                &format!("You're now on {version}"),
                "See what changed on the Releases page: Settings, then About.",
            );
        }
        self.last_version = version.into();
    }

    /// "My mods!" gets the folder "my-mods-3".
    fn give_folders(&mut self) {
        for profile in self.profiles.iter_mut().filter(|p| p.folder.is_empty()) {
            self.made += 1;
            let words: Vec<String> = profile
                .name
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|word| !word.is_empty())
                .map(str::to_ascii_lowercase)
                .chain([self.made.to_string()])
                .collect();
            profile.folder = words.join("-");
        }
    }

    pub fn profile(&self) -> &Profile {
        &self.profiles[self.chosen]
    }

    pub fn profile_mut(&mut self) -> &mut Profile {
        &mut self.profiles[self.chosen]
    }

    pub fn add_profile(&mut self) {
        let mut number = self.profiles.len() + 1;
        while self
            .profiles
            .iter()
            .any(|p| p.name == format!("Profile {number}"))
        {
            number += 1;
        }
        self.profiles
            .push(Profile::new(&format!("Profile {number}"), VERSIONS[0]));
        self.give_folders();
        self.chosen = self.profiles.len() - 1;
    }

    /// The last profile can't be deleted.
    pub fn delete_profile(&mut self) {
        if self.profiles.len() > 1 {
            self.profiles.remove(self.chosen);
            self.chosen = self.chosen.min(self.profiles.len() - 1);
        }
    }

    pub fn notify(&mut self, title: &str, text: &str) {
        self.notices.insert(
            0,
            Notice {
                title: title.into(),
                text: text.into(),
                time: now(),
                read: false,
            },
        );
        self.notices.truncate(100);
    }

    pub fn unread(&self) -> usize {
        self.notices.iter().filter(|n| !n.read).count()
    }

    pub fn toggle_vote(&mut self, idea: &str) {
        if !self.votes.remove(idea) {
            self.votes.insert(idea.into());
        }
    }
}

/// Seconds since 1970.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |t| t.as_secs())
}

/// "5 minutes ago".
pub fn ago(then: u64, now: u64) -> String {
    let seconds = now.saturating_sub(then);
    let (count, unit) = match seconds {
        0..60 => return "Just now".into(),
        60..3600 => (seconds / 60, "minute"),
        3600..86_400 => (seconds / 3600, "hour"),
        _ => (seconds / 86_400, "day"),
    };
    format!("{count} {unit}{} ago", if count == 1 { "" } else { "s" })
}

/// The rules for names, both Minecraft's and ours.
pub fn check_name(name: &str) -> Result<(), &'static str> {
    if name.is_empty() {
        Err("Enter a username")
    } else if !(3..=16).contains(&name.chars().count()) {
        Err("Usernames are 3 to 16 characters long")
    } else if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        Err("Use only letters, numbers and _")
    } else {
        Ok(())
    }
}

pub fn check_email(email: &str) -> Result<(), &'static str> {
    let good = email.split_once('@').is_some_and(|(name, site)| {
        !name.is_empty()
            && !site.contains('@')
            && site.split('.').count() > 1
            && site.split('.').all(|part| !part.is_empty())
    }) && !email.contains(char::is_whitespace);
    if good {
        Ok(())
    } else {
        Err("Enter an email address, like name@example.com")
    }
}

pub fn check_password(password: &str) -> Result<(), &'static str> {
    if password.chars().count() < 10 {
        Err("Use at least 10 characters")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_keeps_its_own_folder() {
        let mut data = Data::default();
        data.prepare("1");
        data.add_profile();
        data.profile_mut().name = "../Renamed".into();
        data.delete_profile();
        data.add_profile();
        data.prepare("2");
        let folders: Vec<&str> = data.profiles.iter().map(|p| p.folder.as_str()).collect();
        assert_eq!(folders, ["survival-1", "older-servers-2", "profile-3-4"]);

        // Saved by an older version, with a name that would make a bad folder
        data.profiles.push(Profile::new("..\\..\\Ünï: *", "26.4"));
        data.prepare("3");
        assert_eq!(data.profiles[3].folder, "n-5");
    }
}
