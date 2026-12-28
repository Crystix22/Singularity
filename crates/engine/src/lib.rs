//! Everything needed to get a version of Minecraft ready to play: the game, Java, Fabric and mods.
//!
//! [`start`] does the work in the background. Files come from Mojang, Fabric and Modrinth, are
//! checked against the hashes those publish, and are only downloaded when missing or damaged.
//! Our own mod is the exception: it travels inside the launcher.

mod error;
mod fabric;
mod files;
mod install;
mod java;
mod launch;
mod modrinth;
mod mojang;
mod own_mod;
mod progress;
mod web;

pub use error::Error;
pub use install::{Install, Order, Setup, start};
pub use launch::{Game, Player};
pub use modrinth::has_shaders;
pub use progress::{Progress, Stage};

type Result<T> = std::result::Result<T, Error>;
