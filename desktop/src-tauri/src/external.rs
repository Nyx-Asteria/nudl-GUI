// SPDX-License-Identifier: GPL-3.0-only
use std::path::PathBuf;
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn choose_folder(app:tauri::AppHandle)->Result<Option<String>,String>{
    tauri::async_runtime::spawn_blocking(move||{
        app.dialog().file().blocking_pick_folder().map(|p| {
            p.into_path().map_err(|e|e.to_string())?.into_os_string().into_string().map_err(|_|"Folder path is not Unicode".to_owned())
        }).transpose()
    }).await.map_err(|e|e.to_string())?
}

#[tauri::command]
pub async fn external_verify(app:tauri::AppHandle, directory:String, progress:tauri::ipc::Channel<nudl::service::Progress>)->Result<(),String>{
    crate::diagnostics::record(&app,"Status","verify.external.started");
    let result:Result<(),String>=async {
        let _operation = crate::operations::GATE.work()?;
        let path=PathBuf::from(directory);
        if !path.is_absolute() || !path.is_dir(){return Err("Select an existing firmware directory".into());}
        let path=path.canonicalize().map_err(|e|e.to_string())?;
        let root=crate::storage::root(&app);
        if let Ok(root)=root.canonicalize(){
            if path.starts_with(&root)||root.starts_with(&path){return Err("Use managed Library verification for firmware in the storage root".into());}
        }
        nudl::service::verify_firmware(&path,4,|event|{let _=progress.send(event);}).await.map_err(|e|format!("{e:#}"))
    }.await;
    match &result {
        Ok(())=>crate::diagnostics::record(&app,"Status","verify.external.completed"),
        Err(_)=>crate::diagnostics::record(&app,"Error","verify.external.failed"),
    }
    result
}
