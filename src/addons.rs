//! Installed browser extensions of the Chromium family (Chrome, Edge, Brave,
//! Chromium, Vivaldi) and a warning score for the access they ask for.
//!
//! Nothing here claims an extension is malware - it lists the permissions a
//! person should look at before keeping it.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Addon {
    pub name: String,
    pub browser: &'static str,
    pub version: String,
    /// The extension folder (the whole thing is what gets removed).
    pub path: PathBuf,
    /// Access worth a warning (empty means nothing alarming).
    pub warnings: Vec<&'static str>,
}

struct Browser {
    name: &'static str,
    root: PathBuf,
}

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

fn browser_roots() -> Vec<Browser> {
    let mut out = Vec::new();
    #[cfg(windows)]
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let local = PathBuf::from(local);
        out.push(Browser { name: "Chrome", root: local.join("Google/Chrome/User Data") });
        out.push(Browser { name: "Edge", root: local.join("Microsoft/Edge/User Data") });
        out.push(Browser { name: "Brave", root: local.join("BraveSoftware/Brave-Browser/User Data") });
        out.push(Browser { name: "Chromium", root: local.join("Chromium/User Data") });
        out.push(Browser { name: "Vivaldi", root: local.join("Vivaldi/User Data") });
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = home() {
        let support = home.join("Library/Application Support");
        out.push(Browser { name: "Chrome", root: support.join("Google/Chrome") });
        out.push(Browser { name: "Edge", root: support.join("Microsoft Edge") });
        out.push(Browser { name: "Brave", root: support.join("BraveSoftware/Brave-Browser") });
        out.push(Browser { name: "Chromium", root: support.join("Chromium") });
        out.push(Browser { name: "Vivaldi", root: support.join("Vivaldi") });
    }
    #[cfg(target_os = "linux")]
    if let Some(home) = home() {
        out.push(Browser { name: "Chrome", root: home.join(".config/google-chrome") });
        out.push(Browser { name: "Edge", root: home.join(".config/microsoft-edge") });
        out.push(Browser { name: "Brave", root: home.join(".config/BraveSoftware/Brave-Browser") });
        out.push(Browser { name: "Chromium", root: home.join(".config/chromium") });
        out.push(Browser { name: "Vivaldi", root: home.join(".config/vivaldi") });
    }
    out.retain(|browser| browser.root.is_dir());
    out
}

/// Every extension installed for this user, in the Chromium browsers.
pub fn installed() -> Vec<Addon> {
    let mut out = Vec::new();
    for browser in browser_roots() {
        read_browser(browser.name, &browser.root, &mut out);
    }
    out.sort_by(|a, b| b.warnings.len().cmp(&a.warnings.len()).then(a.name.cmp(&b.name)));
    out
}

/// Extensions asking for more access than they usually need.
pub fn suspicious() -> Vec<Addon> {
    installed()
        .into_iter()
        .filter(|addon| addon.warnings.len() >= 2)
        .collect()
}

/// Reads `<root>/<Profile>/Extensions/<id>/<version>/manifest.json`.
fn read_browser(browser: &'static str, root: &Path, out: &mut Vec<Addon>) {
    let Ok(profiles) = std::fs::read_dir(root) else {
        return;
    };
    for profile in profiles.flatten() {
        let extensions = profile.path().join("Extensions");
        let Ok(items) = std::fs::read_dir(&extensions) else {
            continue;
        };
        for item in items.flatten() {
            let folder = item.path();
            // The manifest lives in a version subfolder: take the newest one.
            let mut versions: Vec<PathBuf> = std::fs::read_dir(&folder)
                .map(|read| read.flatten().map(|e| e.path()).collect())
                .unwrap_or_default();
            versions.sort();
            let Some(version_dir) = versions.pop() else {
                continue;
            };
            let manifest = version_dir.join("manifest.json");
            let Some((name, version, permissions)) = read_manifest(&manifest) else {
                continue;
            };
            out.push(Addon {
                name,
                browser,
                version,
                path: folder,
                warnings: warnings_for(&permissions),
            });
        }
    }
}

