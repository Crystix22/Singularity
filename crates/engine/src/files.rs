//! Files we want to have, and checking the ones already here.

use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::thread;

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use sha2::Sha512;

use crate::progress::{Progress, Stage};
use crate::web::Web;
use crate::{Error, Result};

/// Downloads at the same time. Most files are tiny, so this matters more than raw speed.
const WORKERS: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hash {
    Sha1(String),
    Sha512(String),
}

pub enum Hasher {
    Sha1(Sha1),
    Sha512(Sha512),
}

impl Hash {
    pub fn hasher(&self) -> Hasher {
        match self {
            Self::Sha1(_) => Hasher::Sha1(Sha1::new()),
            Self::Sha512(_) => Hasher::Sha512(Sha512::new()),
        }
    }

    pub fn matches(&self, hasher: Hasher) -> bool {
        let (Self::Sha1(wanted) | Self::Sha512(wanted)) = self;
        hasher.finish().eq_ignore_ascii_case(wanted)
    }
}

impl Hasher {
    pub fn update(&mut self, bytes: &[u8]) {
        match self {
            Self::Sha1(h) => h.update(bytes),
            Self::Sha512(h) => h.update(bytes),
        }
    }

    fn finish(self) -> String {
        let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect();
        match self {
            Self::Sha1(h) => hex(&h.finalize()),
            Self::Sha512(h) => hex(&h.finalize()),
        }
    }
}

/// A file from the internet and where it belongs.
#[derive(Clone, Debug)]
pub struct File {
    pub url: String,
    pub path: PathBuf,
    pub hash: Hash,
    /// Fabric does not say how big some of its files are.
    pub size: Option<u64>,
}

impl File {
    pub fn name(&self) -> String {
        let name = self.path.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    /// Whether the file is here and in one piece. Normally the size is enough to tell, because
    /// files only ever get their real name once they have been checked.
    pub fn is_good(&self, full_check: bool, progress: &Progress) -> bool {
        let Ok(info) = fs::metadata(&self.path) else {
            return false;
        };
        let right_size = self.size.is_none_or(|size| size == info.len());
        right_size && (!(full_check || self.size.is_none()) || self.hash_matches(progress))
    }

    fn hash_matches(&self, progress: &Progress) -> bool {
        let Ok(mut file) = fs::File::open(&self.path) else {
            return false;
        };
        let mut hasher = self.hash.hasher();
        let mut buffer = vec![0; 128 * 1024];
        loop {
            match file.read(&mut buffer) {
                Ok(0) => return self.hash.matches(hasher),
                Ok(n) => hasher.update(&buffer[..n]),
                Err(_) => return false,
            }
            if progress.is_cancelled() {
                return false;
            }
        }
    }
}

/// Checks what is here and downloads the rest. Returns how many had to be downloaded.
pub fn sync(
    web: &Web,
    files: Vec<File>,
    temp: &Path,
    full_check: bool,
    progress: &Progress,
) -> Result<usize> {
    let mut seen = HashSet::new();
    let files: Vec<File> = files
        .into_iter()
        .filter(|f| seen.insert(f.path.clone()))
        .collect();
    let total = |files: &[File]| files.iter().filter_map(|f| f.size).sum();

    progress.set_full_check(full_check);
    progress.begin(Stage::Checking, total(&files));
    let missing = Mutex::new(Vec::new());
    each(&files, |file| {
        progress.check()?;
        if !file.is_good(full_check, progress) {
            missing.lock().unwrap().push(file.clone());
        }
        progress.add(file.size.unwrap_or(0));
        Ok(())
    })?;
    progress.check()?;

    let mut missing = missing.into_inner().unwrap();
    // Big ones first, so the end is not spent waiting for one last large file
    missing.sort_by_key(|f| std::cmp::Reverse(f.size));
    progress.begin(Stage::Downloading, total(&missing));
    each(&missing, |file| web.download(file, temp, progress))?;
    Ok(missing.len())
}

/// Does `work` for every item on several threads. Stops at the first error and returns it.
pub fn each<T: Sync>(items: &[T], work: impl Fn(&T) -> Result<()> + Sync) -> Result<()> {
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let error = Mutex::new(None);
    thread::scope(|scope| {
        for _ in 0..WORKERS.min(items.len()) {
            scope.spawn(|| {
                while !failed.load(Relaxed)
                    && let Some(item) = items.get(next.fetch_add(1, Relaxed))
                {
                    if let Err(e) = work(item) {
                        failed.store(true, Relaxed);
                        error.lock().unwrap().get_or_insert(e);
                    }
                }
            });
        }
    });
    error.into_inner().unwrap().map_or(Ok(()), Err)
}

/// Adds a path that came from the internet to a folder, as long as it stays inside that folder.
pub fn inside(folder: &Path, path: &str) -> Result<PathBuf> {
    let relative = Path::new(path);
    let safe = !path.is_empty()
        && !path.contains(':')
        && relative
            .components()
            .all(|c| matches!(c, Component::Normal(_)));
    if safe {
        // Rebuilt from its parts so the slashes match the rest of the path
        Ok(folder.join(relative.components().collect::<PathBuf>()))
    } else {
        Err(Error::Odd(format!("Not a safe file name: {path}")))
    }
}

pub fn create_folder(path: &Path) -> Result<()> {
    fs::create_dir_all(path).map_err(|e| Error::disk(path, e))
}

/// Writes a small file so that it is never left half finished.
pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(folder) = path.parent() {
        create_folder(folder)?;
    }
    let part = path.with_extension(format!("part-{}", unique()));
    fs::write(&part, bytes)
        .and_then(|()| fs::rename(&part, path))
        .map_err(|e| {
            let _ = fs::remove_file(&part);
            Error::disk(path, e)
        })
}

/// A number nothing else is using, for temporary file names.
pub fn unique() -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    format!("{}-{}", std::process::id(), NEXT.fetch_add(1, Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_cannot_leave_their_folder() {
        let folder = Path::new("libraries");
        assert_eq!(
            inside(folder, "org/lwjgl/a.jar").unwrap(),
            folder.join("org").join("lwjgl").join("a.jar")
        );
        for bad in [
            "",
            "../a",
            "a/../../b",
            "/etc/a",
            "C:/a",
            "C:a",
            "\\\\x\\y\\z",
            "a.jar:hidden",
        ] {
            assert!(inside(folder, bad).is_err(), "allowed {bad:?}");
        }
    }
}
