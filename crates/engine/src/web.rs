//! Talks to the servers. Checks everything it downloads, tries again when something goes wrong,
//! and carries on from the same spot when a connection drops halfway through a file.

use std::fs;
use std::io::{Read, Seek, Write};
use std::path::Path;
use std::time::{Duration, SystemTime};

use serde::de::DeserializeOwned;
use ureq::http::{Response, header};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::{Agent, Body};

use crate::error::site;
use crate::files::{self, File, Hash, Hasher};
use crate::{Error, Progress, Result};

/// Tries in a row that get nowhere before giving up.
const TRIES: u32 = 5;
/// The largest list we will read into memory.
const LARGEST: u64 = 64 * 1024 * 1024;

pub struct Web {
    agent: Agent,
    /// The wait after the first failure. It doubles each time.
    wait: Duration,
}

/// A file part way through being downloaded.
struct Partial {
    out: fs::File,
    hasher: Hasher,
    have: u64,
}

impl Web {
    pub fn new() -> Self {
        Self::with(true, Duration::from_millis(500))
    }

    fn with(https_only: bool, wait: Duration) -> Self {
        let tls = TlsConfig::builder()
            .root_certs(RootCerts::PlatformVerifier)
            .provider(TlsProvider::NativeTls)
            .build();
        let agent = Agent::config_builder()
            .tls_config(tls)
            .https_only(https_only)
            .http_status_as_error(false)
            .user_agent(concat!(
                "Singularity-launcher/",
                env!("CARGO_PKG_VERSION_MAJOR"),
                ".",
                env!("CARGO_PKG_VERSION_MINOR")
            ))
            .max_idle_connections(64)
            .max_idle_connections_per_host(32)
            .timeout_resolve(Some(Duration::from_secs(10)))
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(20)))
            .timeout_per_read(Some(Duration::from_secs(15)))
            .build()
            .new_agent();
        Self { agent, wait }
    }

    /// Asks for `url`, starting `from` bytes in.
    fn ask(&self, url: &str, from: u64) -> Result<Response<Body>> {
        let mut request = self.agent.get(url);
        if from > 0 {
            request = request.header(header::RANGE, format!("bytes={from}-"));
        }
        let response = request.call().map_err(|_| Error::Offline(site(url)))?;
        match response.status().as_u16() {
            200 | 206 => Ok(response),
            status => Err(Error::Refused(site(url), status)),
        }
    }

    /// Waits a little before another try, or gives up.
    fn rest(&self, tries: u32, problem: Error, progress: &Progress) -> Result<()> {
        if tries >= TRIES || !problem.worth_retrying() {
            return Err(problem);
        }
        let mut left = self.wait * 2u32.pow(tries - 1);
        while !left.is_zero() {
            progress.check()?;
            let nap = left.min(Duration::from_millis(100));
            std::thread::sleep(nap);
            left -= nap;
        }
        progress.check()
    }

    /// Reads something small straight into memory.
    pub fn read(&self, url: &str, progress: &Progress) -> Result<Vec<u8>> {
        let mut tries = 0;
        loop {
            progress.check()?;
            let problem = match self.ask(url, 0) {
                Ok(mut answer) => {
                    let body = answer.body_mut().with_config().limit(LARGEST).read_to_vec();
                    match body {
                        Ok(bytes) => return Ok(bytes),
                        Err(_) => Error::Offline(site(url)),
                    }
                }
                Err(e) => e,
            };
            tries += 1;
            self.rest(tries, problem, progress)?;
        }
    }

    pub fn json<T: DeserializeOwned>(&self, url: &str, progress: &Progress) -> Result<T> {
        parse(&self.read(url, progress)?, url)
    }

    /// Reads a list that changes over time. Uses the saved copy while it is younger than `age`,
    /// or if the server can't be reached.
    pub fn list<T: DeserializeOwned>(
        &self,
        url: &str,
        saved: &Path,
        age: Duration,
        progress: &Progress,
    ) -> Result<T> {
        if younger_than(saved, age)
            && let Some(list) = load(saved)
        {
            return Ok(list);
        }
        match self.read(url, progress) {
            Ok(bytes) => {
                let list = parse(&bytes, url)?;
                files::write(saved, &bytes)?;
                Ok(list)
            }
            Err(Error::Cancelled) => Err(Error::Cancelled),
            Err(e) => load(saved).ok_or(e),
        }
    }

    /// Reads a file that never changes, keeping a copy.
    pub fn document<T: DeserializeOwned>(
        &self,
        file: &File,
        temp: &Path,
        progress: &Progress,
    ) -> Result<T> {
        if !file.is_good(true, progress) {
            self.download(file, temp, progress)?;
        }
        let bytes = fs::read(&file.path).map_err(|e| Error::disk(&file.path, e))?;
        parse(&bytes, &file.name())
    }

    /// Downloads into `temp`, and only moves the file into place once it is complete and correct.
    pub fn download(&self, file: &File, temp: &Path, progress: &Progress) -> Result<()> {
        let part = temp.join(format!("{}.part", files::unique()));
        let result = self.fill(file, &part, progress).and_then(|()| {
            if let Some(folder) = file.path.parent() {
                files::create_folder(folder)?;
            }
            fs::rename(&part, &file.path).map_err(|e| Error::disk(&file.path, e))
        });
        if result.is_err() {
            let _ = fs::remove_file(&part);
        }
        result
    }

    fn fill(&self, file: &File, part: &Path, progress: &Progress) -> Result<()> {
        let mut partial = Partial {
            out: fs::File::create(part).map_err(|e| Error::disk(part, e))?,
            hasher: file.hash.hasher(),
            have: 0,
        };
        let mut tries = 0;
        let mut furthest = 0;
        loop {
            progress.check()?;
            let problem = match self.stream(file, part, &mut partial, progress) {
                Ok(()) => {
                    let hasher = std::mem::replace(&mut partial.hasher, file.hash.hasher());
                    if file.hash.matches(hasher) {
                        return Ok(());
                    }
                    partial.restart(&file.hash, part, progress)?;
                    Error::Damaged(file.name())
                }
                Err(e) => e,
            };
            if partial.have > furthest {
                // It got further than ever before, so it is worth being patient
                furthest = partial.have;
                tries = 0;
            }
            tries += 1;
            self.rest(tries, problem, progress)?;
        }
    }

    /// Downloads what is still missing from `partial`.
    fn stream(
        &self,
        file: &File,
        part: &Path,
        partial: &mut Partial,
        progress: &Progress,
    ) -> Result<()> {
        let mut answer = self.ask(&file.url, partial.have)?;
        let carries_on = answer.status() == 206
            && answer
                .headers()
                .get(header::CONTENT_RANGE)
                .and_then(|range| range.to_str().ok())
                .is_some_and(|range| range.starts_with(&format!("bytes {}-", partial.have)));
        if partial.have > 0 && !carries_on {
            partial.restart(&file.hash, part, progress)?;
            if answer.status() == 206 {
                return Err(Error::Damaged(file.name()));
            }
        }
        let mut body = answer.body_mut().as_reader();
        let mut buffer = vec![0; 64 * 1024];
        loop {
            progress.check()?;
            let n = body
                .read(&mut buffer)
                .map_err(|_| Error::Offline(site(&file.url)))?;
            if n == 0 {
                break;
            }
            partial
                .out
                .write_all(&buffer[..n])
                .map_err(|e| Error::disk(part, e))?;
            partial.hasher.update(&buffer[..n]);
            partial.have += n as u64;
            progress.add(n as u64);
            if file.size.is_some_and(|size| partial.have > size) {
                partial.restart(&file.hash, part, progress)?;
                return Err(Error::Damaged(file.name()));
            }
        }
        if file.size.is_some_and(|size| partial.have < size) {
            return Err(Error::Offline(site(&file.url)));
        }
        Ok(())
    }
}

impl Partial {
    fn restart(&mut self, hash: &Hash, part: &Path, progress: &Progress) -> Result<()> {
        progress.take_back(self.have);
        self.have = 0;
        self.hasher = hash.hasher();
        self.out
            .set_len(0)
            .and_then(|()| self.out.rewind())
            .map_err(|e| Error::disk(part, e))
    }
}

fn parse<T: DeserializeOwned>(bytes: &[u8], what: &str) -> Result<T> {
    serde_json::from_slice(bytes)
        .map_err(|e| Error::Odd(format!("Couldn't understand {what}: {e}")))
}

/// A saved list, if there is one and it still makes sense.
pub fn load<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

pub fn younger_than(path: &Path, age: Duration) -> bool {
    fs::metadata(path)
        .and_then(|info| info.modified())
        .ok()
        .and_then(|time| SystemTime::now().duration_since(time).ok())
        .is_some_and(|old| old < age)
}

#[cfg(test)]
mod tests;
