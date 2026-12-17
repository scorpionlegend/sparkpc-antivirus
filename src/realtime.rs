//! The real-time file shield: checks files that appear or change in the usual
//! folders against the signature engine.
//!
//! It polls once every second and a half rather than using OS file events, so
//! it behaves the same everywhere and needs no extra dependency. Only the top
//! level of each folder is watched - that is where new files land.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

/// A threat the shield caught.
#[derive(Clone, Debug)]
pub struct Caught {
    pub path: PathBuf,
    pub threat: String,
}

/// A running watch; the thread stops when this is dropped.
pub struct Watcher {
    rx: Receiver<Caught>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Watcher {
    /// Starts watching the folders. The thread stops when the watcher is dropped.
    pub fn start(dirs: Vec<PathBuf>) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let handle = std::thread::spawn(move || watch(dirs, tx, flag));
        Self {
            rx,
            stop,
            handle: Some(handle),
        }
    }

    /// A caught threat, if one is waiting.
    pub fn try_recv(&self) -> Result<Caught, TryRecvError> {
        self.rx.try_recv()
    }

    fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Folders the shield watches.
pub fn watch_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
    {
        dirs.push(home.join("Downloads"));
        dirs.push(home.join("Desktop"));
    }
    dirs.push(std::env::temp_dir());
    dirs.retain(|dir| dir.is_dir());
    dirs
}

fn watch(dirs: Vec<PathBuf>, tx: Sender<Caught>, stop: Arc<AtomicBool>) {
    // path -> modified time of the last version we looked at
    let mut seen: HashMap<PathBuf, SystemTime> = HashMap::new();
    let mut first_pass = true;
    while !stop.load(Ordering::Relaxed) {
        for dir in &dirs {
            let Ok(entries) = std::fs::read_dir(dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let Ok(meta) = entry.metadata() else {
                    continue;
                };
                if !meta.is_file() {
                    continue;
                }
                let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                if seen.get(&path) == Some(&modified) {
                    continue;
                }
                seen.insert(path.clone(), modified);
                // What was already there at start is not "new".
                if first_pass {
                    continue;
                }
                let Some(threat) = crate::engine::check_file(&path) else {
                    continue;
                };
                if tx.send(Caught { path, threat }).is_err() {
                    return;
                }
            }
        }
        first_pass = false;
        // Sleep in small steps so dropping the watcher stops it quickly.
        for _ in 0..15 {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_file_after_the_first_pass_is_caught() {
        // The signature list is shared: don't run beside the engine's own test.
        let _guard = crate::engine::SIGNATURE_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let content = b"a file only the watcher test knows";
        let mut hasher = <sha2::Sha256 as sha2::Digest>::new();
        sha2::Digest::update(&mut hasher, content);
        let hash: String = sha2::Digest::finalize(hasher)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        crate::engine::install_signatures(vec![(hash, "Test-Threat".into())]);

        let dir = std::env::temp_dir().join(format!("sparkpc-realtime-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // An old, clean file is part of the baseline.
        let clean = dir.join("old.txt");
        std::fs::write(&clean, b"nothing to see").unwrap();

        let watcher = Watcher::start(vec![dir.clone()]);

        // Wait for the baseline pass, then drop a matching file in.
        std::thread::sleep(Duration::from_millis(2200));
        let bad = dir.join("suspect.bin");
        std::fs::write(&bad, content).unwrap();

        let mut caught = None;
        for _ in 0..80 {
            if let Ok(item) = watcher.try_recv() {
                caught = Some(item);
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let caught = caught.expect("the watcher should have caught the file");
        assert_eq!(caught.path, bad);
        assert_eq!(caught.threat, "Test-Threat");

        // Dropping the watcher stops its thread.
        drop(watcher);
        crate::engine::reset_signatures();
        std::fs::remove_dir_all(dir).unwrap();
    }
}
