//! Checking GitHub for a newer release of the app, downloading it and
//! installing it in place.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// The GitHub API entry for the newest published release.
pub const RELEASE_API: &str =
    "https://api.github.com/repos/scorpionlegend/sparkpc-antivirus/releases/latest";

/// One file attached to a release.
#[derive(Clone, Debug, PartialEq)]
pub struct Asset {
    pub name: String,
    pub url: String,
}

/// The newest release: its tag and its files.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub tag: String,
    pub assets: Vec<Asset>,
}

impl Release {
    /// The file this platform should install.
    pub fn platform_asset(&self) -> Option<&Asset> {
        pick_asset(&self.assets, std::env::consts::OS)
    }
}

/// The asset matching an OS name ("windows", "linux", "macos") or, for a
/// Windows install in a protected folder, "windows-installer".
pub fn pick_asset<'a>(assets: &'a [Asset], os: &str) -> Option<&'a Asset> {
    let suffix = match os {
        "windows" => "windows-x64.exe",
        "windows-installer" => "windows-x64.msi",
        "linux" => "linux-x64.tar.gz",
        "macos" => "macos.tar.gz",
        _ => return None,
    };
    assets.iter().find(|asset| asset.name.ends_with(suffix))
}

/// Asks GitHub for the newest release.
pub fn fetch_latest() -> Result<Release, String> {
    let response = ureq::get(RELEASE_API)
        .timeout(Duration::from_secs(20))
        .call()
        .map_err(|e| format!("could not check for updates: {e}"))?;
    let text = response
        .into_string()
        .map_err(|e| format!("could not read the response: {e}"))?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("unexpected response: {e}"))?;
    let tag = value["tag_name"]
        .as_str()
        .map(|tag| tag.trim_start_matches('v').to_string())
        .ok_or_else(|| "the release has no tag".to_string())?;
    let assets = value["assets"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    Some(Asset {
                        name: item["name"].as_str()?.to_string(),
                        url: item["browser_download_url"].as_str()?.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(Release { tag, assets })
}

/// Whether `tag` (x.y.z) is newer than `current`.
pub fn is_newer(tag: &str, current: &str) -> bool {
    fn parse(v: &str) -> (u32, u32, u32) {
        let mut parts = v.split('.').map(|p| p.parse().unwrap_or(0));
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    }
    parse(tag) > parse(current)
}

/// What an update download produced.
#[derive(Clone, Debug, PartialEq)]
pub enum UpdatePackage {
    /// A new executable that can be swapped in and restarted into.
    Portable(PathBuf),
    /// An installer that was started; the app should close.
    Installer(PathBuf),
    /// A package saved for the user to install by hand.
    Saved(PathBuf),
}

/// Downloads the package of the newest release for this platform.
/// `progress` goes from 0 to 100 while it runs.
pub fn download_platform_update(progress: &AtomicU32) -> Result<UpdatePackage, String> {
    let release = fetch_latest()?;
    // An install in a protected folder (Program Files) cannot swap its exe:
    // the installer is the update path there.
    #[cfg(windows)]
    {
        if !exe_folder_writable() {
            let asset = pick_asset(&release.assets, "windows-installer")
                .ok_or("the newest release has no installer")?;
            let dest = std::env::temp_dir().join(&asset.name);
            download(&asset.url, &dest, progress)?;
            return Ok(UpdatePackage::Installer(dest));
        }
    }
    let asset = release
        .platform_asset()
        .ok_or("the newest release has no package for this platform")?;
    let dest = download_path(&asset.name)?;
    download(&asset.url, &dest, progress)?;
    #[cfg(windows)]
    {
        Ok(UpdatePackage::Portable(dest))
    }
    #[cfg(not(windows))]
    {
        Ok(UpdatePackage::Saved(dest))
    }
}

/// Whether a file can be written next to the running executable.
#[cfg(windows)]
fn exe_folder_writable() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Some(dir) = exe.parent() else {
        return false;
    };
    let probe = dir.join(".sparkpc-write-test");
    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// Where the package is saved: next to the running executable on Windows (so
/// it can be swapped in), the Downloads folder elsewhere.
#[cfg(windows)]
fn download_path(name: &str) -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("could not locate the app: {e}"))?;
    let dir = exe.parent().ok_or("the app has no folder")?;
    Ok(dir.join(format!("{name}.update")))
}

#[cfg(not(windows))]
fn download_path(name: &str) -> Result<PathBuf, String> {
    let dir = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .map(|home| home.join("Downloads"))
        .filter(|dir| dir.is_dir())
        .unwrap_or_else(std::env::temp_dir);
    Ok(dir.join(name))
}

