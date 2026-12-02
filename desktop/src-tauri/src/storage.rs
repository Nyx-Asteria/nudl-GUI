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

pub fn package_path(root: &Path, region: &str, brand: &str, model: &str, package: &str) -> Result<PathBuf, String> {
    if !root.is_absolute() { return Err("Storage root must be absolute".into()); }
    let mut path = root.to_path_buf();
    for value in [region, brand, model, package] { path.push(safe_segment(value)?); }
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
