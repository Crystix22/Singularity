//! Gets one version of the game ready, in the background.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;
use std::time::Duration;

use zip::ZipArchive;

use crate::files::{self, File, create_folder, inside};
use crate::java::Java;
use crate::mojang::{self, Version};
use crate::progress::{Progress, Stage};
use crate::web::{self, Web};
use crate::{Error, Game, Result, fabric, java, modrinth, own_mod};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setup {
    Performance,
    Shaders,
    Vanilla,
}

#[derive(Clone, Debug)]
pub struct Order {
    /// Where everything is kept.
    pub root: PathBuf,
    pub minecraft: String,
    pub setup: Setup,
    /// The folder for this profile's worlds and settings.
    pub profile: String,
    /// Reads every file from start to end to find damage, instead of only looking at sizes.
    pub full_check: bool,
}

/// An install that is under way. Dropping it stops the install.
pub struct Install {
    pub progress: Arc<Progress>,
    result: Receiver<Result<Game>>,
}

impl Install {
    pub fn new(progress: Arc<Progress>, result: Receiver<Result<Game>>) -> Self {
        Self { progress, result }
    }

    /// The result, once there is one.
    pub fn poll(&self) -> Option<Result<Game>> {
        match self.result.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                Some(Err(Error::Odd("The download stopped unexpectedly.".into())))
            }
        }
    }
}

impl Drop for Install {
    fn drop(&mut self) {
        self.progress.cancel();
    }
}

pub fn start(order: Order) -> Install {
    let (send, receive) = channel();
    let progress = Arc::new(Progress::default());
    let shared = progress.clone();
    thread::spawn(move || {
        let _ = send.send(run(&order, &shared));
    });
    Install::new(progress, receive)
}

/// What the lists say we need.
struct Parts {
    version: Version,
    java: Java,
    fabric: Option<fabric::Fabric>,
    mods: Vec<File>,
    assets: Vec<File>,
}

fn run(order: &Order, progress: &Progress) -> Result<Game> {
    let root = order.root.as_path();
    let temp = root.join("temp");
    create_folder(&temp)?;
    remove_leftovers(&temp);
    let web = Web::new();

    progress.begin(Stage::Finding, 0);
    let Parts {
        version,
        java,
        fabric,
        mods,
        assets,
    } = find(&web, order, &temp, progress)?;

    let mut libraries = version.libraries(root)?;
    let mut jvm: Vec<String> = Vec::new();
    let mut main_class = version.main_class.clone();
    if let Some(fabric) = &fabric {
        // Java must not see two versions of the same library, and Fabric knows which it needs
        let ours = fabric.libraries(root)?;
        libraries.retain(|(key, _)| !ours.iter().any(|(k, _)| k == key));
        libraries.splice(0..0, ours);
        jvm.extend(fabric.jvm.iter().cloned());
        main_class.clone_from(&fabric.main_class);
    }
    let client = version.client(root);
    let natives = version.natives(root)?;
    let logging = version.logging(root)?;

    let mut classpath: Vec<PathBuf> = Vec::new();
    for file in libraries.iter().map(|(_, file)| file).chain([&client]) {
        if !classpath.contains(&file.path) {
            classpath.push(file.path.clone());
        }
    }
    let mut mod_paths: Vec<PathBuf> = mods.iter().map(|f| f.path.clone()).collect();
    if order.setup != Setup::Vanilla {
        mod_paths.extend(own_mod::place(root, &order.minecraft)?);
    }

    let mut files: Vec<File> = libraries.into_iter().map(|(_, file)| file).collect();
    files.push(client);
    files.extend(natives.iter().cloned());
    files.extend(logging.iter().map(|(file, _)| file.clone()));
    files.extend(java.files.iter().cloned());
    files.extend(mods);
    files.extend(assets);
    let repaired = files::sync(&web, files, &temp, order.full_check, progress)?;

    progress.begin(Stage::Finishing, 0);
    let native_folder = root.join("natives").join(&version.id);
    create_folder(&native_folder)?;
    for file in &natives {
        unpack(&file.path, &native_folder)?;
    }
    java.remove_old();
    let folder = inside(&root.join("profiles"), &order.profile)?;
    create_folder(&folder.join("mods"))?;
    progress.check()?;

    Ok(Game {
        java: java.program(),
        main_class,
        classpath,
        mods: mod_paths,
        natives: native_folder,
        assets: root.join("assets"),
        asset_index: version.asset_index().to_owned(),
        logging: logging.map(|(_, argument)| argument),
        jvm,
        version,
        folder,
        repaired,
    })
}

