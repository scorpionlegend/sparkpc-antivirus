//! A small, honest scan engine: it walks real files and matches a few
//! well-defined signatures (the EICAR test file and known-bad SHA-256 hashes).
//! It is deliberately not a full antivirus - see the README.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{OnceLock, RwLock};
use std::time::Duration;

/// The standard antivirus test file: harmless, it exists so scanners can be
/// checked end to end.
pub const EICAR: &[u8] =
    b"X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*";

/// Where definition updates are downloaded from.
pub const SIGNATURE_URL: &str =
    "https://raw.githubusercontent.com/scorpionlegend/sparkpc-antivirus/main/signatures.json";

/// Built-in known-bad list: (SHA-256 hex digest, threat name). The EICAR file
/// is listed both by content and by hash so the hash path stays exercised.
/// It is replaced by the entries of a downloaded definition file.
const BUILTIN: &[(&str, &str)] = &[(
    "275a021bbfb6489e54d471899f7db9d1663fc695ec2fe2a2c4538aabf651fd0f",
    "EICAR-Test-File",
)];

/// The active known-bad list, shared with the scan threads.
fn known_bad() -> &'static RwLock<Vec<(String, String)>> {
    static KNOWN_BAD: OnceLock<RwLock<Vec<(String, String)>>> = OnceLock::new();
    KNOWN_BAD.get_or_init(|| {
        RwLock::new(
            BUILTIN
                .iter()
                .map(|(hash, name)| (hash.to_string(), name.to_string()))
                .collect(),
        )
    })
}

/// Replaces the known-bad list (after an update, or a cached file was loaded).
pub fn install_signatures(entries: Vec<(String, String)>) {
    if let Ok(mut list) = known_bad().write() {
        *list = entries;
    }
}

/// How many known-bad entries are loaded right now.
pub fn signature_count() -> usize {
    known_bad().read().map(|list| list.len()).unwrap_or(0)
}

/// Serializes the tests that swap the global signature list.
#[cfg(test)]
pub(crate) static SIGNATURE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Puts the built-in list back (tests swap the list).
#[cfg(test)]
pub(crate) fn reset_signatures() {
    install_signatures(
        BUILTIN
            .iter()
            .map(|(hash, name)| (hash.to_string(), name.to_string()))
            .collect(),
    );
}

/// Files bigger than this are not read (the test signatures are tiny).
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// Folder names that are never worth walking.
const SKIP_DIRS: &[&str] = &[".git", "node_modules", "target"];

/// One message from the file engine.
#[derive(Clone, Debug)]
pub enum EngineEvent {
    /// The walk is done: this many files will be read.
    Started { total: u64 },
    /// One file was read, with the threat name when it matched.
    File { path: PathBuf, threat: Option<String> },
}

/// Walks `root` recursively, then reads every file it found, sending events
/// until the tree is exhausted, `limit` files have been seen, or the receiver
/// goes away.
pub fn scan_tree(root: PathBuf, limit: u64, tx: Sender<EngineEvent>) {
    let files = collect_files(&root, limit);
    if tx
        .send(EngineEvent::Started {
            total: files.len() as u64,
        })
        .is_err()
    {
        return;
    }
    for path in files {
        let threat = check_file(&path);
        if tx.send(EngineEvent::File { path, threat }).is_err() {
            return;
        }
    }
}

/// The files under `root`, at most `limit` of them.
fn collect_files(root: &Path, limit: u64) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut queue = vec![root.to_path_buf()];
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
                files.push(path);
                if files.len() as u64 >= limit {
                    return files;
                }
            }
        }
    }
    files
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
    known_bad()
        .read()
        .ok()?
        .iter()
        .find(|(hash, _)| *hash == digest)
        .map(|(_, name)| name.clone())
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

/// A definition file: a version, a date and the known-bad entries.
#[derive(Clone, Debug, PartialEq)]
pub struct SignatureBundle {
    pub version: String,
    pub updated: String,
    pub entries: Vec<(String, String)>,
}

impl SignatureBundle {
    /// Reads the JSON definition format:
    /// `{ "version": "...", "updated": "...", "signatures": [{ "sha256": "...", "name": "..." }] }`
    pub fn parse(json: &str) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("invalid definition file: {e}"))?;
        let version = value["version"]
            .as_str()
            .ok_or("the definition file has no version")?
            .to_string();
        let updated = value["updated"].as_str().unwrap_or("Unknown").to_string();
        let items = value["signatures"]
            .as_array()
            .ok_or("the definition file has no signature list")?;
        let mut entries = Vec::with_capacity(items.len());
        for item in items {
            let hash = item["sha256"].as_str().unwrap_or("").to_ascii_lowercase();
            let name = item["name"].as_str().unwrap_or("Unknown threat");
            if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(format!("invalid SHA-256 for {name}"));
            }
            entries.push((hash, name.to_string()));
        }
        if entries.is_empty() {
            return Err("the definition file has no signatures".into());
        }
        Ok(Self {
            version,
            updated,
            entries,
        })
    }

    pub fn to_json(&self) -> String {
        let signatures: Vec<serde_json::Value> = self
            .entries
            .iter()
            .map(|(hash, name)| serde_json::json!({ "sha256": hash, "name": name }))
            .collect();
        let value = serde_json::json!({
            "version": self.version,
            "updated": self.updated,
            "signatures": signatures,
        });
        serde_json::to_string_pretty(&value).unwrap_or_default()
    }

    /// Downloads and parses the definition file.
    pub fn fetch(url: &str) -> Result<Self, String> {
        let response = ureq::get(url)
            .timeout(Duration::from_secs(20))
            .call()
            .map_err(|e| format!("could not download definitions: {e}"))?;
        let text = response
            .into_string()
            .map_err(|e| format!("could not read definitions: {e}"))?;
        Self::parse(&text)
    }
}

