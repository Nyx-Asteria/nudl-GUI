// SPDX-License-Identifier: GPL-3.0-only
//! Local, opt-in diagnostics. Never accept arbitrary paths, URLs or error text.
use std::{fs, io::{self, Write}, path::{Path, PathBuf}, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};
const LIMIT: u64 = 1024 * 1024;
pub struct Diagnostics { dir: PathBuf, enabled: Mutex<bool> }

impl Diagnostics {
    pub fn open(dir: PathBuf) -> Self {
        let enabled = fs::read(dir.join("diagnostics.enabled")).ok().as_deref() == Some(b"1");
        Self { dir, enabled: Mutex::new(enabled) }
    }
    fn enabled(&self) -> bool { self.enabled.lock().map(|v| *v).unwrap_or(false) }
    fn set_enabled(&self, value: bool) -> io::Result<()> {
        let mut enabled = self.enabled.lock().map_err(|_| io::Error::other("Diagnostics lock unavailable"))?;
        fs::create_dir_all(&self.dir)?;
        let mut tmp = tempfile::NamedTempFile::new_in(&self.dir)?;
        tmp.write_all(if value { b"1" } else { b"0" })?;
        tmp.as_file().sync_all()?;
        tmp.persist(self.dir.join("diagnostics.enabled")).map_err(|e| e.error)?;
        *enabled = value;
        Ok(())
    }
    fn record(&self, level: &str, event: &str) {
        let Ok(enabled) = self.enabled.lock() else { return; };
        if !*enabled { return; }
        // Only static operation identifiers and outcomes are supplied by native callers.
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let line = format!("{stamp} [{level}] {event}\n");
        let _ = append_bounded(&self.dir, line.as_bytes());
    }
}
fn append_bounded(dir: &Path, line: &[u8]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let path = dir.join("NUDL-GUI.log");
    let previous = dir.join("NUDL-GUI.previous.log");
    if fs::metadata(&path).map(|m|m.len()).unwrap_or(0).saturating_add(line.len() as u64)>LIMIT {
        match fs::remove_file(&previous) {
            Ok(()) => (),
            Err(e) if e.kind()==io::ErrorKind::NotFound => (),
            Err(e) => return Err(e),
        }
        fs::rename(&path,&previous)?;
    }
    fs::OpenOptions::new().create(true).append(true).open(path)?.write_all(line)
}
pub fn record(app: &tauri::AppHandle, level: &'static str, event: &'static str) {
    use tauri::Manager;
    if let Some(state)=app.try_state::<Diagnostics>() { state.record(level,event); }
}
#[tauri::command]
pub fn diagnostics_enabled(app: tauri::AppHandle) -> bool {
    use tauri::Manager;
    app.state::<Diagnostics>().enabled()
}
#[tauri::command]
pub fn diagnostics_set(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    use tauri::Manager;
    app.state::<Diagnostics>().set_enabled(enabled).map_err(|e|e.to_string())
}
/// Open only the application's own diagnostic directory, never a frontend-supplied path.
#[tauri::command]
pub fn diagnostics_open_folder(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    use tauri_plugin_opener::OpenerExt;
    let state=app.state::<Diagnostics>();
    fs::create_dir_all(&state.dir).map_err(|e|e.to_string())?;
    app.opener().open_path(state.dir.to_string_lossy().into_owned(), None::<&str>).map_err(|e|e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opt_in_and_bounded_rotation() {
        let dir=tempfile::tempdir().unwrap();
        let state=Diagnostics::open(dir.path().to_owned());
        state.record("Status","ignored");
        assert!(!dir.path().join("NUDL-GUI.log").exists());
        state.set_enabled(true).unwrap();
        assert!(Diagnostics::open(dir.path().to_owned()).enabled());
        fs::write(dir.path().join("NUDL-GUI.log"),vec![b'x';LIMIT as usize]).unwrap();
        state.record("Status","started");
        assert!(dir.path().join("NUDL-GUI.previous.log").exists());
        assert!(fs::read_to_string(dir.path().join("NUDL-GUI.log")).unwrap().contains("[Status] started"));
        state.set_enabled(false).unwrap();
        let before=fs::read(dir.path().join("NUDL-GUI.log")).unwrap();
        state.record("Error","ignored");
        assert_eq!(before,fs::read(dir.path().join("NUDL-GUI.log")).unwrap());
    }
}
