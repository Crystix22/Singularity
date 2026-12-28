//! Picks the mods for each setup and finds them on Modrinth.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::files::{self, File, Hash, each, inside};
use crate::web::{self, Web};
use crate::{Error, Progress, Result};

const API: &str = "https://api.modrinth.com/v2";
const FABRIC_API: &str = "P7dR8mSH";
const SODIUM: &str = "AANobbMI";
const IRIS: &str = "YL57xq9U";

/// Mods that make the game faster without changing how it plays. Not every one exists for every
/// version, and the ones that don't are left out.
const FASTER: [(&str, &str); 8] = [
    (FABRIC_API, "Fabric API"),
    ("gvQqBUqZ", "Lithium"),
    ("uXXizFIs", "FerriteCore"),
    ("NNAgCjsB", "Entity Culling"),
    ("5ZwdcRci", "ImmediatelyFast"),
    ("LQ3K71Q1", "Dynamic FPS"),
    ("H8CaAYZC", "Starlight"),
    ("hvFnDODi", "LazyDFU"),
];
/// Does the same job as Starlight on versions too old for that.
const PHOSPHOR: &str = "hEOCdOgW";
const STARLIGHT: &str = "H8CaAYZC";

/// The newest Iris for these needs a Sodium that was never made for them.
const OLDER_IRIS: [(&str, &str); 2] = [("1.20", "1.6.4+1.20"), ("1.20.5", "1.7.0+1.20.5")];

/// Whether shaders work on this version. There is no Iris for the oldest two.
pub fn has_shaders(minecraft: &str) -> bool {
    !matches!(minecraft, "1.16.3" | "1.16.4")
}

#[derive(Clone, Debug, Deserialize)]
struct Release {
    id: String,
    project_id: String,
    version_number: String,
    version_type: String,
    /// Always written the same way, so later dates sort after earlier ones.
    date_published: String,
    game_versions: Vec<String>,
    #[serde(default)]
    dependencies: Vec<Dependency>,
    files: Vec<Download>,
}

#[derive(Clone, Debug, Deserialize)]
struct Dependency {
    project_id: Option<String>,
    version_id: Option<String>,
    dependency_type: String,
}

#[derive(Clone, Debug, Deserialize)]
struct Download {
    url: String,
    filename: String,
    #[serde(default)]
    primary: bool,
    size: u64,
    hashes: Hashes,
}

#[derive(Clone, Debug, Deserialize)]
struct Hashes {
    sha512: String,
}

/// A chosen mod. Saved, so playing does not have to wait for Modrinth.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mod {
    project: String,
    version: String,
    url: String,
    filename: String,
    size: u64,
    sha512: String,
}

impl Mod {
    pub fn file(&self, root: &Path) -> Result<File> {
        let folder = inside(&root.join("mods"), &self.project)?;
        Ok(File {
            url: self.url.clone(),
            path: inside(&folder, &self.filename)?,
            hash: Hash::Sha512(self.sha512.clone()),
            size: Some(self.size),
        })
    }
}

impl Release {
    fn is_stable(&self) -> bool {
        self.version_type == "release"
    }

    fn into_mod(self) -> Result<Mod> {
        let main = self.files.iter().position(|f| f.primary).unwrap_or(0);
        let file = self
            .files
            .into_iter()
            .nth(main)
            .ok_or_else(|| Error::Odd(format!("Modrinth has no file for {}.", self.id)))?;
        Ok(Mod {
            project: self.project_id,
            version: self.version_number,
            url: file.url,
            filename: file.filename,
            size: file.size,
            sha512: file.hashes.sha512,
        })
    }
}

/// The newest finished release, or the newest of any kind if `unfinished` ones will do.
fn newest(mut releases: Vec<Release>, unfinished: bool) -> Option<Release> {
    releases.sort_by(|a, b| b.date_published.cmp(&a.date_published));
    let stable = releases.iter().position(Release::is_stable);
    let pick = stable.or(unfinished.then_some(0))?;
    (pick < releases.len()).then(|| releases.swap_remove(pick))
}

struct Finder<'a> {
    web: &'a Web,
    minecraft: &'a str,
    progress: &'a Progress,
}

