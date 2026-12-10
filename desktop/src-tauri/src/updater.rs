// SPDX-License-Identifier: GPL-3.0-only
use serde::{Deserialize, Serialize};
use semver::Version;
use std::time::Duration;

const RELEASE_API: &str = "https://api.github.com/repos/Nyx-Asteria/nudl-GUI/releases/latest";
const RELEASES_PAGE: &str = "https://github.com/Nyx-Asteria/nudl-GUI/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    body: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Candidate {
    pub current_version: String,
    pub version: String,
    pub notes: String,
    pub release_page: &'static str,
}

fn candidate(current: &str, release: Release) -> Result<Option<Candidate>, String> {
    if release.draft || release.prerelease { return Ok(None); }
    let current_version = Version::parse(current).map_err(|e| format!("Invalid application version: {e}"))?;
    let tag = release.tag_name.strip_prefix('v').unwrap_or(&release.tag_name);
    let version = Version::parse(tag).map_err(|e| format!("Invalid release version: {e}"))?;
    if !version.pre.is_empty() || version <= current_version { return Ok(None); }
    Ok(Some(Candidate {
        current_version: current_version.to_string(),
        version: version.to_string(),
        notes: release.body.unwrap_or_default().chars().take(24000).collect(),
        release_page: RELEASES_PAGE,
    }))
}

/// Discovery only. No binary is fetched or trusted by this command.
#[tauri::command]
pub async fn update_check() -> Result<Option<Candidate>, String> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("NUDL-GUI/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none())
        .build().map_err(|e| format!("Update check unavailable: {e}"))?;
    let response = client.get(RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .send().await.map_err(|e| format!("Update check failed: {e}"))?;
    if response.status() == reqwest::StatusCode::NOT_FOUND { return Ok(None); }
    let response = response.error_for_status().map_err(|e| format!("Update check failed: {e}"))?;
    let release = response.json::<Release>().await.map_err(|e| format!("Invalid release metadata: {e}"))?;
    candidate(env!("CARGO_PKG_VERSION"), release)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn release(tag: &str) -> Release {
        Release { tag_name: tag.into(), draft: false, prerelease: false, body: Some("Notes".into()) }
    }
    #[test]
    fn only_newer_stable_versions_are_offered() {
        assert_eq!(candidate("1.1.0", release("v1.10.0")).unwrap().unwrap().version, "1.10.0");
        for tag in ["1.1.0", "v1.0.9", "v1.2.0-rc.1"] {
            assert!(candidate("1.1.0", release(tag)).unwrap().is_none());
        }
        assert!(candidate("1.1.0", release("invalid")).is_err());
        let mut r = release("v2.0.0");
        r.draft = true;
        assert!(candidate("1.1.0", r).unwrap().is_none());
        let mut r = release("v2.0.0");
        r.prerelease = true;
        assert!(candidate("1.1.0", r).unwrap().is_none());
    }
}
