//! Real user-level startup entries: the programs that open when you sign in.
//!
//! Windows entries come from the HKCU "Run" key and the Startup folder,
//! macOS ones from ~/Library/LaunchAgents, Linux ones from ~/.config/autostart.
//! A Windows Run value is backed up before it is removed, so it can always be
//! turned back on; files are renamed with a `.disabled` suffix.

use std::path::{Path, PathBuf};

/// Where a startup entry lives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartupSource {
    /// A value under a Windows "Run" key (always stored as the full key path).
    RunKey { key: String, value: String },
    /// A file in an autostart folder, as its path is when enabled.
    File(PathBuf),
}

#[derive(Clone, Debug)]
pub struct StartupEntry {
    pub name: String,
    pub command: String,
    pub location: String,
    pub enabled: bool,
    pub source: StartupSource,
}

impl StartupEntry {
    /// Turns the entry on or off for real.
    pub fn set_enabled(&self, on: bool) -> Result<(), String> {
        match &self.source {
            #[cfg(windows)]
            StartupSource::RunKey { key, value } => {
                if on {
                    windows::restore_run_value(key, value)
                } else {
                    windows::remove_run_value(key, value, &self.command)
                }
            }
            #[cfg(not(windows))]
            StartupSource::RunKey { .. } => {
                Err("registry startup entries are only supported on Windows".into())
            }
            StartupSource::File(path) => {
                if on {
                    let from = disabled_path(path);
                    std::fs::rename(&from, path)
                        .map_err(|e| format!("could not re-enable {}: {e}", path.display()))
                } else {
                    std::fs::rename(path, disabled_path(path))
                        .map_err(|e| format!("could not disable {}: {e}", path.display()))
                }
            }
        }
    }
}

const DISABLED: &str = ".disabled";

fn disabled_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(DISABLED);
    PathBuf::from(name)
}

#[cfg(not(windows))]
fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// Every startup entry this user has, enabled or not.
pub fn entries() -> Vec<StartupEntry> {
    let mut out = Vec::new();
    #[cfg(windows)]
    {
        for (name, command) in windows::run_values() {
            out.push(StartupEntry {
                name: name.clone(),
                command,
                location: "Registry Run key (current user)".into(),
                enabled: true,
                source: StartupSource::RunKey {
                    key: windows::RUN_KEY.into(),
                    value: name,
                },
            });
        }
        for (key, value, command) in windows::disabled_run_values() {
            out.push(StartupEntry {
                name: value.clone(),
                command,
                location: "Registry Run key (disabled)".into(),
                enabled: false,
                source: StartupSource::RunKey { key, value },
            });
        }
        if let Some(appdata) = std::env::var_os("APPDATA") {
            let dir = PathBuf::from(appdata)
                .join("Microsoft/Windows/Start Menu/Programs/Startup");
            file_entries(&dir, &mut out);
        }
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = home() {
        file_entries(&home.join("Library/LaunchAgents"), &mut out);
    }
    #[cfg(target_os = "linux")]
    if let Some(home) = home() {
        file_entries(&home.join(".config/autostart"), &mut out);
    }
    out.sort_by(|a, b| b.enabled.cmp(&a.enabled).then(a.name.cmp(&b.name)));
    out
}

/// The .lnk, .desktop and .plist files of an autostart folder, including the
/// ones that were turned off (they end in `.disabled`).
/// The name this app uses for its own sign-in entry.
pub const SELF_NAME: &str = "SparkPC Antivirus";

/// Turns this app's own sign-in entry on or off.
pub fn set_self_autostart(on: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("could not locate the app: {e}"))?;
    #[cfg(windows)]
    {
        let key = format!("HKCU\\{}", windows::RUN_KEY);
        if on {
            windows::reg(&[
                "add",
                &key,
                "/v",
                SELF_NAME,
                "/t",
                "REG_SZ",
                "/d",
                &format!("\"{}\"", exe.display()),
                "/f",
            ])
            .map(|_| ())
        } else {
            match windows::reg(&["delete", &key, "/v", SELF_NAME, "/f"]) {
                Ok(_) => Ok(()),
                // Nothing installed is not an error.
                Err(e) if e.to_ascii_lowercase().contains("unable to find") => Ok(()),
                Err(e) => Err(e),
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        let path = home()
            .ok_or("no home folder")?
            .join(".config/autostart/sparkpc-antivirus.desktop");
        if on {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(
                &path,
                format!(
                    "[Desktop Entry]\nType=Application\nName={SELF_NAME}\nExec=\"{}\"\nX-GNOME-Autostart-enabled=true\n",
                    exe.display()
                ),
            )
            .map_err(|e| e.to_string())
        } else {
            match std::fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e.to_string()),
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let path = home().ok_or("no home folder")?.join(
            "Library/LaunchAgents/io.github.scorpionlegend.SparkPCAntivirus.plist",
        );
        if on {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(
                &path,
                format!(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
                     <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
                     <plist version=\"1.0\"><dict>\n\
                     <key>Label</key><string>io.github.scorpionlegend.SparkPCAntivirus</string>\n\
                     <key>ProgramArguments</key><array><string>{}</string></array>\n\
                     <key>RunAtLoad</key><true/>\n\
                     </dict></plist>\n",
                    exe.display()
                ),
            )
            .map_err(|e| e.to_string())
        } else {
            match std::fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e.to_string()),
            }
        }
    }
}

