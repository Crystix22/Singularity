//! What the launcher remembers between runs.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use singularity_scene::{Options, Palette, Quality};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum IntroMode {
    /// The full film the first time, then the short one.
    #[default]
    FullOnce,
    AlwaysFull,
    Short,
    Off,
}

/// Names for [`IntroMode`], in the same order.
pub const INTROS: [&str; 4] = ["Full once", "Always full", "Short", "Off"];
pub const INTRO_MODES: [IntroMode; 4] = [
    IntroMode::FullOnce,
    IntroMode::AlwaysFull,
    IntroMode::Short,
    IntroMode::Off,
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub sound: bool,
    /// From 0 to 1.
    pub volume: f32,
    pub film: bool,
    pub soft_flashes: bool,
    pub intro: IntroMode,
    pub seen_intro: bool,
    /// Position in [`PALETTES`].
    pub palette: usize,
    /// Position in [`QUALITIES`].
    pub quality: usize,
    /// Where the game is kept, if not in the usual place.
    pub folder: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: true,
            volume: 1.0,
            film: true,
            soft_flashes: false,
            intro: IntroMode::default(),
            seen_intro: false,
            palette: 0,
            quality: 0,
            folder: None,
        }
    }
}

pub const PALETTES: [(&str, Palette); 4] = [
    ("Doppler", Palette::Doppler),
    ("The End", Palette::TheEnd),
    ("Ember", Palette::Ember),
    ("Eclipse", Palette::Eclipse),
];
pub const QUALITIES: [(&str, Quality); 4] = [
    ("Auto", Quality::Auto),
    ("High", Quality::High),
    ("Medium", Quality::Medium),
    ("Low", Quality::Low),
];

impl Settings {
    pub fn next_palette(&mut self) {
        self.palette = (self.palette + 1) % PALETTES.len();
    }

    pub fn game_folder(&self) -> PathBuf {
        self.folder.clone().unwrap_or_else(|| {
            let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
            local.unwrap_or_else(std::env::temp_dir).join("Singularity")
        })
    }

    pub fn scene_options(&self) -> Options {
        Options {
            palette: PALETTES[self.palette % PALETTES.len()].1,
            quality: QUALITIES[self.quality % QUALITIES.len()].1,
            film: self.film,
            soft_flashes: self.soft_flashes,
        }
    }

    /// Which intro to play now: `None`, or `Some(short)`.
    pub fn intro_to_play(&self) -> Option<bool> {
        match self.intro {
            IntroMode::Off => None,
            IntroMode::AlwaysFull => Some(false),
            IntroMode::Short => Some(true),
            IntroMode::FullOnce => Some(self.seen_intro),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_full_intro_plays_once_then_the_short_one() {
        let mut settings = Settings::default();
        assert_eq!(settings.intro_to_play(), Some(false));
        settings.seen_intro = true;
        assert_eq!(settings.intro_to_play(), Some(true));
        settings.intro = IntroMode::Off;
        assert_eq!(settings.intro_to_play(), None);
    }
}
