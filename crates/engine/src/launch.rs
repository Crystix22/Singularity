//! The command that starts the game.

use std::ffi::OsString;
use std::fmt::{self, Debug, Formatter};
use std::path::PathBuf;
use std::process::Command;

use crate::files::create_folder;
use crate::mojang::{Version, words};
use crate::{Error, Result};

/// The memory settings Mojang's launcher uses for versions that don't come with their own.
const MEMORY: [&str; 7] = [
    "-Xmx4G",
    "-XX:+UnlockExperimentalVMOptions",
    "-XX:+UseG1GC",
    "-XX:G1NewSizePercent=20",
    "-XX:G1ReservePercent=20",
    "-XX:MaxGCPauseMillis=50",
    "-XX:G1HeapRegionSize=32M",
];

/// Who is playing. This comes from signing in with Microsoft.
pub struct Player {
    pub name: String,
    pub uuid: String,
    pub access_token: String,
    pub client_id: String,
    pub xuid: String,
}

impl Debug for Player {
    /// Leaves the token out, so it can't end up in a log.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Player({})", self.name)
    }
}

/// A version of the game that is installed and ready to start.
#[derive(Debug)]
pub struct Game {
    pub(crate) java: PathBuf,
    pub(crate) main_class: String,
    pub(crate) classpath: Vec<PathBuf>,
    pub(crate) mods: Vec<PathBuf>,
    pub(crate) natives: PathBuf,
    pub(crate) assets: PathBuf,
    pub(crate) asset_index: String,
    pub(crate) logging: Option<String>,
    /// Extra arguments from Fabric.
    pub(crate) jvm: Vec<String>,
    pub(crate) version: Version,
    /// Worlds, settings, screenshots and any mods you add yourself.
    pub folder: PathBuf,
    /// How many files had to be downloaded.
    pub repaired: usize,
}

#[cfg(any(test, feature = "testing"))]
impl Game {
    /// A game that is not really there.
    pub fn pretend(repaired: usize) -> Self {
        let version = r#"{
            "id": "26.4.1", "type": "release", "mainClass": "", "libraries": [],
            "arguments": {"game": [], "jvm": []}, "javaVersion": {"component": ""},
            "assetIndex": {"id": "", "url": "", "sha1": "", "size": 0},
            "downloads": {"client": {"url": "", "sha1": "", "size": 0}}
        }"#;
        Self {
            java: PathBuf::new(),
            main_class: String::new(),
            classpath: Vec::new(),
            mods: Vec::new(),
            natives: PathBuf::new(),
            assets: PathBuf::new(),
            asset_index: String::new(),
            logging: None,
            jvm: Vec::new(),
            version: serde_json::from_str(version).expect("the pretend version is good"),
            folder: PathBuf::new(),
            repaired,
        }
    }
}

impl Game {
    pub fn minecraft(&self) -> &str {
        &self.version.id
    }

    /// `memory` is in gigabytes, or `None` to let the game decide. `features` switches on the
    /// optional arguments in Mojang's list, such as "is_demo_user".
    pub fn command(
        &self,
        player: &Player,
        memory: Option<u32>,
        features: &[&str],
    ) -> Result<Command> {
        let mut arguments: Vec<OsString> = Vec::new();
        let mut add = |list: Vec<&str>| {
            for word in list {
                arguments.push(self.fill(word, player));
            }
        };
        let suggested = words(&self.version.arguments.memory, features);
        if suggested.is_empty() {
            add(MEMORY.to_vec());
        } else {
            add(suggested);
        }
        let most = memory.map(|gigabytes| format!("-Xmx{gigabytes}G"));
        // Java listens to the last one
        add(most.iter().map(String::as_str).collect());
        add(words(&self.version.arguments.jvm, features));
        add(self.jvm.iter().map(String::as_str).collect());
        add(self.logging.iter().map(String::as_str).collect());
        if !self.mods.is_empty() {
            // Kept apart from the mods folder, which is all yours
            let mut mods = OsString::from("-Dfabric.addMods=");
            mods.push(join(&self.mods)?);
            arguments.push(mods);
        }
        arguments.push(self.main_class.clone().into());
        for word in words(&self.version.arguments.game, features) {
            arguments.push(self.fill(word, player));
        }

        // The game expects these folders to be there
        for argument in words(&self.version.arguments.jvm, features) {
            if let Some((_, folder)) = argument.split_once("${natives_directory}") {
                create_folder(&self.natives.join(folder.trim_start_matches('/')))?;
            }
        }
        let mut command = Command::new(&self.java);
        command.args(arguments).current_dir(&self.folder);
        Ok(command)
    }

