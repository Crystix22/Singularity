//! Mojang's own builds of Java. Each version of Minecraft says which one it wants.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::files::{File, Hash, inside};
use crate::web::Web;
use crate::{Error, Progress, Result};

const LIST: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";
const PLATFORM: &str = "windows-x64";

type List = HashMap<String, HashMap<String, Vec<Build>>>;

#[derive(Deserialize)]
struct Build {
    manifest: Download,
}

#[derive(Deserialize)]
struct Manifest {
    files: HashMap<String, Item>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Item {
    File {
        downloads: Downloads,
    },
    /// Folders appear when a file needs them, and Windows builds have no links.
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct Downloads {
    raw: Download,
}

#[derive(Deserialize)]
struct Download {
    url: String,
    sha1: String,
    size: u64,
}

pub struct Java {
    pub folder: PathBuf,
    pub files: Vec<File>,
}

impl Download {
    fn at(self, path: PathBuf) -> File {
        File {
            url: self.url,
            path,
            hash: Hash::Sha1(self.sha1),
            size: Some(self.size),
        }
    }
}

pub fn find(
    web: &Web,
    root: &Path,
    temp: &Path,
    component: &str,
    progress: &Progress,
) -> Result<Java> {
    let all = root.join("java");
    let day = Duration::from_secs(24 * 3600);
    let mut list: List = web.list(LIST, &all.join("java.json"), day, progress)?;
    let build = list
        .get_mut(PLATFORM)
        .and_then(|builds| builds.get_mut(component))
        .and_then(Vec::pop)
        .ok_or_else(|| Error::Odd(format!("Mojang has no Java called {component}.")))?;
    // Every build gets its own folder, so an update never mixes with the old files
    let short = build.manifest.sha1.get(..8).unwrap_or_default();
    let name = format!("{component}-{short}");
    let folder = inside(&all, &name)?;
    let list = build.manifest.at(inside(&all, &format!("{name}.json"))?);
    let manifest: Manifest = web.document(&list, temp, progress)?;
    let mut files = Vec::new();
    for (path, item) in manifest.files {
        if let Item::File { downloads } = item {
            files.push(downloads.raw.at(inside(&folder, &path)?));
        }
    }
    Ok(Java { folder, files })
}

impl Java {
    pub fn program(&self) -> PathBuf {
        self.folder.join("bin").join("javaw.exe")
    }

    /// Removes older builds of the same Java. One that is still running is left for next time.
    pub fn remove_old(&self) {
        let (Some(all), Some(name)) = (self.folder.parent(), self.folder.file_name()) else {
            return;
        };
        let name = name.to_string_lossy();
        let Some((component, _)) = name.rsplit_once('-') else {
            return;
        };
        for entry in fs::read_dir(all).into_iter().flatten().flatten() {
            let other = entry.file_name().to_string_lossy().into_owned();
            let stem = other.trim_end_matches(".json");
            let same_kind = stem
                .rsplit_once('-')
                .is_some_and(|(c, hash)| c == component && hash.len() == 8);
            if !same_kind || stem == name {
                continue;
            }
            if other.ends_with(".json") {
                let _ = fs::remove_file(entry.path());
            } else {
                // Windows won't rename a folder with a running program in it
                let bin = all.join(format!("{stem}.old"));
                if fs::rename(entry.path(), &bin).is_ok() {
                    let _ = fs::remove_dir_all(bin);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_older_builds_of_the_same_java_are_removed() {
        let all = std::env::temp_dir().join(format!("singularity-java-{}", crate::files::unique()));
        let make = |name: &str| fs::create_dir_all(all.join(name).join("bin")).unwrap();
        let keep = [
            "java-runtime-gamma-22222222",
            "java-runtime-gamma-snapshot-11111111",
            "java-runtime-beta-11111111",
        ];
        keep.iter().for_each(|name| make(name));
        make("java-runtime-gamma-11111111");
        fs::write(all.join("java-runtime-gamma-11111111.json"), "{}").unwrap();
        fs::write(all.join("java.json"), "{}").unwrap();
        let java = Java {
            folder: all.join(keep[0]),
            files: Vec::new(),
        };
        java.remove_old();
        assert!(keep.iter().all(|name| all.join(name).exists()));
        assert_eq!(fs::read_dir(&all).unwrap().count(), keep.len() + 1);
        fs::remove_dir_all(all).unwrap();
    }
}
