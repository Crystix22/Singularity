//! What can go wrong, in words anyone can follow.

use std::fmt::{self, Display, Formatter};
use std::io;
use std::path::Path;

#[derive(Debug)]
pub enum Error {
    Cancelled,
    /// No answer, or the connection kept dropping.
    Offline(&'static str),
    /// The server answered, but with an error.
    Refused(&'static str, u16),
    /// Kept arriving with the wrong contents.
    Damaged(String),
    Disk(String, io::Error),
    /// Something was not in the format we know.
    Odd(String),
}

impl Error {
    pub(crate) fn disk(path: &Path, error: io::Error) -> Self {
        Self::Disk(path.display().to_string(), error)
    }

    pub(crate) fn worth_retrying(&self) -> bool {
        match self {
            Self::Offline(_) | Self::Damaged(_) => true,
            Self::Refused(_, status) => matches!(status, 408 | 429 | 500..),
            Self::Cancelled | Self::Disk(..) | Self::Odd(_) => false,
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => write!(f, "Cancelled."),
            Self::Offline(site) => write!(
                f,
                "Couldn't reach {site}. Check your internet connection, then press Play to carry on."
            ),
            Self::Refused(site, status) => write!(
                f,
                "{site} is having problems (error {status}). Try again in a few minutes."
            ),
            Self::Damaged(file) => write!(
                f,
                "{file} keeps arriving damaged. Try again, or try another internet connection."
            ),
            Self::Disk(_, e) if e.kind() == io::ErrorKind::StorageFull => write!(
                f,
                "The disk is full. Free up some space, then press Play to carry on."
            ),
            Self::Disk(path, e) => write!(f, "Couldn't save {path}: {e}"),
            Self::Odd(what) => write!(f, "{what}"),
        }
    }
}

impl std::error::Error for Error {}

/// Who runs the server behind a web address.
pub(crate) fn site(url: &str) -> &'static str {
    let host = url.split('/').nth(2).unwrap_or_default();
    if host.ends_with("fabricmc.net") {
        "Fabric"
    } else if host.ends_with("modrinth.com") {
        "Modrinth"
    } else if host.ends_with("mojang.com") || host.ends_with("minecraft.net") {
        "Mojang"
    } else {
        "the server"
    }
}