impl Finder<'_> {
    fn releases(&self, project: &str) -> Result<Vec<Release>> {
        let url = format!(
            "{API}/project/{project}/version?loaders=%5B%22fabric%22%5D&game_versions=%5B%22{}%22%5D&include_changelog=false",
            self.minecraft
        );
        self.web.json(&url, self.progress)
    }

    /// Iris only works with the Sodium it was made for, so the two are picked together.
    fn iris_and_sodium(&self) -> Result<Option<(Release, Release)>> {
        let mut choices = self.releases(IRIS)?;
        if let Some((_, wanted)) = OLDER_IRIS.iter().find(|(v, _)| *v == self.minecraft) {
            choices.retain(|r| r.version_number == *wanted);
        }
        choices.sort_by(|a, b| {
            (b.is_stable(), &b.date_published).cmp(&(a.is_stable(), &a.date_published))
        });
        for iris in choices {
            let wanted = iris
                .dependencies
                .iter()
                .find(|d| d.project_id.as_deref() == Some(SODIUM))
                .and_then(|d| d.version_id.as_deref());
            let sodium = match wanted {
                Some(id) => {
                    let url = format!("{API}/version/{id}");
                    let sodium: Release = self.web.json(&url, self.progress)?;
                    if !sodium.game_versions.iter().any(|v| v == self.minecraft) {
                        continue;
                    }
                    Some(sodium)
                }
                None => newest(self.releases(SODIUM)?, true),
            };
            return Ok(sodium.map(|sodium| (iris, sodium)));
        }
        Ok(None)
    }

    fn pick(&self, shaders: bool) -> Result<Vec<Mod>> {
        let mut picked: HashMap<String, Release> = HashMap::new();
        let mut add = |release: Release| picked.insert(release.project_id.clone(), release);
        let with_shaders = if shaders {
            self.iris_and_sodium()?
        } else {
            None
        };
        if let Some((iris, sodium)) = with_shaders {
            add(iris);
            add(sodium);
        } else if let Some(sodium) = newest(self.releases(SODIUM)?, true) {
            add(sodium);
        }

        let found = Mutex::new(Vec::new());
        let projects: Vec<&str> = FASTER.iter().map(|m| m.0).chain([PHOSPHOR]).collect();
        each(&projects, |project| {
            if let Some(release) = newest(self.releases(project)?, false) {
                found.lock().unwrap().push(release);
            }
            Ok(())
        })?;
        for release in found.into_inner().unwrap() {
            picked.insert(release.project_id.clone(), release);
        }
        if picked.contains_key(STARLIGHT) {
            picked.remove(PHOSPHOR);
        }

        // Anything else those need. None do today, but an update could change that.
        for _ in 0..4 {
            let missing: Vec<String> = picked
                .values()
                .flat_map(|r| &r.dependencies)
                .filter(|d| d.dependency_type == "required")
                .filter_map(|d| d.project_id.clone())
                .filter(|id| !picked.contains_key(id))
                .collect();
            for id in missing {
                if let Some(release) = newest(self.releases(&id)?, true) {
                    picked.insert(id, release);
                }
            }
        }
        let mut mods: Vec<Mod> = picked
            .into_values()
            .map(Release::into_mod)
            .collect::<Result<_>>()?;
        mods.sort_by(|a, b| a.filename.cmp(&b.filename));
        Ok(mods)
    }
}

/// The mods for a version. Asks again once a day, so they stay up to date.
pub fn find(
    web: &Web,
    root: &Path,
    minecraft: &str,
    shaders: bool,
    progress: &Progress,
) -> Result<Vec<Mod>> {
    let setup = if shaders { "shaders" } else { "performance" };
    let saved = root.join("mods").join(format!("{minecraft}-{setup}.json"));
    if web::younger_than(&saved, Duration::from_secs(24 * 3600))
        && let Some(mods) = web::load(&saved)
    {
        return Ok(mods);
    }
    let finder = Finder {
        web,
        minecraft,
        progress,
    };
    match finder.pick(shaders) {
        Ok(mods) => {
            let bytes = serde_json::to_vec(&mods).map_err(|e| Error::Odd(e.to_string()))?;
            files::write(&saved, &bytes)?;
            Ok(mods)
        }
        Err(Error::Cancelled) => Err(Error::Cancelled),
        Err(e) => web::load(&saved).ok_or(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(id: &str, kind: &str, date: &str) -> Release {
        Release {
            id: id.into(),
            project_id: "p".into(),
            version_number: "1".into(),
            version_type: kind.into(),
            date_published: date.into(),
            game_versions: Vec::new(),
            dependencies: Vec::new(),
            files: Vec::new(),
        }
    }

    #[test]
    fn finished_releases_come_first() {
        let all = [
            release("old", "release", "2024-01-01T00:00:00Z"),
            release("new", "release", "2025-01-01T00:00:00Z"),
            release("beta", "beta", "2026-01-01T00:00:00Z"),
        ];
        assert_eq!(newest(all.to_vec(), true).unwrap().id, "new");
        assert_eq!(newest(all[2..].to_vec(), true).unwrap().id, "beta");
        assert!(newest(all[2..].to_vec(), false).is_none());
        assert!(newest(Vec::new(), true).is_none());
    }

    /// Asks Modrinth about every version and saves the answers, to check them against each other:
    /// `PICKS=some-folder cargo test -p singularity-engine every_version -- --ignored`
    #[test]
    #[ignore = "needs the internet"]
    fn every_version_has_its_mods() {
        let root = std::path::PathBuf::from(std::env::var("PICKS").unwrap());
        let (web, progress) = (Web::new(), Progress::default());
        // Modrinth allows 300 questions a minute, so only a few versions are done at a time
        let versions = std::env::var("VERSIONS").unwrap();
        for version in versions.split(' ') {
            for shaders in [false, true] {
                let mods = find(&web, &root, version, shaders, &progress).unwrap();
                let has = |id: &str| mods.iter().any(|m| m.project == id);
                assert!(has(SODIUM) && has(FABRIC_API), "{version} is missing mods");
                assert_eq!(has(IRIS), shaders && has_shaders(version), "{version}");
            }
        }
    }
}
