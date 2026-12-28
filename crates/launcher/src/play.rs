//! What happens after pressing Play: the fall follows the real download, then the flash.

use singularity_engine::{Error, Game, Install, Stage};

/// Seconds the page takes to be swallowed.
pub const SWALLOW: f32 = 1.5;
/// Seconds into the flash when it is brightest and the camera goes back to the start.
const WHITE_OUT: f32 = 1.2;
const FADE: f32 = 1.4;

pub struct Play {
    install: Install,
    repair: bool,
    /// Seconds since it started.
    pub age: f32,
    /// How far we have fallen, from 0 to 1.
    pub fall: f32,
    ending: Option<Ending>,
}

enum Ending {
    /// Falls the rest of the way, then flashes.
    In { game: Box<Game>, flash: f32 },
    /// Climbs back out.
    Out(Result<Box<Game>, Error>),
}

/// How it went, once the menu can come back.
pub enum Outcome {
    Ready(Box<Game>),
    /// How many files were damaged or missing.
    Repaired(usize),
    Failed(Error),
    Cancelled,
}

impl Play {
    pub fn new(install: Install, repair: bool) -> Self {
        Self {
            install,
            repair,
            age: 0.0,
            fall: 0.0,
            ending: None,
        }
    }

    pub fn step(&mut self, dt: f32) -> Option<Outcome> {
        self.age += dt;
        if self.ending.is_none()
            && let Some(result) = self.install.poll()
        {
            self.ending = Some(match result.map(Box::new) {
                Ok(game) if !self.repair => Ending::In { game, flash: 0.0 },
                result => Ending::Out(result),
            });
        }
        let goal = match &mut self.ending {
            None => self.install.progress.fraction(),
            Some(Ending::In { flash, .. }) => {
                if self.fall >= 1.0 {
                    *flash += dt;
                }
                1.0
            }
            Some(Ending::Out(_)) => {
                self.fall = (self.fall - dt * 0.8).max(0.0);
                0.0
            }
        };
        if goal > self.fall {
            // Downloads come in bursts and falling should not. It also takes a few seconds even
            // when there is nothing to download.
            let speed = ((goal - self.fall) * 3.0).clamp(0.08, 0.4);
            self.fall = (self.fall + speed * dt).min(goal);
        }
        let over = match &self.ending {
            None => false,
            Some(Ending::In { flash, .. }) => *flash > WHITE_OUT + FADE,
            // The page has to finish being swallowed before it can come back
            Some(Ending::Out(_)) => self.fall <= 0.0 && self.age > SWALLOW,
        };
        if !over {
            return None;
        }
        self.fall = 0.0;
        Some(match self.ending.take()? {
            Ending::In { game, .. } => Outcome::Ready(game),
            Ending::Out(Ok(game)) => Outcome::Repaired(game.repaired),
            Ending::Out(Err(Error::Cancelled)) => Outcome::Cancelled,
            Ending::Out(Err(e)) => Outcome::Failed(e),
        })
    }

    pub fn cancel(&mut self) {
        if self.can_cancel() {
            self.install.progress.cancel();
            // Don't wait for slow connections to notice
            self.ending = Some(Ending::Out(Err(Error::Cancelled)));
        }
    }

    pub fn can_cancel(&self) -> bool {
        self.ending.is_none()
    }

    /// How far the camera has fallen and how bright the flash is, both from 0 to 1.
    pub fn picture(&self) -> (f32, f32) {
        match &self.ending {
            Some(Ending::In { flash, .. }) if *flash > WHITE_OUT => {
                let left = 1.0 - (flash - WHITE_OUT) / FADE;
                (0.0, left.max(0.0).powi(2))
            }
            Some(Ending::In { flash, .. }) => (self.fall, (flash / 0.9).min(1.0).powi(2)),
            _ => (self.fall, 0.0),
        }
    }

    /// The big and small words in the middle of the hole.
    pub fn words(&self) -> Option<(String, String)> {
        let small = match &self.ending {
            Some(Ending::In { flash, .. }) if *flash > 0.0 => return None,
            Some(Ending::Out(_)) => return None,
            Some(Ending::In { .. }) => "Ready".into(),
            None => match self.install.progress.stage() {
                Stage::Finding => "Looking for files".into(),
                Stage::Checking => "Checking files".into(),
                Stage::Downloading => {
                    let (done, total) = self.install.progress.bytes();
                    let mega = |bytes: u64| bytes.div_ceil(1_000_000);
                    format!("{} of {} MB", mega(done), mega(total))
                }
                Stage::Finishing => "Nearly there".into(),
            },
        };
        Some((format!("{}%", (self.fall * 100.0) as u32), small))
    }
}
