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
pub async fn update_check(app: tauri::AppHandle) -> Result<Option<Candidate>, String> {
    let result=check_release().await;
    let (level,event)=match &result { Ok(Some(_))=>("Status","update.available"), Ok(None)=>("Status","update.current"), Err(_)=>("Warning","update.check_failed") };
    crate::diagnostics::record(&app,level,event);
    result
}

async fn check_release() -> Result<Option<Candidate>, String> {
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
    fn updater_commands_are_mutually_exclusive() {
        let state = InstallState::default();
        let guard = state.begin_command().unwrap();
        assert!(state.begin_command().is_err());
        drop(guard);
        assert!(state.begin_command().is_ok());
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

#[cfg(windows)]
const MANIFEST: &str = "https://github.com/Nyx-Asteria/nudl-GUI/releases/latest/download/latest.json";

#[tauri::command]
pub fn update_install_supported() -> bool {
    cfg!(windows) && option_env!("NUDL_UPDATER_PUBLIC_KEY").is_some_and(|key| !key.trim().is_empty())
        && option_env!("NUDL_INSTALLED_BUILD") == Some("1")
}

#[derive(Default)]
pub struct InstallState {
    #[cfg(windows)]
    pending: std::sync::Mutex<Option<(tauri_plugin_updater::Update, Vec<u8>)>>,
    command_active: std::sync::atomic::AtomicBool,
}

struct CommandGuard<'a>(&'a std::sync::atomic::AtomicBool);
impl Drop for CommandGuard<'_> {
    fn drop(&mut self) { self.0.store(false, std::sync::atomic::Ordering::Release); }
}
impl InstallState {
    fn begin_command(&self) -> Result<CommandGuard<'_>, String> {
        use std::sync::atomic::Ordering;
        self.command_active.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| "Another updater operation is already active".to_string())?;
        Ok(CommandGuard(&self.command_active))
    }
}

#[derive(Clone, Serialize)]
pub struct DownloadProgress { downloaded: u64, total: Option<u64> }

#[tauri::command]
pub async fn update_download(app: tauri::AppHandle, version: String, progress: tauri::ipc::Channel<DownloadProgress>) -> Result<(), String> {
    crate::diagnostics::record(&app,"Status","update.download_started");
    let result=download_signed(&app,version,progress).await;
    match &result {
        Ok(())=>crate::diagnostics::record(&app,"Status","update.download_verified"),
        Err(_)=>crate::diagnostics::record(&app,"Error","update.download_failed"),
    }
    result
}

async fn download_signed(app: &tauri::AppHandle, version: String, progress: tauri::ipc::Channel<DownloadProgress>) -> Result<(), String> {
    if !update_install_supported() { return Err("Signed installation is unavailable for this build".into()); }
    #[cfg(windows)]
    {
        use tauri::{Manager, Url};
        use tauri_plugin_updater::UpdaterExt;
        let state = app.state::<InstallState>();
        let _command = state.begin_command()?;
        *state.pending.lock().map_err(|_| "Update state unavailable")? = None;
        let expected = Version::parse(&version).map_err(|e| e.to_string())?;
        let current = Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
        if expected <= current || !expected.pre.is_empty() { return Err("Update must be a newer stable version".into()); }
        let key = option_env!("NUDL_UPDATER_PUBLIC_KEY").ok_or("Missing updater public key")?;
        let updater = app.updater_builder()
            .pubkey(key)
            .endpoints(vec![Url::parse(MANIFEST).map_err(|e| e.to_string())?]).map_err(|e| e.to_string())?
            .timeout(Duration::from_secs(300))
            .restart_after_install(true)
            .build().map_err(|e| e.to_string())?;
        let update = updater.check().await.map_err(|e| e.to_string())?.ok_or("Signed update not available")?;
        if update.version != expected.to_string() { return Err("Release changed; check for updates again".into()); }
        let mut downloaded = 0u64;
        let bytes = update.download(|chunk, total| {
            downloaded = downloaded.saturating_add(chunk as u64);
            let _ = progress.send(DownloadProgress { downloaded, total });
        }, || {}).await.map_err(|e| format!("Signed download failed: {e}"))?;
        *state.pending.lock().map_err(|_| "Update state unavailable")? = Some((update, bytes));
        Ok(())
    }
    #[cfg(not(windows))]
    { let _ = (app, version, progress); Err("Use your system package manager".into()) }
}

#[tauri::command]
pub fn update_cancel_pending(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    let state = app.state::<InstallState>();
    let _command = state.begin_command()?;
    #[cfg(windows)]
    { *state.pending.lock().map_err(|_| "Update state unavailable")? = None; }
    crate::diagnostics::record(&app,"Status","update.pending_cleared");
    Ok(())
}

#[tauri::command]
pub fn update_install(app: tauri::AppHandle) -> Result<bool, String> {
    if !update_install_supported() { return Err("Signed installation is unavailable for this build".into()); }
    #[cfg(windows)]
    {
        use tauri::Manager;
        let state = app.state::<InstallState>();
        let _command = state.begin_command()?;
        let Ok(_gate) = crate::operations::GATE.install() else { return Ok(false); };
        if app.state::<crate::queue::Queue>().has_queued_work()? { return Ok(false); }
        let mut pending = state.pending.lock().map_err(|_| "Update state unavailable")?;
        let (update, bytes) = pending.as_ref().ok_or("No verified update downloaded")?;
        crate::diagnostics::record(&app,"Status","update.install_launch");
        if let Err(e)=update.install(bytes) {
            crate::diagnostics::record(&app,"Error","update.install_failed");
            return Err(format!("Installation failed: {e}"));
        }
        *pending = None;
        Ok(true)
    }
    #[cfg(not(windows))]
    { let _ = app; Err("Use your system package manager".into()) }
}
