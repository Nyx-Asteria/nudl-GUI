// SPDX-License-Identifier: GPL-3.0-only
use std::{fs, path::{Path,PathBuf}};
use serde::Serialize;
use crate::queue::Package;
#[derive(Serialize)]
pub struct Entry { package:Package, path:PathBuf, verified:bool }
fn marker(path:&Path)->Result<PathBuf,String>{
    let name=path.file_name().and_then(|n|n.to_str()).ok_or("Invalid package name")?;
    Ok(path.with_file_name(format!(".{name}.nudl-verified")))
}
pub fn clear_verified(path:&Path)->Result<(),String>{
    match fs::remove_file(marker(path)?) {Ok(())=>Ok(()),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(()),Err(e)=>Err(e.to_string())}
}
pub fn mark_verified(path:&Path)->Result<(),String>{
    let marker=marker(path)?;
    let f=fs::OpenOptions::new().write(true).create_new(true).open(marker).map_err(|e|e.to_string())?;
    f.sync_all().map_err(|e|e.to_string())
}
fn dirs(path:&Path)->Result<Vec<PathBuf>,String>{
    let mut out=Vec::new();
    for entry in fs::read_dir(path).map_err(|e|e.to_string())? {
        let entry=entry.map_err(|e|e.to_string())?;
        if entry.file_type().map_err(|e|e.to_string())?.is_dir(){out.push(entry.path());}
    }
    Ok(out)
}
fn scan(root:&Path)->Result<Vec<Entry>,String>{
    if !root.exists(){return Ok(Vec::new());}
    let mut out=Vec::new();
    for brand in dirs(root)? {for vehicle in dirs(&brand)? {for path in dirs(&vehicle)? {
        let Some(name)=path.file_name().and_then(|n|n.to_str()) else{continue};
        let owner=path.with_file_name(format!(".{name}.nudl-owner.json"));
        let Ok(meta)=fs::symlink_metadata(&owner) else{continue};
        if !meta.is_file()||meta.len()>1024*1024{continue;}
        let Ok(data)=fs::read(owner) else{continue};
        let Ok(package)=serde_json::from_slice::<Package>(&data) else{continue};
        let Some(version)=package.versions.first() else{continue};
        if crate::storage::package_path(root,&package.brand,&package.name,version).ok().as_ref()!=Some(&path){continue;}
        let verified=fs::symlink_metadata(marker(&path)?).map(|m|m.is_file()).unwrap_or(false);
        out.push(Entry{package,path,verified});
    }}}
    out.sort_by(|a,b|a.path.cmp(&b.path));Ok(out)
}
#[tauri::command]
pub async fn library_list(app:tauri::AppHandle)->Result<Vec<Entry>,String>{
    use tauri::Manager;
    let root=app.path().document_dir().map_err(|e|e.to_string())?.join("NUDL-GUI");
    tauri::async_runtime::spawn_blocking(move||scan(&root)).await.map_err(|e|e.to_string())?
}

#[tauri::command]
pub async fn library_verify(app:tauri::AppHandle, package:Package, progress:tauri::ipc::Channel<nudl::service::Progress>)->Result<(),String>{
    use tauri::Manager;
    let root=app.path().document_dir().map_err(|e|e.to_string())?.join("NUDL-GUI");
    let version=package.versions.first().ok_or("Missing version")?;
    let path=crate::storage::package_path(&root,&package.brand,&package.name,version)?;
    let entries=scan(&root)?;
    if !entries.iter().any(|e|e.path==path&&e.package==package){return Err("Package is not in the managed library".into());}
    let _lock=crate::ownership::reserve(&root,&path,&package)?;
    clear_verified(&path)?;
    nudl::service::verify_firmware(&path,4,|event|{let _=progress.send(event);}).await.map_err(|e|format!("{e:#}"))?;
    mark_verified(&path)
}
