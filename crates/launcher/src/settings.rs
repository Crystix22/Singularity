//! What the launcher remembers between runs.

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

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub sound: bool,
    pub film: bool,
    pub soft_flashes: bool,
    pub pause_unfocused: bool,
    pub intro: IntroMode,
    pub seen_intro: bool,
    palette: u8,
    quality: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: true,
            film: true,
            soft_flashes: false,
            pause_unfocused: false,
            intro: IntroMode::default(),
            seen_intro: false,
            palette: 0,
            quality: 0,
        }
    }
}

const PALETTES: [Palette; 4] = [
    Palette::Doppler,
    Palette::TheEnd,
    Palette::Ember,
    Palette::Eclipse,
];
const QUALITIES: [Quality; 4] = [Quality::Auto, Quality::High, Quality::Medium, Quality::Low];

impl Settings {
    pub fn next_palette(&mut self) {
        self.palette = (self.palette + 1) % PALETTES.len() as u8;
    }

    pub fn scene_options(&self) -> Options {
        Options {
            palette: PALETTES[self.palette as usize % PALETTES.len()],
            quality: QUALITIES[self.quality as usize % QUALITIES.len()],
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