/// Per-user folder where the downloaded definitions are cached.
pub fn data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
        return Some(PathBuf::from(dir).join("SparkPC").join("Antivirus"));
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        return Some(PathBuf::from(home).join("Library/Application Support/SparkPC"));
    }
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        return Some(PathBuf::from(dir).join("sparkpc"));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share/sparkpc"))
}

/// The definition file downloaded by an earlier run, if it is still readable.
pub fn load_cached() -> Option<SignatureBundle> {
    let text = fs::read_to_string(data_dir()?.join("signatures.json")).ok()?;
    SignatureBundle::parse(&text).ok()
}

pub fn save_cached(bundle: &SignatureBundle) -> Result<(), String> {
    let dir = data_dir().ok_or("no data folder for this user")?;
    fs::create_dir_all(&dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    fs::write(dir.join("signatures.json"), bundle.to_json())
        .map_err(|e| format!("could not save definitions: {e}"))
}

/// Folder where held files are kept.
pub fn quarantine_dir() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join("quarantine"))
}

/// Moves `source` into the quarantine folder `dir`. Returns where it is kept.
pub fn quarantine_file(source: &Path, dir: &Path, id: u32) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    let name = source
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    // The extra extension makes the held file inert.
    let stored = dir.join(format!("{id:04}-{name}.quarantine"));
    move_file(source, &stored).map_err(|e| format!("could not move {}: {e}", source.display()))?;
    Ok(stored)
}

/// Puts a held file back at its original path.
pub fn restore_file(stored: &Path, original: &Path) -> Result<(), String> {
    if let Some(parent) = original.parent() {
        let _ = fs::create_dir_all(parent);
    }
    move_file(stored, original).map_err(|e| format!("could not restore {}: {e}", original.display()))
}

/// Deletes a held file (or add-on folder) for good.
pub fn delete_held_file(stored: &Path) -> Result<(), String> {
    let result = if stored.is_dir() {
        fs::remove_dir_all(stored)
    } else {
        fs::remove_file(stored)
    };
    result.map_err(|e| format!("could not delete {}: {e}", stored.display()))
}

/// Rename, falling back to copy + delete when the two paths are on different drives.
fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    match fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(_) => {
            fs::copy(from, to)?;
            fs::remove_file(from)
        }
    }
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
        assert_eq!(digest, BUILTIN[0].0);
    }

    #[test]
    fn bundles_round_trip() {
        let bundle = SignatureBundle {
            version: "2026121700".into(),
            updated: "2026-12-17".into(),
            entries: vec![("ab".repeat(32), "Test-Threat".into())],
        };
        let parsed = SignatureBundle::parse(&bundle.to_json()).unwrap();
        assert_eq!(parsed, bundle);
    }

    #[test]
    fn broken_bundles_are_rejected() {
        assert!(SignatureBundle::parse("not json").is_err());
        assert!(SignatureBundle::parse(r#"{"version":"1","signatures":[]}"#).is_err());
        assert!(SignatureBundle::parse(
            r#"{"version":"1","signatures":[{"sha256":"xyz","name":"bad"}]}"#
        )
        .is_err());
        assert!(SignatureBundle::parse(
            r#"{"signatures":[{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","name":"x"}]}"#
        )
        .is_err());
    }

    #[test]
    fn installed_signatures_are_used_by_the_engine() {
        let _guard = SIGNATURE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let data = b"a file the built-in list does not know";
        let hash = sha256_hex(data);
        assert_eq!(signature(data), None);
        install_signatures(vec![(hash, "Test-Threat".into())]);
        assert_eq!(signature(data).as_deref(), Some("Test-Threat"));
        // Put the built-in list back for the other tests.
        reset_signatures();
        assert_eq!(signature(data), None);
    }

    #[test]
    fn clean_data_is_not_flagged() {
        assert_eq!(signature(b"hello, this is a normal file"), None);
        assert_eq!(signature(b""), None);
    }

    #[test]
    fn quarantined_files_can_be_restored_or_deleted() {
        let base = std::env::temp_dir().join(format!("sparkpc-quarantine-{}", std::process::id()));
        let source_dir = base.join("source");
        let held_dir = base.join("held");
        fs::create_dir_all(&source_dir).unwrap();
        let source = source_dir.join("sample.bin");
        fs::write(&source, b"not really malware").unwrap();

        // Hold the file, then put it back.
        let stored = quarantine_file(&source, &held_dir, 7).unwrap();
        assert!(!source.exists());
        assert!(stored.exists());
        assert_eq!(fs::read(&stored).unwrap(), b"not really malware");
        restore_file(&stored, &source).unwrap();
        assert!(source.exists());
        assert!(!stored.exists());

        // Hold it again and delete it for good.
        let stored = quarantine_file(&source, &held_dir, 8).unwrap();
        delete_held_file(&stored).unwrap();
        assert!(!stored.exists());
        assert!(!source.exists());
        fs::remove_dir_all(base).unwrap();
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
        // One "started" event with the total, then one event per file.
        assert_eq!(events.len(), 4);
        assert!(matches!(events[0], EngineEvent::Started { total: 3 }));
        assert!(events[1..]
            .iter()
            .all(|e| matches!(e, EngineEvent::File { threat: None, .. })));
        fs::remove_dir_all(root).unwrap();
    }
}
