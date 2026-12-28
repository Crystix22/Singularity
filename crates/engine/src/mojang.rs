//! Mojang's lists: which versions there are, and what each one is made of.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::files::{File, Hash, inside};
use crate::web::Web;
use crate::{Error, Progress, Result};

const VERSIONS: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const ASSETS: &str = "https://resources.download.minecraft.net";
/// We only run on Windows 10 (1803) or newer, so this is all a rule about versions needs to know.
const WINDOWS: [u32; 3] = [10, 0, 17134];

#[derive(Deserialize)]
struct Manifest {
    versions: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    url: String,
    sha1: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub main_class: String,
    pub arguments: Arguments,
    pub java_version: JavaVersion,
    asset_index: AssetIndex,
    downloads: Downloads,
    libraries: Vec<Library>,
    logging: Option<Logging>,
}

#[derive(Debug, Deserialize)]
pub struct Arguments {
    pub game: Vec<Argument>,
    pub jvm: Vec<Argument>,
    /// Memory settings Mojang suggests. Only newer versions have them.
    #[serde(default, rename = "default-user-jvm")]
    pub memory: Vec<Argument>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Argument {
    Plain(String),
    Ruled {
        #[serde(default)]
        rules: Vec<Rule>,
        value: Words,
    },
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Words {
    One(String),
    Many(Vec<String>),
}

#[derive(Debug, Deserialize)]
pub struct Rule {
    action: String,
    #[serde(default)]
    os: Os,
    #[serde(default)]
    features: BTreeMap<String, bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Os {
    name: Option<String>,
    arch: Option<String>,
    version: Option<String>,
    #[serde(default)]
    version_range: Range,
}

#[derive(Debug, Default, Deserialize)]
struct Range {
    min: Option<String>,
    max: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct JavaVersion {
    pub component: String,
}

#[derive(Debug, Deserialize)]
struct AssetIndex {
    id: String,
    #[serde(flatten)]
    file: Download,
}

#[derive(Debug, Deserialize)]
struct Downloads {
    client: Download,
}

#[derive(Debug, Deserialize)]
struct Download {
    url: String,
    sha1: String,
    size: u64,
}

#[derive(Debug, Deserialize)]
struct Library {
    name: String,
    #[serde(default)]
    downloads: LibraryDownloads,
    #[serde(default)]
    rules: Vec<Rule>,
    /// Old versions keep their DLLs in an extra file that has to be unpacked.
    #[serde(default)]
    natives: HashMap<String, String>,
}

#[derive(Debug, Default, Deserialize)]
struct LibraryDownloads {
    artifact: Option<Artifact>,
    #[serde(default)]
    classifiers: HashMap<String, Artifact>,
}

#[derive(Debug, Deserialize)]
struct Artifact {
    path: String,
    #[serde(flatten)]
    file: Download,
}

#[derive(Debug, Deserialize)]
struct Logging {
    client: Option<LoggingClient>,
}

#[derive(Debug, Deserialize)]
struct LoggingClient {
    argument: String,
    file: LoggingFile,
}

#[derive(Debug, Deserialize)]
struct LoggingFile {
    id: String,
    #[serde(flatten)]
    file: Download,
}

#[derive(Deserialize)]
struct Assets {
    objects: HashMap<String, Asset>,
}

#[derive(Deserialize)]
struct Asset {
    hash: String,
    size: u64,
}

impl Download {
    fn at(&self, path: PathBuf) -> File {
        File {
            url: self.url.clone(),
            path,
            hash: Hash::Sha1(self.sha1.clone()),
            size: Some(self.size),
        }
    }
}

/// Whether something is meant for this computer. `features` are the extras we want.
fn allowed(rules: &[Rule], features: &[&str]) -> bool {
    let mut allowed = rules.is_empty();
    for rule in rules {
        let wanted = |(name, on): (&String, &bool)| features.contains(&name.as_str()) == *on;
        if rule.os.is_this_one() && rule.features.iter().all(wanted) {
            allowed = rule.action == "allow";
        }
    }
    allowed
}

impl Os {
    fn is_this_one(&self) -> bool {
        let number = |version: &String| -> Vec<u32> {
            version.split('.').map(|n| n.parse().unwrap_or(0)).collect()
        };
        let this = WINDOWS.as_slice();
        self.name.as_ref().is_none_or(|name| name == "windows")
            // Every Java we download is 64-bit
            && self.arch.as_ref().is_none_or(|arch| arch != "x86")
            // The only pattern Mojang uses is "^10\\."
            && self.version.as_ref().is_none_or(|v| v.starts_with("^10"))
            && self.version_range.min.as_ref().is_none_or(|v| this >= number(v).as_slice())
            && self.version_range.max.as_ref().is_none_or(|v| this < number(v).as_slice())
    }
}

/// The arguments meant for this computer.
pub fn words<'a>(arguments: &'a [Argument], features: &[&str]) -> Vec<&'a str> {
    let mut all = Vec::new();
    for argument in arguments {
        match argument {
            Argument::Plain(word) => all.push(word.as_str()),
            Argument::Ruled { rules, value } if allowed(rules, features) => match value {
                Words::One(word) => all.push(word),
                Words::Many(words) => all.extend(words.iter().map(String::as_str)),
            },
            Argument::Ruled { .. } => {}
        }
    }
    all
}

/// "org.ow2.asm:asm:9.10" without its version, to spot two copies of the same library.
pub fn library_key(name: &str) -> String {
    let mut parts: Vec<&str> = name.split(':').collect();
    if parts.len() > 2 {
        parts.remove(2);
    }
    parts.join(":")
}

/// Finds out what `id` is made of.
pub fn version(
    web: &Web,
    root: &Path,
    temp: &Path,
    id: &str,
    progress: &Progress,
) -> Result<Version> {
    let saved = root.join("versions").join("versions.json");
    let hour = Duration::from_secs(3600);
    let manifest: Manifest = web.list(VERSIONS, &saved, hour, progress)?;
    let entry = manifest
        .versions
        .into_iter()
        .find(|v| v.id == id)
        .ok_or_else(|| Error::Odd(format!("Mojang doesn't list Minecraft {id}.")))?;
    let file = File {
        path: root.join("versions").join(id).join(format!("{id}.json")),
        url: entry.url,
        hash: Hash::Sha1(entry.sha1),
        size: None,
    };
    web.document(&file, temp, progress)
}

impl Version {
    /// The game itself.
    pub fn client(&self, root: &Path) -> File {
        let folder = root.join("versions").join(&self.id);
        self.downloads
            .client
            .at(folder.join(format!("{}.jar", self.id)))
    }

    /// Libraries Java has to load, with their names.
    pub fn libraries(&self, root: &Path) -> Result<Vec<(String, File)>> {
        self.wanted()
            .filter_map(|library| {
                let artifact = library.downloads.artifact.as_ref()?;
                Some(
                    artifact
                        .at(root)
                        .map(|file| (library_key(&library.name), file)),
                )
            })
            .collect()
    }

    /// Files with DLLs that have to be unpacked. Newer versions unpack their own.
    pub fn natives(&self, root: &Path) -> Result<Vec<File>> {
        self.wanted()
            .filter_map(|library| {
                let name = library.natives.get("windows")?.replace("${arch}", "64");
                Some(library.downloads.classifiers.get(&name)?.at(root))
            })
            .collect()
    }

    fn wanted(&self) -> impl Iterator<Item = &Library> {
        self.libraries.iter().filter(|l| allowed(&l.rules, &[]))
    }

    /// The settings file for the game's log and the argument that points to it. Old versions need
    /// this one to be safe from the Log4Shell attack.
    pub fn logging(&self, root: &Path) -> Result<Option<(File, String)>> {
        let Some(client) = self.logging.as_ref().and_then(|l| l.client.as_ref()) else {
            return Ok(None);
        };
        let path = inside(&root.join("assets").join("log_configs"), &client.file.id)?;
        let argument = client.argument.replace("${path}", &path.to_string_lossy());
        Ok(Some((client.file.file.at(path), argument)))
    }

    pub fn asset_index(&self) -> &str {
        &self.asset_index.id
    }

    /// Sounds, languages and so on.
    pub fn assets(
        &self,
        web: &Web,
        root: &Path,
        temp: &Path,
        progress: &Progress,
    ) -> Result<Vec<File>> {
        let folder = root.join("assets");
        let name = format!("{}.json", self.asset_index.id);
        let index = self
            .asset_index
            .file
            .at(inside(&folder.join("indexes"), &name)?);
        let assets: Assets = web.document(&index, temp, progress)?;
        let objects = folder.join("objects");
        let file = |asset: Asset| {
            let start = asset.hash.get(..2).unwrap_or_default();
            let path = format!("{start}/{}", asset.hash);
            Ok(File {
                url: format!("{ASSETS}/{path}"),
                path: inside(&objects, &path)?,
                hash: Hash::Sha1(asset.hash),
                size: Some(asset.size),
            })
        };
        assets.objects.into_values().map(file).collect()
    }
}

impl Artifact {
    fn at(&self, root: &Path) -> Result<File> {
        Ok(self.file.at(inside(&root.join("libraries"), &self.path)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(json: &str) -> Vec<Rule> {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn rules_pick_what_this_computer_needs() {
        for (yes, json) in [
            (true, "[]"),
            (
                true,
                r#"[{"action":"allow"},{"action":"disallow","os":{"name":"osx"}}]"#,
            ),
            (false, r#"[{"action":"allow","os":{"name":"osx"}}]"#),
            (false, r#"[{"action":"allow","os":{"arch":"x86"}}]"#),
            (
                true,
                r#"[{"action":"allow","os":{"name":"windows","version":"^10\\."}}]"#,
            ),
            (
                true,
                r#"[{"action":"allow","os":{"name":"windows","versionRange":{"min":"10.0.17134"}}}]"#,
            ),
            (
                false,
                r#"[{"action":"allow","os":{"name":"windows","versionRange":{"max":"10.0.17134"}}}]"#,
            ),
            (
                false,
                r#"[{"action":"allow","features":{"is_demo_user":true}}]"#,
            ),
        ] {
            assert_eq!(allowed(&rules(json), &[]), yes, "{json}");
        }
        let demo = rules(r#"[{"action":"allow","features":{"is_demo_user":true}}]"#);
        assert!(allowed(&demo, &["is_demo_user"]));
    }

    #[test]
    fn library_names_ignore_the_version_only() {
        assert_eq!(library_key("org.ow2.asm:asm:9.6"), "org.ow2.asm:asm");
        assert_eq!(
            library_key("org.lwjgl:lwjgl:3.3.1:natives-windows"),
            "org.lwjgl:lwjgl:natives-windows"
        );
    }
}
