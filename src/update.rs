//! Checking GitHub for a newer release of the app itself.

use std::time::Duration;

/// The GitHub API entry for the newest published release.
pub const RELEASE_API: &str =
    "https://api.github.com/repos/scorpionlegend/sparkpc-antivirus/releases/latest";

/// Where a person can download the newest release.
pub const RELEASE_PAGE: &str =
    "https://github.com/scorpionlegend/sparkpc-antivirus/releases/latest";

/// The tag of the newest release, e.g. "0.6.0" (the "v" is stripped).
pub fn fetch_latest_tag() -> Result<String, String> {
    let response = ureq::get(RELEASE_API)
        .timeout(Duration::from_secs(20))
        .call()
        .map_err(|e| format!("could not check for updates: {e}"))?;
    let text = response
        .into_string()
        .map_err(|e| format!("could not read the response: {e}"))?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("unexpected response: {e}"))?;
    value["tag_name"]
        .as_str()
        .map(|tag| tag.trim_start_matches('v').to_string())
        .ok_or_else(|| "the release has no tag".to_string())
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
    #[ignore]
    fn fetch_the_latest_release() {
        let tag = fetch_latest_tag().unwrap();
        println!("latest tag: {tag}");
    }
}
