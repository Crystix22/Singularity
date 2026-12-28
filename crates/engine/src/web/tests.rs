use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use sha1::{Digest, Sha1};

use super::*;
use crate::Stage;

/// What the pretend server does with one request.
enum Reply {
    /// The whole file, or the part that was asked for.
    Good,
    /// Ignores that only a part was asked for.
    Whole,
    /// Promises everything, then hangs up after this many bytes.
    Cut(usize),
    Rubbish,
    TooLong,
    Status(u16),
}

struct Server {
    url: String,
    requests: Arc<AtomicUsize>,
    folder: PathBuf,
}

/// Something that would show up if two parts were joined in the wrong place.
fn contents() -> Vec<u8> {
    (0..200_000u32)
        .flat_map(|n| (n * 7).to_le_bytes())
        .collect()
}

/// Gives the replies in order, repeating the last one for ever.
fn server(replies: Vec<Reply>) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/file.jar", listener.local_addr().unwrap());
    let requests = Arc::new(AtomicUsize::new(0));
    let count = requests.clone();
    std::thread::spawn(move || {
        for connection in listener.incoming() {
            let mut connection = connection.unwrap();
            let reply = &replies[count.fetch_add(1, Relaxed).min(replies.len() - 1)];
            let mut from = 0;
            for line in BufReader::new(connection.try_clone().unwrap()).lines() {
                let line = line.unwrap().to_ascii_lowercase();
                if let Some(range) = line.strip_prefix("range: bytes=") {
                    from = range.trim_end_matches('-').parse().unwrap();
                }
                if line.is_empty() {
                    break;
                }
            }
            let all = contents();
            let total = all.len();
            let (status, mut body, sent) = match reply {
                Reply::Good => (if from > 0 { 206 } else { 200 }, all[from..].to_vec(), None),
                Reply::Whole => (200, all, None),
                Reply::Cut(n) => {
                    let body = all[from..].to_vec();
                    (if from > 0 { 206 } else { 200 }, body, Some(*n))
                }
                Reply::Rubbish => (200, vec![b'x'; total], None),
                Reply::TooLong => (200, vec![b'x'; total * 2], None),
                Reply::Status(status) => (*status, Vec::new(), None),
            };
            let length = body.len();
            body.truncate(sent.unwrap_or(length));
            let _ = write!(
                connection,
                "HTTP/1.1 {status} X\r\nContent-Length: {length}\r\nContent-Range: bytes {from}-{}/{total}\r\nConnection: close\r\n\r\n",
                total - 1
            )
            .and_then(|()| connection.write_all(&body));
        }
    });
    let folder = std::env::temp_dir().join(format!("singularity-web-{}", files::unique()));
    fs::create_dir_all(&folder).unwrap();
    Server {
        url,
        requests,
        folder,
    }
}

impl Server {
    fn file(&self) -> File {
        let hash: String = Sha1::digest(contents())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        File {
            url: self.url.clone(),
            path: self.folder.join("libraries").join("file.jar"),
            hash: Hash::Sha1(hash),
            size: Some(contents().len() as u64),
        }
    }

    fn requests(&self) -> usize {
        self.requests.load(Relaxed)
    }

    /// Whether a half finished file is still lying around.
    fn left_over(&self) -> bool {
        fs::read_dir(&self.folder)
            .unwrap()
            .any(|f| f.unwrap().path().extension().is_some_and(|e| e == "part"))
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

fn web() -> Web {
    Web::with(false, Duration::from_millis(1))
}

/// Downloads through a server that gives these replies and returns the number of requests.
fn succeeds(replies: Vec<Reply>) -> usize {
    let server = server(replies);
    let progress = Progress::default();
    progress.begin(Stage::Downloading, contents().len() as u64);
    web()
        .download(&server.file(), &server.folder, &progress)
        .unwrap();
    assert!(fs::read(server.file().path).unwrap() == contents());
    let total = contents().len() as u64;
    assert_eq!(progress.bytes(), (total, total));
    assert!(!server.left_over());
    server.requests()
}

fn fails(replies: Vec<Reply>) -> (Error, usize) {
    let server = server(replies);
    let progress = Progress::default();
    let error = web()
        .download(&server.file(), &server.folder, &progress)
        .unwrap_err();
    assert!(!server.file().path.exists() && !server.left_over());
    (error, server.requests())
}

#[test]
fn downloads_a_file() {
    assert_eq!(succeeds(vec![Reply::Good]), 1);
}

#[test]
fn carries_on_after_dropped_connections() {
    // More drops than TRIES, but every one of them got a bit further
    let mut replies: Vec<Reply> = (0..8).map(|_| Reply::Cut(70_000)).collect();
    replies.push(Reply::Good);
    assert_eq!(succeeds(replies), 9);
}

#[test]
fn starts_again_if_the_server_can_only_send_everything() {
    assert_eq!(succeeds(vec![Reply::Cut(70_000), Reply::Whole]), 2);
}

#[test]
fn replaces_damaged_files() {
    assert_eq!(
        succeeds(vec![Reply::Rubbish, Reply::TooLong, Reply::Good]),
        3
    );
    assert_eq!(
        succeeds(vec![Reply::Status(503), Reply::Status(429), Reply::Good]),
        3
    );
}

#[test]
fn gives_up_when_there_is_no_point() {
    let (error, requests) = fails(vec![Reply::Status(404)]);
    assert!(matches!(error, Error::Refused(_, 404)) && requests == 1);
    let (error, requests) = fails(vec![Reply::Rubbish]);
    assert!(matches!(error, Error::Damaged(_)) && requests == TRIES as usize);
    let (error, requests) = fails(vec![Reply::Cut(0)]);
    assert!(matches!(error, Error::Offline(_)) && requests == TRIES as usize);
}

#[test]
fn cancelling_stops_it() {
    let server = server(vec![Reply::Status(500)]);
    let progress = Progress::default();
    progress.cancel();
    let error = web().download(&server.file(), &server.folder, &progress);
    assert!(matches!(error, Err(Error::Cancelled)) && server.requests() == 0);
}

#[test]
fn only_missing_and_damaged_files_are_downloaded() {
    let server = server(vec![Reply::Good]);
    let sync = |full| {
        let files = vec![server.file(), server.file()];
        files::sync(&web(), files, &server.folder, full, &Progress::default()).unwrap()
    };
    assert_eq!((sync(false), sync(false), sync(true)), (1, 0, 0));
    let path = server.file().path;
    let mut bytes = contents();
    bytes[1000] ^= 1;
    fs::write(&path, &bytes).unwrap();
    assert_eq!(sync(true), 1, "the damage was missed");
    fs::write(&path, "short").unwrap();
    assert_eq!(sync(false), 1, "the wrong size was missed");
    assert!(fs::read(path).unwrap() == contents());
}

#[test]
fn lists_fall_back_to_the_saved_copy() {
    let server = server(vec![Reply::Status(500)]);
    let saved = server.folder.join("list.json");
    let list = || web().list::<Vec<u32>>(&server.url, &saved, Duration::ZERO, &Progress::default());
    assert!(matches!(list(), Err(Error::Refused(_, 500))));
    files::write(&saved, b"[1, 2]").unwrap();
    assert_eq!(list().unwrap(), [1, 2]);
}

#[test]
fn refuses_connections_that_are_not_secure() {
    let server = server(vec![Reply::Good]);
    let web = Web::with(true, Duration::from_millis(1));
    assert!(web.read(&server.url, &Progress::default()).is_err());
    assert_eq!(server.requests(), 0);
}
