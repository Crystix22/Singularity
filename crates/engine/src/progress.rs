//! How far along an install is, shared between the workers and the window.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering::Relaxed};

use crate::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Asking Mojang, Fabric and Modrinth what is needed.
    Finding,
    /// Looking at the files already here.
    Checking,
    Downloading,
    Finishing,
}

/// Counts bytes for the current stage.
#[derive(Default)]
pub struct Progress {
    stage: AtomicU8,
    done: AtomicU64,
    total: AtomicU64,
    /// Checking reads every byte, so it takes much longer.
    full_check: AtomicBool,
    cancelled: AtomicBool,
}

impl Progress {
    pub fn stage(&self) -> Stage {
        match self.stage.load(Relaxed) {
            0 => Stage::Finding,
            1 => Stage::Checking,
            2 => Stage::Downloading,
            _ => Stage::Finishing,
        }
    }

    /// Bytes done and in total for this stage.
    pub fn bytes(&self) -> (u64, u64) {
        let total = self.total.load(Relaxed);
        (self.done.load(Relaxed).min(total), total)
    }

    /// The whole install, from 0 to 1.
    pub fn fraction(&self) -> f32 {
        let (done, total) = self.bytes();
        let part = if total == 0 {
            0.0
        } else {
            (done as f64 / total as f64) as f32
        };
        let checked = if self.full_check.load(Relaxed) {
            0.6
        } else {
            0.06
        };
        match self.stage() {
            Stage::Finding => 0.0,
            Stage::Checking => 0.02 + (checked - 0.02) * part,
            Stage::Downloading => checked + (0.98 - checked) * part,
            Stage::Finishing => 0.98,
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Relaxed)
    }

    /// Fails once the install has been cancelled.
    pub(crate) fn check(&self) -> Result<()> {
        if self.is_cancelled() {
            Err(Error::Cancelled)
        } else {
            Ok(())
        }
    }

    pub fn begin(&self, stage: Stage, total: u64) {
        self.done.store(0, Relaxed);
        self.total.store(total, Relaxed);
        self.stage.store(stage as u8, Relaxed);
    }

    pub fn add(&self, bytes: u64) {
        self.done.fetch_add(bytes, Relaxed);
    }

    /// For bytes that turned out to be no good.
    pub(crate) fn take_back(&self, bytes: u64) {
        self.done.fetch_sub(bytes, Relaxed);
    }

    pub(crate) fn set_full_check(&self, on: bool) {
        self.full_check.store(on, Relaxed);
    }
}
