// SPDX-License-Identifier: GPL-3.0-only
use std::path::{Path, PathBuf};
use tauri::Manager;

#[tauri::command]
pub fn default_storage(app: tauri::AppHandle) -> Result<String, String> {
    let root = app.path().document_dir().map_err(|e| e.to_string())?.join("NUDL-GUI");
    root.into_os_string().into_string().map_err(|_| "Documents path is not valid Unicode".into())
}

/// Reject path traversal and platform-specific path separators in catalog identifiers.
fn safe_segment(value: &str) -> Result<&str, String> {
    if value.is_empty() || value == "." || value == ".." ||
        value.ends_with(['.', ' ']) ||
        value.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')) {
        return Err("Invalid storage path component".into());
    }
    let stem = value.split('.').next().unwrap_or("").to_ascii_uppercase();
    if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") ||
        ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit()) {
        return Err("Reserved storage path component".into());
    }
    Ok(value)
}

pub fn package_path(root: &Path, brand: &str, vehicle_name: &str, package: &str) -> Result<PathBuf, String> {
    if !root.is_absolute() { return Err("Storage root must be absolute".into()); }
    let mut path = root.to_path_buf();
    for value in [brand, vehicle_name, package] { path.push(safe_segment(value)?); }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unsafe_segments() {
        for s in ["", ".", "..", "../test", "a/b", "a\\b", "C:drive", "CON", "nul.txt", "a."] {
            assert!(safe_segment(s).is_err(), "{s}");
        }
        assert!(safe_segment("DL322.USA.0000.V015.012.260507").is_ok());
    }
}

#[derive(serde::Serialize,serde::Deserialize)]
struct Preferences { root: PathBuf }
pub struct Storage(pub PathBuf);
impl Storage {
    pub fn open(app:&tauri::AppHandle)->Result<Self,String>{
        let file=app.path().app_data_dir().map_err(|e|e.to_string())?.join("storage.json");
        let root=match std::fs::read(file){
            Ok(data)=>serde_json::from_slice::<Preferences>(&data).map_err(|e|e.to_string())?.root,
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>app.path().document_dir().map_err(|e|e.to_string())?.join("NUDL-GUI"),
            Err(e)=>return Err(e.to_string()),
        };
        if !root.is_absolute(){return Err("Storage root must be absolute".into());}
        Ok(Self(root))
    }
}
pub fn root(app:&tauri::AppHandle)->PathBuf {app.state::<Storage>().0.clone()}
#[tauri::command]
pub fn storage_current(app:tauri::AppHandle)->String{root(&app).to_string_lossy().into_owned()}
/// Stage a location for next launch so running operations cannot change roots.
#[tauri::command]
pub fn storage_set(app:tauri::AppHandle, location:Option<String>)->Result<String,String>{
    let _operation = crate::operations::GATE.work()?;
    use std::io::Write;
    let path=match location {
        Some(s)=>PathBuf::from(s),
        None=>app.path().document_dir().map_err(|e|e.to_string())?.join("NUDL-GUI"),
    };
    if !path.is_absolute(){return Err("Enter an absolute directory path".into());}
    std::fs::create_dir_all(&path).map_err(|e|e.to_string())?;
    let path=path.canonicalize().map_err(|e|e.to_string())?;
    let dir=app.path().app_data_dir().map_err(|e|e.to_string())?;
    let mut tmp=tempfile::NamedTempFile::new_in(&dir).map_err(|e|e.to_string())?;
    let data=serde_json::to_vec(&Preferences{root:path.clone()}).map_err(|e|e.to_string())?;
    tmp.write_all(&data).and_then(|_|tmp.as_file().sync_all()).map_err(|e|e.to_string())?;
    tmp.persist(dir.join("storage.json")).map_err(|e|e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}
