// SPDX-License-Identifier: GPL-3.0-only
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod storage;
mod queue;
mod ownership;
mod library;
mod external;
mod usb;

#[tauri::command]
async fn catalog(region: Option<String>) -> Result<Vec<nudl::catalog::BrandCatalog>, String> {
    nudl::catalog::load_catalog(region.as_deref()).await.map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn open_resource(app: tauri::AppHandle, resource: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let url = match resource.as_str() {
        "upstream" => "https://github.com/chenxiaolong/nudl",
        "gui" => "https://github.com/Nyx-Asteria/nudl-GUI",
        "documentation" => "https://github.com/Nyx-Asteria/nudl-GUI/blob/1.0.0/docs/README.md",
        "tutorial" => "https://github.com/Nyx-Asteria/nudl-GUI/blob/1.0.0/docs/TUTORIAL.md",
        _ => return Err("Unknown resource".into()),
    };
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

fn main() {
    rustls::crypto::ring::default_provider().install_default()
        .expect("initialize TLS provider");
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            use tauri::Manager;
            let queue=queue::Queue::open(app.path().app_data_dir()?).map_err(std::io::Error::other)?;
            app.manage(queue);
            app.manage(storage::Storage::open(app.handle()).map_err(std::io::Error::other)?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![open_resource, catalog, storage::default_storage, storage::storage_current, storage::storage_set, queue::enqueue, queue::queue_list, queue::queue_remove, queue::queue_start, queue::queue_run, queue::queue_active, queue::queue_stop_after_current, queue::queue_stop_pending, queue::queue_pause, queue::queue_pause_pending, library::library_list, library::library_verify, external::choose_folder, external::external_verify, usb::usb_export])
        .run(tauri::generate_context!())
        .expect("run NUDL desktop");
}
