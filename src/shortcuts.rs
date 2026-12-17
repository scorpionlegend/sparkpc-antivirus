//! Finding broken shortcuts: Windows .lnk files whose target is gone, and
//! dangling symlinks on any platform.

use std::path::{Path, PathBuf};

/// Folders that usually hold shortcuts.
pub fn search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from);
    if let Some(home) = home {
        dirs.push(home.join("Desktop"));
        #[cfg(windows)]
        if let Some(appdata) = std::env::var_os("APPDATA") {
            dirs.push(PathBuf::from(appdata).join("Microsoft/Windows/Start Menu/Programs"));
        }
        #[cfg(not(windows))]
        {
            dirs.push(home.join("Applications"));
            dirs.push(home.join(".local/share/applications"));
        }
    }
    dirs.retain(|dir| dir.is_dir());
    dirs
}

/// Every broken shortcut under the usual folders.
pub fn broken() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for dir in search_dirs() {
        walk(&dir, &mut out, 0);
    }
    out
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 6 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            walk(&path, out, depth + 1);
        } else if kind.is_symlink() {
            if !path.exists() {
                out.push(path);
            }
        } else if kind.is_file() && is_broken(&path) {
            out.push(path);
        }
    }
}

/// Whether a shortcut points at something that no longer exists.
pub fn is_broken(path: &Path) -> bool {
    #[cfg(windows)]
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk"))
    {
        if let Some(target) = lnk_target(path) {
            return !Path::new(&target).exists();
        }
    }
    let _ = path;
    false
}

/// The local target path recorded in a Windows shortcut (.lnk), if readable.
/// Only the LinkInfo block is read; shortcuts that keep their target in the
/// item list alone are left alone rather than guessed at.
pub fn lnk_target(path: &Path) -> Option<String> {
    let data = std::fs::read(path).ok()?;
    // Shell Link header: 76 bytes, magic 0x0000004C.
    if data.len() < 76 || u32::from_le_bytes(data[0..4].try_into().ok()?) != 0x4C {
        return None;
    }
    let flags = u32::from_le_bytes(data[20..24].try_into().ok()?);
    let mut offset = 76;
    // Skip the target ID list.
    if flags & 0x1 != 0 {
        let size = u16::from_le_bytes(data[offset..offset + 2].try_into().ok()?) as usize;
        offset += 2 + size;
    }
    // LinkInfo: LocalBasePathOffset sits at +16 of its header.
    if flags & 0x2 != 0 {
        if data.len() < offset + 20 {
            return None;
        }
        let info_flags = u32::from_le_bytes(data[offset + 8..offset + 12].try_into().ok()?);
        if info_flags & 0x1 != 0 {
            let local = u32::from_le_bytes(data[offset + 16..offset + 20].try_into().ok()?) as usize;
            let start = offset + local;
            let end = start + data.get(start..)?.iter().position(|b| *b == 0)?;
            let target = String::from_utf8_lossy(&data[start..end]).into_owned();
            if !target.is_empty() {
                return Some(target);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal .lnk with only a LinkInfo block, like Windows writes for a
    /// plain file shortcut.
    fn fake_lnk(target: &str) -> Vec<u8> {
        let mut data = vec![0u8; 76];
        data[0..4].copy_from_slice(&0x4Cu32.to_le_bytes());
        let flags = 0x2u32; // HasLinkInfo
        data[20..24].copy_from_slice(&flags.to_le_bytes());
        let mut info = Vec::new();
        info.extend_from_slice(&28u32.to_le_bytes()); // Size (unused by the parser)
        info.extend_from_slice(&28u32.to_le_bytes()); // HeaderSize
        info.extend_from_slice(&1u32.to_le_bytes()); // VolumeIDAndLocalBasePath
        info.extend_from_slice(&0u32.to_le_bytes()); // VolumeIDOffset
        info.extend_from_slice(&28u32.to_le_bytes()); // LocalBasePathOffset
        info.extend_from_slice(&0u32.to_le_bytes()); // CommonNetworkRelativeLinkOffset
        info.extend_from_slice(&0u32.to_le_bytes()); // CommonPathSuffixOffset
        info.extend_from_slice(target.as_bytes());
        info.push(0);
        data.extend_from_slice(&info);
        data
    }

    #[test]
    fn the_target_of_a_shortcut_is_read() {
        let dir = std::env::temp_dir().join(format!("sparkpc-lnk-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let lnk = dir.join("test.lnk");
        std::fs::write(&lnk, fake_lnk(r"C:\Program Files\Gone\gone.exe")).unwrap();
        assert_eq!(
            lnk_target(&lnk).as_deref(),
            Some(r"C:\Program Files\Gone\gone.exe")
        );
        assert_eq!(is_broken(&lnk), cfg!(windows));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_dangling_symlink_is_broken() {
        let dir = std::env::temp_dir().join(format!("sparkpc-link-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let link = dir.join("dangling");
        #[cfg(windows)]
        if std::os::windows::fs::symlink_file(dir.join("missing"), &link).is_err() {
            // Windows only allows symlinks with developer mode or admin rights.
            std::fs::remove_dir_all(dir).unwrap();
            return;
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir.join("missing"), &link).unwrap();
        let found = broken_links_in(&dir);
        assert_eq!(found, vec![link.clone()]);
        std::fs::remove_file(link).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The walker, on one folder.
    fn broken_links_in(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        walk(dir, &mut out, 0);
        out
    }
}