fn download(url: &str, dest: &Path, progress: &AtomicU32) -> Result<(), String> {
    let response = ureq::get(url)
        .timeout(Duration::from_secs(120))
        .call()
        .map_err(|e| format!("could not download the update: {e}"))?;
    let total: u64 = response
        .header("Content-Length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut reader = response.into_reader();
    let mut file = std::fs::File::create(dest)
        .map_err(|e| format!("could not write {}: {e}", dest.display()))?;
    let mut buffer = [0u8; 64 * 1024];
    let mut done = 0u64;
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|e| format!("download failed: {e}"))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])
            .map_err(|e| format!("could not write {}: {e}", dest.display()))?;
        done += read as u64;
        if total > 0 {
            progress.store(((done * 100 / total).min(99)) as u32, Ordering::Relaxed);
        }
    }
    progress.store(100, Ordering::Relaxed);
    Ok(())
}

/// Replaces the running executable with `new_exe` and launches it again.
/// The caller must close the app right after this returns `Ok`.
///
/// Windows lets a running exe be renamed, so the swap goes: rename the
/// current one to `.old`, put the new one in its place, start it.
#[cfg(windows)]
pub fn install_and_restart(new_exe: &Path) -> Result<(), String> {
    let current =
        std::env::current_exe().map_err(|e| format!("could not locate the app: {e}"))?;
    let old = current.with_extension("old");
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&current, &old)
        .map_err(|e| format!("could not replace {}: {e}", current.display()))?;
    if let Err(error) = std::fs::rename(new_exe, &current) {
        let _ = std::fs::rename(&old, &current);
        return Err(format!("could not install the update: {error}"));
    }
    std::process::Command::new(&current)
        .spawn()
        .map_err(|e| format!("installed, but could not restart: {e}"))?;
    Ok(())
}

/// Starts the downloaded installer, which takes over the update.
/// Passive mode: just the progress dialog after the UAC prompt, no wizard.
#[cfg(windows)]
pub fn launch_installer(path: &Path) -> Result<(), String> {
    std::process::Command::new("msiexec")
        .arg("/i")
        .arg(path)
        .arg("/passive")
        .arg("/norestart")
        .spawn()
        .map_err(|e| format!("could not start the installer: {e}"))?;
    Ok(())
}

#[cfg(not(windows))]
pub fn launch_installer(_path: &Path) -> Result<(), String> {
    Err("installers are only started on Windows".into())
}

/// In-place updates are only wired up for Windows so far; elsewhere the
/// package is downloaded for the user to install.
#[cfg(not(windows))]
pub fn install_and_restart(_new_exe: &Path) -> Result<(), String> {
    Err("in-place updates are only supported on Windows".into())
}

/// Removes the previous executable left behind by an update, if any.
pub fn clean_previous_version() {
    if let Ok(current) = std::env::current_exe() {
        let _ = std::fs::remove_file(current.with_extension("old"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_tags_are_recognised() {
        assert!(is_newer("0.6.0", "0.5.2"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(is_newer("0.5.10", "0.5.9"));
        assert!(!is_newer("0.5.2", "0.5.2"));
        assert!(!is_newer("0.5.1", "0.5.2"));
    }

    #[test]
    fn the_right_package_is_picked_per_platform() {
        let asset = |name: &str| Asset {
            name: name.into(),
            url: format!("https://example.com/{name}"),
        };
        let assets = vec![
            asset("SparkPC-Antivirus-windows-x64.exe"),
            asset("SparkPC-Antivirus-windows-x64-setup.exe"),
            asset("SparkPC-Antivirus-windows-x64.msi"),
            asset("SparkPC-Antivirus-macos.dmg"),
            asset("SparkPC-Antivirus-macos.tar.gz"),
            asset("SparkPC-Antivirus-linux-x64.tar.gz"),
            asset("SparkPC-Antivirus-linux-x64.deb"),
        ];
        assert_eq!(
            pick_asset(&assets, "windows").unwrap().name,
            "SparkPC-Antivirus-windows-x64.exe"
        );
        assert_eq!(
            pick_asset(&assets, "macos").unwrap().name,
            "SparkPC-Antivirus-macos.tar.gz"
        );
        assert_eq!(
            pick_asset(&assets, "linux").unwrap().name,
            "SparkPC-Antivirus-linux-x64.tar.gz"
        );
        assert_eq!(
            pick_asset(&assets, "windows-installer").unwrap().name,
            "SparkPC-Antivirus-windows-x64.msi"
        );
        assert_eq!(pick_asset(&assets, "plan9"), None);
    }

    #[test]
    fn package_variants_are_distinct() {
        let portable = UpdatePackage::Portable(PathBuf::from("a"));
        let installer = UpdatePackage::Installer(PathBuf::from("b"));
        let saved = UpdatePackage::Saved(PathBuf::from("c"));
        assert_ne!(portable, installer);
        assert_ne!(installer, saved);
        assert_ne!(portable, saved);
    }

    #[test]
    #[ignore]
    fn the_release_lists_our_packages() {
        let release = fetch_latest().unwrap();
        println!("tag {}: {:?}", release.tag, release.platform_asset().map(|a| &a.name));
        assert!(release.platform_asset().is_some());
    }
}
