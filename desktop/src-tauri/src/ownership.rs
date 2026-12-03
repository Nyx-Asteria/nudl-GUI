// SPDX-License-Identifier: GPL-3.0-only
use std::{fs::{self, File, OpenOptions}, io::{Read, Write}, path::Path};
use crate::queue::Package;

/// Keep an exclusive advisory lock outside the firmware tree for the entire transfer.
pub fn reserve(root: &Path, path: &Path, package: &Package) -> Result<File, String> {
    let parent=path.parent().ok_or("Missing parent")?;
    fs::create_dir_all(parent).map_err(|e|e.to_string())?;
    let root=root.canonicalize().map_err(|e|e.to_string())?;
    let parent=parent.canonicalize().map_err(|e|e.to_string())?;
    if !parent.starts_with(&root) {return Err("Destination escapes storage root".into());}
    let name=path.file_name().ok_or("Missing firmware name")?.to_str().ok_or("Invalid firmware name")?;
    let metadata=parent.join(format!(".{name}.nudl-owner.json"));
    let lockpath=parent.join(format!(".{name}.nudl-lock"));
    for p in [&metadata,&lockpath] {
        if let Ok(m)=fs::symlink_metadata(p) {if !m.is_file() || m.file_type().is_symlink(){return Err("Unsafe ownership file".into());}}
    }
    let lock=OpenOptions::new().read(true).write(true).create(true).truncate(false).open(lockpath).map_err(|e|e.to_string())?;
    fs2::FileExt::try_lock_exclusive(&lock).map_err(|e|format!("Package is in use: {e}"))?;
    match fs::symlink_metadata(path) {
        Ok(m)=>{
            if !m.is_dir() || m.file_type().is_symlink(){return Err("Unsafe firmware destination".into());}
            let mut data=String::new();
            File::open(&metadata).map_err(|_|"Existing directory has no ownership record")?.take(1024*1024).read_to_string(&mut data).map_err(|e|e.to_string())?;
            let existing:Package=serde_json::from_str(&data).map_err(|e|e.to_string())?;
            if &existing!=package{return Err("Firmware identity collision".into());}
        }
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{
            // Never replace a preexisting record. A crash during reservation fails closed.
            let mut f=OpenOptions::new().write(true).create_new(true).open(&metadata).map_err(|e|e.to_string())?;
            let data=serde_json::to_vec(package).map_err(|e|e.to_string())?;
            f.write_all(&data).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;
            fs::create_dir(path).map_err(|e|e.to_string())?;
        }
        Err(e)=>return Err(e.to_string()),
    }
    Ok(lock)
}
