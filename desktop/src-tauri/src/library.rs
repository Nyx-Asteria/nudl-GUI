// SPDX-License-Identifier: GPL-3.0-only
use std::{fs, path::{Path,PathBuf}};
use serde::Serialize;
use crate::queue::Package;
#[derive(Serialize)]
pub struct Entry { pub media_type:Option<String>, pub package:Package, pub path:PathBuf, pub verified:bool, pub complete:bool }
fn marker(path:&Path)->Result<PathBuf,String>{
    let name=path.file_name().and_then(|n|n.to_str()).ok_or("Invalid package name")?;
    Ok(path.with_file_name(format!(".{name}.nudl-verified")))
}
fn complete_marker(path:&Path)->PathBuf { path.with_file_name(format!(".{}.nudl-complete",path.file_name().unwrap_or_default().to_string_lossy())) }
fn is_complete(path:&Path)->bool { fs::symlink_metadata(complete_marker(path)).map(|m|m.is_file()).unwrap_or(false) }
pub fn mark_complete(path:&Path)->Result<(),String>{fs::File::create(complete_marker(path)).and_then(|f|f.sync_all()).map_err(|e|e.to_string())}
pub fn clear_complete(path:&Path)->Result<(),String>{match fs::remove_file(complete_marker(path)){Ok(())=>Ok(()),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(()),Err(e)=>Err(e.to_string())}}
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
pub(crate) fn scan(root:&Path)->Result<Vec<Entry>,String>{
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
        let media_type=read_media(&path);
        let complete=verified||is_complete(&path);
        out.push(Entry{package,path,verified,media_type,complete});
    }}}
    out.sort_by(|a,b|a.path.cmp(&b.path));Ok(out)
}
#[tauri::command]
pub async fn library_list(app:tauri::AppHandle)->Result<Vec<Entry>,String>{
    use tauri::Manager;
    let root=crate::storage::root(&app);
    tauri::async_runtime::spawn_blocking(move||scan(&root)).await.map_err(|e|e.to_string())?
}

#[tauri::command]
pub async fn library_verify(app:tauri::AppHandle, package:Package, progress:tauri::ipc::Channel<nudl::service::Progress>)->Result<(),String>{
    crate::diagnostics::record(&app,"Status","verify.managed.started");
    let result:Result<(),String>=async {
        let _operation = crate::operations::GATE.work()?;
        use tauri::Manager;
        let root=crate::storage::root(&app);
        let version=package.versions.first().ok_or("Missing version")?;
        let path=crate::storage::package_path(&root,&package.brand,&package.name,version)?;
        let entries=scan(&root)?;
        if !entries.iter().any(|e|e.path==path&&e.package==package&&e.complete){return Err("Package is not in the managed library".into());}
        let _lock=crate::ownership::reserve(&root,&path,&package)?;
        clear_verified(&path)?;
        nudl::service::verify_firmware(&path,4,|event|{let _=progress.send(event);}).await.map_err(|e|format!("{e:#}"))?;
        mark_verified(&path)
    }.await;
    match &result {
        Ok(())=>crate::diagnostics::record(&app,"Status","verify.managed.completed"),
        Err(_)=>crate::diagnostics::record(&app,"Error","verify.managed.failed"),
    }
    result
}

fn media_path(path:&Path)->Result<PathBuf,String>{
    let name=path.file_name().and_then(|n|n.to_str()).ok_or("Invalid package name")?;
    Ok(path.with_file_name(format!(".{name}.nudl-media")))
}
fn valid_media(s:&str)->bool{matches!(s,"USB"|"SD"|"DVD"|"USB/DVD")}
fn read_media(path:&Path)->Option<String>{
    let p=media_path(path).ok()?;
    let m=fs::symlink_metadata(&p).ok()?;
    if !m.is_file()||m.len()>32{return None;}
    fs::read_to_string(p).ok().filter(|s|valid_media(s))
}
pub fn save_media(path:&Path,media:&str)->Result<(),String>{
    use std::io::Write;
    if !valid_media(media){return Err("Unknown media type".into());}
    let p=media_path(path)?;
    if let Ok(m)=fs::symlink_metadata(&p){if !m.is_file(){return Err("Unsafe media metadata".into());}}
    let mut f=tempfile::NamedTempFile::new_in(p.parent().ok_or("Missing parent")?).map_err(|e|e.to_string())?;
    f.write_all(media.as_bytes()).and_then(|_|f.as_file().sync_all()).map_err(|e|e.to_string())?;
    f.persist(p).map_err(|e|e.to_string())?;
    Ok(())
}