/// Asks all the servers at the same time.
fn find(web: &Web, order: &Order, temp: &Path, progress: &Progress) -> Result<Parts> {
    let root = order.root.as_path();
    let minecraft = order.minecraft.as_str();
    let modded = order.setup != Setup::Vanilla;
    thread::scope(|scope| {
        let fabric = scope.spawn(|| {
            modded
                .then(|| fabric::find(web, root, minecraft, progress))
                .transpose()
        });
        let mods = scope.spawn(|| {
            if !modded {
                return Ok(Vec::new());
            }
            let shaders = order.setup == Setup::Shaders && modrinth::has_shaders(minecraft);
            modrinth::find(web, root, minecraft, shaders, progress)?
                .iter()
                .map(|m| m.file(root))
                .collect::<Result<Vec<_>>>()
        });
        let version = mojang::version(web, root, temp, minecraft, progress)?;
        let component = version.java_version.component.clone();
        let java = scope.spawn(move || java::find(web, root, temp, &component, progress));
        let assets = version.assets(web, root, temp, progress)?;
        let crashed = |_| Error::Odd("The download stopped unexpectedly.".into());
        let java = java.join().map_err(crashed)??;
        Ok(Parts {
            java,
            assets,
            fabric: fabric.join().map_err(crashed)??,
            mods: mods.join().map_err(crashed)??,
            version,
        })
    })
}

/// Unpacks the DLLs in a library, skipping any that are already there: a running game locks them.
fn unpack(jar: &Path, folder: &Path) -> Result<()> {
    let disk = |e: io::Error| Error::disk(jar, e);
    let odd = |e| Error::Odd(format!("Couldn't open {}: {e}", jar.display()));
    let mut zip = ZipArchive::new(fs::File::open(jar).map_err(disk)?).map_err(odd)?;
    for i in 0..zip.len() {
        let mut item = zip.by_index(i).map_err(odd)?;
        let name = item.name().map_err(odd)?.into_owned();
        if !item.is_file() || !name.to_ascii_lowercase().ends_with(".dll") {
            continue;
        }
        let path = inside(folder, &name)?;
        if fs::metadata(&path).is_ok_and(|info| info.len() == item.size()) {
            continue;
        }
        let mut bytes = Vec::new();
        io::copy(&mut item, &mut bytes).map_err(disk)?;
        files::write(&path, &bytes)?;
    }
    Ok(())
}

/// Half-finished downloads from a launcher that was closed in the middle.
fn remove_leftovers(temp: &Path) {
    for entry in fs::read_dir(temp).into_iter().flatten().flatten() {
        let path = entry.path();
        let ours = path.extension().is_some_and(|e| e == "part");
        if ours && !web::younger_than(&path, Duration::from_secs(24 * 3600)) {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    #[test]
    fn only_dlls_are_unpacked_and_none_can_escape() {
        let folder = std::env::temp_dir().join(format!("singularity-zip-{}", files::unique()));
        fs::create_dir_all(&folder).unwrap();
        let make = |name: &str, items: &[&str]| {
            let jar = folder.join(name);
            let mut zip = zip::ZipWriter::new(fs::File::create(&jar).unwrap());
            for item in items {
                zip.start_file(*item, zip::write::SimpleFileOptions::default())
                    .unwrap();
                zip.write_all(item.as_bytes()).unwrap();
            }
            zip.finish().unwrap();
            jar
        };
        let out = folder.join("natives");
        let good = make(
            "good.jar",
            &["META-INF/MANIFEST.MF", "lwjgl.dll", "sub/glfw.DLL"],
        );
        unpack(&good, &out).unwrap();
        assert_eq!(
            fs::read_to_string(out.join("lwjgl.dll")).unwrap(),
            "lwjgl.dll"
        );
        assert!(out.join("sub").join("glfw.DLL").exists() && !out.join("META-INF").exists());
        let bad = make("bad.jar", &["../escaped.dll"]);
        assert!(unpack(&bad, &out).is_err() && !folder.join("escaped.dll").exists());
        fs::remove_dir_all(folder).unwrap();
    }
}