/// The .lnk, .desktop and .plist files of an autostart folder, including the
/// ones that were turned off (they end in `.disabled`).
fn file_entries(dir: &Path, out: &mut Vec<StartupEntry>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for item in read.flatten() {
        let path = item.path();
        if !path.is_file() {
            continue;
        }
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if file_name.starts_with('.') {
            continue;
        }
        // Windows metadata files are not startup items.
        let lower = file_name.to_ascii_lowercase();
        if lower == "desktop.ini" || lower == "thumbs.db" {
            continue;
        }
        let off = file_name.ends_with(DISABLED);
        let original = if off {
            dir.join(file_name.trim_end_matches(DISABLED))
        } else {
            path.clone()
        };
        let (name, command) = describe(&original);
        out.push(StartupEntry {
            name,
            command,
            location: dir.display().to_string(),
            enabled: !off,
            source: StartupSource::File(original),
        });
    }
}

/// A readable name and command for a startup file.
fn describe(path: &Path) -> (String, String) {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let stem = path
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    if ext == "desktop" {
        if let Ok(text) = std::fs::read_to_string(path) {
            let field = |key: &str| {
                text.lines()
                    .find_map(|l| l.strip_prefix(key))
                    .map(|v| v.trim().to_string())
                    .filter(|v| !v.is_empty())
            };
            let name = field("Name=").unwrap_or_else(|| stem.clone());
            let command = field("Exec=").unwrap_or_else(|| path.display().to_string());
            return (name, command);
        }
    }
    (stem, path.display().to_string())
}

#[cfg(windows)]
mod windows {
    use super::*;
    use std::os::windows::process::CommandExt;

    /// The current user's Run key.
    pub const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

    /// Never flash a console window from the GUI app.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    pub fn reg(args: &[&str]) -> Result<String, String> {
        let out = std::process::Command::new("reg")
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("could not run reg: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// The values under the HKCU Run key: (name, command).
    pub fn run_values() -> Vec<(String, String)> {
        let mut out = Vec::new();
        let Ok(text) = reg(&["query", &format!("HKCU\\{RUN_KEY}")]) else {
            return out;
        };
        for line in text.lines().skip(1) {
            let line = line.trim();
            let Some(pos) = line.find("REG_") else {
                continue;
            };
            let name = line[..pos].trim().to_string();
            let rest = &line[pos..];
            let command = rest
                .split_once(char::is_whitespace)
                .map(|(_, data)| data.trim().to_string())
                .unwrap_or_default();
            if name.is_empty() || name == "(Default)" || command.is_empty() {
                continue;
            }
            out.push((name, command));
        }
        out
    }

    /// Run values this app turned off earlier: (key, value, command).
    pub fn disabled_run_values() -> Vec<(String, String, String)> {
        read_backup()
    }

    pub fn remove_run_value(key: &str, value: &str, command: &str) -> Result<(), String> {
        let mut backup = read_backup();
        if !backup.iter().any(|(_, v, _)| v == value) {
            backup.push((key.to_string(), value.to_string(), command.to_string()));
            write_backup(&backup)?;
        }
        reg(&["delete", &format!("HKCU\\{key}"), "/v", value, "/f"]).map(|_| ())
    }

    pub fn restore_run_value(_key: &str, value: &str) -> Result<(), String> {
        let mut backup = read_backup();
        let Some(pos) = backup.iter().position(|(_, v, _)| v == value) else {
            return Err(format!("{value} is not in the backup list"));
        };
        let (key, value, command) = backup.remove(pos);
        reg(&[
            "add",
            &format!("HKCU\\{key}"),
            "/v",
            &value,
            "/t",
            "REG_SZ",
            "/d",
            &command,
            "/f",
        ])?;
        write_backup(&backup)
    }

    fn backup_file() -> Option<PathBuf> {
        crate::engine::data_dir().map(|dir| dir.join("startup-disabled.json"))
    }

    fn read_backup() -> Vec<(String, String, String)> {
        let Some(path) = backup_file() else {
            return Vec::new();
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return Vec::new();
        };
        let Ok(serde_json::Value::Array(items)) = serde_json::from_str(&text) else {
            return Vec::new();
        };
        items
            .iter()
            .filter_map(|item| {
                Some((
                    item["key"].as_str()?.to_string(),
                    item["value"].as_str()?.to_string(),
                    item["command"].as_str()?.to_string(),
                ))
            })
            .collect()
    }

    fn write_backup(list: &[(String, String, String)]) -> Result<(), String> {
        let path = backup_file().ok_or("no data folder for this user")?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("could not create {}: {e}", parent.display()))?;
        }
        let items: Vec<serde_json::Value> = list
            .iter()
            .map(|(key, value, command)| {
                serde_json::json!({ "key": key, "value": value, "command": command })
            })
            .collect();
        std::fs::write(&path, serde_json::to_string_pretty(&items).unwrap_or_default())
            .map_err(|e| format!("could not save {}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_entry_can_be_disabled_and_enabled_again() {
        let dir = std::env::temp_dir().join(format!("sparkpc-startup-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("thing.desktop");
        std::fs::write(&file, "[Desktop Entry]\nName=Thing\nExec=thing --run\n").unwrap();

        let mut list = Vec::new();
        file_entries(&dir, &mut list);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Thing");
        assert_eq!(list[0].command, "thing --run");
        assert!(list[0].enabled);

        list[0].set_enabled(false).unwrap();
        assert!(!file.exists());
        assert!(disabled_path(&file).exists());
        let mut list = Vec::new();
        file_entries(&dir, &mut list);
        assert_eq!(list.len(), 1);
        assert!(!list[0].enabled);

        list[0].set_enabled(true).unwrap();
        assert!(file.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
