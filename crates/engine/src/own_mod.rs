//! Singularity's own mod. It travels inside the launcher, so the two always fit together.

use std::fs;
use std::path::{Path, PathBuf};

use sha1::{Digest, Sha1};

use crate::{Result, files};

// FOR_26, the mod for Minecraft 26, or None when it was not built
include!(concat!(env!("OUT_DIR"), "/own_mod.rs"));

fn jar(minecraft: &str) -> Option<&'static [u8]> {
    // Only versions it has been tested on
    (minecraft == "26.4.1").then_some(FOR_26).flatten()
}

/// Puts the mod on the disk and says where, if there is one for this version.
pub fn place(root: &Path, minecraft: &str) -> Result<Option<PathBuf>> {
    let Some(bytes) = jar(minecraft) else {
        return Ok(None);
    };
    let folder = root.join("mods").join("singularity");
    // A running game locks its jar, so an update gets a name of its own
    let hash: String = Sha1::digest(bytes)[..6]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let path = folder.join(format!("singularity-{hash}.jar"));
    if fs::read(&path).ok().as_deref() != Some(bytes) {
        files::write(&path, bytes)?;
    }
    for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
        if entry.path() != path {
            let _ = fs::remove_file(entry.path());
        }
    }
    Ok(Some(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_repaired_and_old_ones_are_removed() {
        let root = std::env::temp_dir().join(format!("singularity-own-{}", std::process::id()));
        assert!(place(&root, "1.21.11").unwrap().is_none());
        // Without the mod built there is nothing else to check
        if let Some(path) = place(&root, "26.4.1").unwrap() {
            let old = path.with_file_name("singularity-old.jar");
            fs::write(&old, "old").unwrap();
            fs::write(&path, "damaged").unwrap();
            assert_eq!(place(&root, "26.4.1").unwrap(), Some(path.clone()));
            assert_eq!(fs::read(&path).unwrap(), FOR_26.unwrap());
            assert!(!old.exists());
        }
        let _ = fs::remove_dir_all(&root);
    }
}