/// (name, version, permissions) of a manifest, if it can be read.
fn read_manifest(path: &Path) -> Option<(String, String, Vec<String>)> {
    let text = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let id = path
        .parent()?
        .parent()?
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = match value["name"].as_str() {
        // Localized names ("__MSG_appName__") are not resolved: show the id.
        Some(name) if !name.starts_with("__MSG_") => name.to_string(),
        _ => id,
    };
    let version = value["version"].as_str().unwrap_or("").to_string();
    let mut permissions = Vec::new();
    for key in ["permissions", "host_permissions", "optional_permissions"] {
        if let Some(items) = value[key].as_array() {
            permissions.extend(
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(|s| s.to_string())),
            );
        }
    }
    Some((name, version, permissions))
}

/// The warnings a permission list deserves.
fn warnings_for(permissions: &[String]) -> Vec<&'static str> {
    let has = |wanted: &str| permissions.iter().any(|p| p == wanted);
    let mut out = Vec::new();
    if has("<all_urls>") || has("*://*/*") || has("http://*/*") && has("https://*/*") {
        out.push("can read every page you visit");
    }
    if has("cookies") {
        out.push("can read your cookies");
    }
    if has("history") {
        out.push("can read your browsing history");
    }
    if has("debugger") {
        out.push("can control the browser itself");
    }
    if has("proxy") {
        out.push("can change your proxy settings");
    }
    if has("nativeMessaging") {
        out.push("can talk to programs on your PC");
    }
    if has("management") {
        out.push("can control your other extensions");
    }
    if has("clipboardRead") {
        out.push("can read your clipboard");
    }
    if has("downloads") {
        out.push("can read your downloads");
    }
    if has("webRequest") || has("webRequestBlocking") {
        out.push("can watch or change web traffic");
    }
    out
}

/// Moves an extension folder into the quarantine folder. Returns where it is kept.
pub fn quarantine(extension: &Path, dir: &Path, id: u32) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    let name = extension
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "addon".into());
    let stored = dir.join(format!("{id:04}-{name}.addon"));
    std::fs::rename(extension, &stored)
        .map_err(|e| format!("could not move {}: {e}", extension.display()))?;
    Ok(stored)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broad_permissions_earn_warnings() {
        let narrow = warnings_for(&["storage".into(), "activeTab".into()]);
        assert!(narrow.is_empty());
        let broad = warnings_for(&[
            "<all_urls>".into(),
            "cookies".into(),
            "webRequest".into(),
        ]);
        assert_eq!(broad.len(), 3);
        assert!(broad[0].contains("every page"));
    }

    #[test]
    fn manifests_are_read_from_a_profile_tree() {
        let root = std::env::temp_dir().join(format!("sparkpc-addons-{}", std::process::id()));
        let profile = root.join("Default");
        let version_dir = profile.join("Extensions").join("abc123").join("1.2.3");
        std::fs::create_dir_all(&version_dir).unwrap();
        std::fs::write(
            version_dir.join("manifest.json"),
            r#"{
                "name": "Test Extension",
                "version": "1.2.3",
                "permissions": ["cookies", "history"],
                "host_permissions": ["<all_urls>"]
            }"#,
        )
        .unwrap();

        let mut found = Vec::new();
        read_browser("Test", &root, &mut found);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Test Extension");
        assert_eq!(found[0].browser, "Test");
        assert_eq!(found[0].version, "1.2.3");
        assert_eq!(found[0].warnings.len(), 3);
        assert_eq!(found[0].path, profile.join("Extensions").join("abc123"));

        // ...and the folder can be moved to quarantine and back.
        let held = root.join("held");
        let stored = quarantine(&found[0].path, &held, 3).unwrap();
        assert!(!found[0].path.exists());
        assert!(stored.is_dir());
        std::fs::rename(&stored, &found[0].path).unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }
}
