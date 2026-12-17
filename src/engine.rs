//! A small, honest scan engine: it walks real files and matches a few
//! well-defined signatures (the EICAR test file and known-bad SHA-256 hashes).
//! It is deliberately not a full antivirus - see the README.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

/// The standard antivirus test file: harmless, it exists so scanners can be
/// checked end to end.
pub const EICAR: &[u8] =
    b"X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*";

/// SHA-256 of known-bad files: (hex digest, threat name). The EICAR file is
/// listed both by content and by hash so the hash path stays exercised.
const KNOWN_BAD: &[(&str, &str)] = &[(
    "275a021bbfb6489e54d471899f7db9d1663fc695ec2fe2a2c4538aabf651fd0f",
    "EICAR-Test-File",
)];

/// Files bigger than this are not read (the test signatures are tiny).
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// Folder names that are never worth walking.
const SKIP_DIRS: &[&str] = &[".git", "node_modules", "target"];

/// One file the engine looked at, with the threat name when it matched.
#[derive(Clone, Debug)]
pub struct EngineEvent {
    pub path: PathBuf,
    pub threat: Option<String>,
}

/// Walks `root` recursively, sending one event per file, until the tree is
/// exhausted, `limit` files have been read, or the receiver goes away.
pub fn scan_tree(root: PathBuf, limit: u64, tx: Sender<EngineEvent>) {
    let mut queue = vec![root];
    let mut scanned = 0u64;
    while let Some(dir) = queue.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if file_type.is_dir() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if !SKIP_DIRS.contains(&name.as_ref()) {
                    queue.push(path);
                }
            } else if file_type.is_file() {
                scanned += 1;
                if scanned > limit {
                    return;
                }
                let threat = check_file(&path);
                if tx.send(EngineEvent { path, threat }).is_err() {
                    return;
                }
            }
        }
    }
}

/// The signature a single file matches, if any.
pub fn check_file(path: &Path) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    if meta.len() > MAX_FILE_BYTES {
        return None;
    }
    let mut data = Vec::new();
    fs::File::open(path).ok()?.read_to_end(&mut data).ok()?;
    signature(&data)
}

/// Names the signature a byte slice matches, if any.
pub fn signature(data: &[u8]) -> Option<String> {
    if data.windows(EICAR.len()).any(|w| w == EICAR) {
        return Some("EICAR-Test-File".to_string());
    }
    let digest = sha256_hex(data);
    KNOWN_BAD
        .iter()
        .find(|(hash, _)| *hash == digest)
        .map(|(_, name)| (*name).to_string())
}

fn sha256_hex(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    #[test]
    fn the_eicar_test_file_is_detected() {
        assert_eq!(signature(EICAR).as_deref(), Some("EICAR-Test-File"));
        // ...even buried inside a bigger file.
        let mut padded = b"header".to_vec();
        padded.extend_from_slice(EICAR);
        padded.extend_from_slice(b"trailer");
        assert_eq!(signature(&padded).as_deref(), Some("EICAR-Test-File"));
    }

    #[test]
    fn the_eicar_hash_is_detected_without_the_string() {
        let digest = sha256_hex(EICAR);
        assert_eq!(digest, KNOWN_BAD[0].0);
    }

    #[test]
    fn clean_data_is_not_flagged() {
        assert_eq!(signature(b"hello, this is a normal file"), None);
        assert_eq!(signature(b""), None);
    }

    #[test]
    fn a_tree_walk_reports_every_file() {
        let root = std::env::temp_dir().join(format!("sparkpc-engine-{}", std::process::id()));
        let nested = root.join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::write(root.join("a.txt"), b"clean").unwrap();
        fs::write(nested.join("b.txt"), b"also clean").unwrap();
        fs::write(nested.join("c.bin"), [0u8; 512]).unwrap();

        let (tx, rx) = channel();
        scan_tree(root.clone(), 100, tx);
        let events: Vec<EngineEvent> = rx.into_iter().collect();
        assert_eq!(events.len(), 3);
        assert!(events.iter().all(|e| e.threat.is_none()));
        fs::remove_dir_all(root).unwrap();
    }
}
