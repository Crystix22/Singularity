//! Finds Minecraft logs and takes private details out of them before anyone else can see them.

use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Only the end of a very long log is kept, because that is where the crash is.
const MOST: u64 = 200_000;
const GONE: &str = "[removed]";

/// The newest crash report of the normal Minecraft folder, or its latest log if it never crashed.
pub fn newest() -> Option<PathBuf> {
    let minecraft = PathBuf::from(std::env::var_os("APPDATA")?).join(".minecraft");
    newest_in(&minecraft)
}

fn newest_in(minecraft: &Path) -> Option<PathBuf> {
    fs::read_dir(minecraft.join("crash-reports"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "txt"))
        .max_by_key(|path| path.metadata().and_then(|m| m.modified()).ok())
        .or_else(|| Some(minecraft.join("logs/latest.log")).filter(|path| path.is_file()))
}

/// Reads a log and cleans it. Returns its file name and text.
pub fn read(path: &Path) -> Result<(String, String), &'static str> {
    let is_log = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("log") || e.eq_ignore_ascii_case("txt"));
    if !is_log {
        return Err("Choose a .log or .txt file");
    }
    let failed = |_| "Couldn't read that file";
    let mut file = fs::File::open(path).map_err(failed)?;
    let length = file.metadata().map_err(failed)?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(MOST)))
        .map_err(failed)?;
    let mut bytes = Vec::new();
    file.take(MOST).read_to_end(&mut bytes).map_err(failed)?;
    let text = String::from_utf8_lossy(&bytes);
    // Starting part way through could leave half a token that no longer looks like one
    let text = if length > MOST {
        text.split_once('\n').map_or("", |(_, rest)| rest)
    } else {
        &text
    };
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    Ok((clean(&name), clean(text)))
}

/// Takes out login tokens, email and IP addresses, and the name of the Windows account.
pub fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut before = String::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let is_word = |c: char| c.is_alphanumeric() || "._-+@".contains(c);
        if !is_word(first) {
            out.push(first);
            rest = &rest[first.len_utf8()..];
            // A new line means the last word no longer says anything about the next one
            if first == '\n' {
                before.clear();
            } else if matches!(first, '\\' | '/') && before.eq_ignore_ascii_case("users") {
                // C:\Users\Some Name\... can have spaces in it
                let end = rest.find(['\\', '/', '\n', '"']).unwrap_or(rest.len());
                if end > 0 {
                    out.push_str(GONE);
                    rest = &rest[end..];
                }
                before.clear();
            }
            continue;
        }
        let end = rest.find(|c| !is_word(c)).unwrap_or(rest.len());
        let word = &rest[..end];
        out.push_str(if is_private(word, &before) {
            GONE
        } else {
            word
        });
        before = word.to_ascii_lowercase();
        rest = &rest[end..];
    }
    out
}

fn is_private(word: &str, before: &str) -> bool {
    let after_secret = [
        "token",
        "session",
        "password",
        "secret",
        "authorization",
        "bearer",
    ]
    .iter()
    .any(|name| before.ends_with(name));
    let is_ip = {
        let parts: Vec<_> = word.trim_matches('.').split('.').collect();
        parts.len() == 4 && parts.iter().all(|part| part.parse::<u8>().is_ok())
    };
    let is_email = word
        .split_once('@')
        .is_some_and(|(name, site)| !name.is_empty() && site.contains('.'));
    (after_secret && word.len() >= 8) || word.starts_with("eyJ") || is_ip || is_email
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_details_are_taken_out_of_logs() {
        for (line, expected) in [
            (
                "--accessToken eyJhbGciOi.J9abc-_x.zz --version 1.21",
                "--accessToken [removed] --version 1.21",
            ),
            (
                "(Session ID is token:0123456789abcdef:deadbeef)",
                "(Session ID is token:[removed]:deadbeef)",
            ),
            (
                r#"{"access_token":"abcdefgh12345"}"#,
                r#"{"access_token":"[removed]"}"#,
            ),
            (
                r"at C:\Users\Jo Smith\AppData\Roaming\.minecraft",
                r"at C:\Users\[removed]\AppData\Roaming\.minecraft",
            ),
            (
                "file:///C:/Users/jo/mods/a.jar",
                "file:///C:/Users/[removed]/mods/a.jar",
            ),
            (
                "Connecting to 192.168.1.20, 25565",
                "Connecting to [removed], 25565",
            ),
            ("mail jo@example.com now", "mail [removed] now"),
            (
                "Authorization: Bearer abcdef123456",
                "Authorization: Bearer [removed]",
            ),
        ] {
            assert_eq!(clean(line), expected);
        }
    }

    #[test]
    fn useful_lines_are_left_alone() {
        let log = "[12:01:33] [main/INFO]: Loading Minecraft 1.21.11 with Fabric Loader 0.18.4\n\
                   java.lang.NullPointerException: Cannot invoke \"Foo.bar()\"\n\tat net.minecraft.class_310.method_1514(class_310.java:888)\n\
                   mixins@fabric (é → ü)\nInvalid session\nRestarting";
        assert_eq!(clean(log), log);
    }

    #[test]
    fn long_logs_keep_their_end_and_other_files_are_refused() {
        let folder = std::env::temp_dir().join(format!("singularity-logs-{}", std::process::id()));
        fs::create_dir_all(folder.join("crash-reports")).unwrap();
        fs::create_dir_all(folder.join("logs")).unwrap();
        assert_eq!(newest_in(&folder), None);
        let log = folder.join("logs/latest.log");
        fs::write(&log, "a line\n".repeat(60_000) + "the crash").unwrap();
        assert_eq!(newest_in(&folder), Some(log.clone()));
        let (name, text) = read(&log).unwrap();
        assert_eq!(name, "latest.log");
        assert!(
            text.len() <= MOST as usize
                && text.starts_with("a line")
                && text.ends_with("the crash")
        );

        let crash = folder.join("crash-reports/crash.txt");
        fs::write(&crash, "boom").unwrap();
        assert_eq!(newest_in(&folder), Some(crash));
        fs::write(folder.join("photo.png"), "x").unwrap();
        assert!(read(&folder.join("photo.png")).is_err());
        assert!(read(&folder.join("missing.log")).is_err());
        fs::remove_dir_all(&folder).unwrap();
    }
}