    /// Puts the real values into one of Mojang's arguments.
    fn fill(&self, word: &str, player: &Player) -> OsString {
        if word == "${classpath}" {
            return join(&self.classpath).unwrap_or_default();
        }
        let values = [
            ("natives_directory", self.natives.to_string_lossy()),
            ("launcher_name", "Singularity".into()),
            ("launcher_version", env!("CARGO_PKG_VERSION").into()),
            ("auth_player_name", player.name.as_str().into()),
            ("auth_uuid", player.uuid.as_str().into()),
            ("auth_access_token", player.access_token.as_str().into()),
            ("auth_xuid", player.xuid.as_str().into()),
            ("clientid", player.client_id.as_str().into()),
            ("user_type", "msa".into()),
            ("version_name", self.version.id.as_str().into()),
            ("version_type", self.version.kind.as_str().into()),
            ("game_directory", self.folder.to_string_lossy()),
            ("assets_root", self.assets.to_string_lossy()),
            ("assets_index_name", self.asset_index.as_str().into()),
        ];
        // One pass from left to right, so nothing inside a value gets filled in as well
        let (mut out, mut rest) = (String::new(), word);
        while let Some((before, after)) = rest.split_once("${")
            && let Some((name, after)) = after.split_once('}')
        {
            out.push_str(before);
            if let Some((_, value)) = values.iter().find(|(n, _)| *n == name) {
                out.push_str(value);
            }
            rest = after;
        }
        out.push_str(rest);
        out.into()
    }
}

fn join(paths: &[PathBuf]) -> Result<OsString> {
    std::env::join_paths(paths)
        .map_err(|_| Error::Odd("The game folder can't have a ; or \" in its name.".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const VERSION: &str = r#"{
        "id": "26.4.1", "type": "release", "mainClass": "net.minecraft.client.main.Main",
        "javaVersion": {"component": "java-runtime-epsilon", "majorVersion": 25},
        "assetIndex": {"id": "36", "url": "", "sha1": "", "size": 0, "totalSize": 0},
        "downloads": {"client": {"url": "", "sha1": "", "size": 0}},
        "libraries": [],
        "arguments": {
            "game": ["--username", "${auth_player_name}", "--accessToken", "${auth_access_token}",
                {"rules": [{"action": "allow", "features": {"is_demo_user": true}}], "value": "--demo"}],
            "jvm": ["-Djava.library.path=${natives_directory}/java", "-cp", "${classpath}"]
        }
    }"#;

    fn game(version: &str) -> Game {
        let root = std::env::temp_dir().join(format!("singularity-run-{}", crate::files::unique()));
        Game {
            java: root.join("javaw.exe"),
            main_class: "Knot".into(),
            classpath: vec!["a.jar".into(), "b.jar".into()],
            mods: vec!["sodium.jar".into(), "iris.jar".into()],
            natives: root.join("natives"),
            assets: root.join("assets"),
            asset_index: "36".into(),
            logging: Some("-Dlog=x".into()),
            jvm: vec!["-DFabric=yes".into()],
            version: serde_json::from_str(version).unwrap(),
            folder: root.join("profiles").join("survival-1"),
            ..Game::pretend(0)
        }
    }

    fn player() -> Player {
        Player {
            // Must not be filled in a second time
            name: "${auth_uuid}".into(),
            uuid: "uuid".into(),
            access_token: "secret".into(),
            client_id: String::new(),
            xuid: String::new(),
        }
    }

    fn arguments(game: &Game, memory: Option<u32>, features: &[&str]) -> Vec<String> {
        let command = game.command(&player(), memory, features).unwrap();
        command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn the_command_has_everything_in_the_right_order() {
        let game = game(VERSION);
        let all = arguments(&game, Some(6), &[]);
        let at = |word: &str| {
            all.iter()
                .position(|a| a == word)
                .unwrap_or_else(|| panic!("no {word} in {all:?}"))
        };
        assert!(at("-Xmx4G") < at("-Xmx6G") && at("-Xmx6G") < at("-cp"));
        assert_eq!(all[at("-cp") + 1], "a.jar;b.jar");
        assert!(at("-DFabric=yes") < at("Knot") && at("-Dlog=x") < at("Knot"));
        assert!(at("-Dfabric.addMods=sodium.jar;iris.jar") < at("Knot"));
        assert!(at("Knot") < at("--username"));
        assert_eq!(all[at("--accessToken") + 1], "secret");
        assert!(!all.contains(&"--demo".to_owned()));
        assert!(arguments(&game, None, &["is_demo_user"]).contains(&"--demo".to_owned()));
        assert!(game.natives.join("java").is_dir());
        std::fs::remove_dir_all(game.java.parent().unwrap()).unwrap();
    }

    #[test]
    fn mojangs_own_memory_settings_win() {
        let version = VERSION.replace(
            r#""arguments": {"#,
            r#""arguments": {"default-user-jvm": [{"value": ["-XX:MaxRAMPercentage=25"]}],"#,
        );
        let game = game(&version);
        let all = arguments(&game, None, &[]);
        assert!(all.contains(&"-XX:MaxRAMPercentage=25".to_owned()));
        assert!(!all.iter().any(|a| a.starts_with("-Xmx")));
        std::fs::remove_dir_all(game.java.parent().unwrap()).unwrap();
    }

    #[test]
    fn the_token_stays_out_of_logs() {
        assert!(!format!("{:?}", player()).contains("secret"));
    }
}
