//! The Fabric mod loader.

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::files::{self, File, Hash, inside};
use crate::mojang::library_key;
use crate::web::{self, Web};
use crate::{Error, Progress, Result};

const META: &str = "https://meta.fabricmc.net/v2/versions/loader";

#[derive(Deserialize)]
struct Entry {
    loader: Loader,
}

#[derive(Deserialize)]
struct Loader {
    version: String,
    stable: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    main_class: String,
    arguments: Arguments,
    libraries: Vec<Library>,
}

#[derive(Deserialize)]
struct Arguments {
    #[serde(default)]
    jvm: Vec<String>,
}

#[derive(Deserialize)]
struct Library {
    name: String,
    url: String,
    sha1: Option<String>,
    size: Option<u64>,
}

/// What Fabric adds to a version of Minecraft. Saved, so playing does not have to wait for it.
#[derive(Serialize, Deserialize)]
pub struct Fabric {
    pub main_class: String,
    pub jvm: Vec<String>,
    libraries: Vec<Saved>,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    key: String,
    path: String,
    url: String,
    sha1: String,
    size: Option<u64>,
}

/// "net.fabricmc:fabric-loader:0.20.1" becomes "net/fabricmc/fabric-loader/0.20.1/fabric-loader-0.20.1.jar".
fn maven_path(name: &str) -> Result<String> {
    let parts: Vec<&str> = name.split(':').collect();
    let (group, artifact, version, extra) = match parts[..] {
        [group, artifact, version] => (group, artifact, version, String::new()),
        [group, artifact, version, extra] => (group, artifact, version, format!("-{extra}")),
        _ => return Err(Error::Odd(format!("Not a library name: {name}"))),
    };
    let group = group.replace('.', "/");
    Ok(format!(
        "{group}/{artifact}/{version}/{artifact}-{version}{extra}.jar"
    ))
}

pub fn find(web: &Web, root: &Path, minecraft: &str, progress: &Progress) -> Result<Fabric> {
    let saved = root.join("fabric").join(format!("{minecraft}.json"));
    if web::younger_than(&saved, Duration::from_secs(24 * 3600))
        && let Some(fabric) = web::load(&saved)
    {
        return Ok(fabric);
    }
    match ask(web, minecraft, progress) {
        Ok(fabric) => {
            let bytes = serde_json::to_vec(&fabric).map_err(|e| Error::Odd(e.to_string()))?;
            files::write(&saved, &bytes)?;
            Ok(fabric)
        }
        Err(Error::Cancelled) => Err(Error::Cancelled),
        Err(e) => web::load(&saved).ok_or(e),
    }
}

fn ask(web: &Web, minecraft: &str, progress: &Progress) -> Result<Fabric> {
    // Newest first
    let loaders: Vec<Entry> = web.json(&format!("{META}/{minecraft}"), progress)?;
    let loader = loaders
        .iter()
        .find(|e| e.loader.stable)
        .or(loaders.first())
        .ok_or_else(|| Error::Odd(format!("There is no Fabric for Minecraft {minecraft}.")))?;
    let url = format!("{META}/{minecraft}/{}/profile/json", loader.loader.version);
    let profile: Profile = web.json(&url, progress)?;
    let mut libraries = Vec::new();
    for library in profile.libraries {
        let path = maven_path(&library.name)?;
        let url = format!("{}/{path}", library.url.trim_end_matches('/'));
        let sha1 = match library.sha1 {
            Some(sha1) => sha1,
            // Fabric leaves its own files out of the list, but publishes the hash next to them
            None => String::from_utf8_lossy(&web.read(&format!("{url}.sha1"), progress)?)
                .trim()
                .to_owned(),
        };
        libraries.push(Saved {
            key: library_key(&library.name),
            path,
            url,
            sha1,
            size: library.size,
        });
    }
    Ok(Fabric {
        main_class: profile.main_class,
        jvm: profile.arguments.jvm,
        libraries,
    })
}

impl Fabric {
    pub fn libraries(&self, root: &Path) -> Result<Vec<(String, File)>> {
        let folder = root.join("libraries");
        let file = |library: &Saved| {
            Ok((
                library.key.clone(),
                File {
                    url: library.url.clone(),
                    path: inside(&folder, &library.path)?,
                    hash: Hash::Sha1(library.sha1.clone()),
                    size: library.size,
                },
            ))
        };
        self.libraries.iter().map(file).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_names_become_paths() {
        assert_eq!(
            maven_path("net.fabricmc:sponge-mixin:0.17.5+mixin.0.8.7").unwrap(),
            "net/fabricmc/sponge-mixin/0.17.5+mixin.0.8.7/sponge-mixin-0.17.5+mixin.0.8.7.jar"
        );
        assert_eq!(maven_path("a.b:c:1:d").unwrap(), "a/b/c/1/c-1-d.jar");
        assert!(maven_path("nonsense").is_err());
    }
}
