// SPDX-License-Identifier: GPL-3.0-only
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod storage;
mod queue;
mod ownership;
mod library;
mod external;
mod usb;
mod media;
mod operations;
mod updater;
mod diagnostics;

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

#[tauri::command]
fn app_version() -> &'static str { env!("CARGO_PKG_VERSION") }

#[tauri::command]
fn window_action(window: tauri::WebviewWindow, action: String) -> Result<(), String> {
    match action.as_str() {
        "drag" => window.start_dragging(),
        "minimize" => window.minimize(),
        "close" if usb::preparation_active() => return Err("Media preparation is active. Wait for it to finish before closing.".into()),
        "close" => window.close(),
        _ => return Err("Unknown window action".into()),
    }.map_err(|e| e.to_string())
}
fn fit_window(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    if let Some(monitor) = window.current_monitor()?.or(window.primary_monitor()?) {
        let scale = monitor.scale_factor();
        let area = monitor.work_area();
        let width = (area.size.width as f64 / scale - 24.0).max(1.0);
        let height = (area.size.height as f64 / scale - 24.0).max(1.0);
        window.set_size(tauri::LogicalSize::new(width.min(1200.0), height.min(750.0)))?;
    }
    Ok(())
}
fn main() {
    rustls::crypto::ring::default_provider().install_default()
        .expect("initialize TLS provider");
    let builder = tauri::Builder::default();
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            use tauri::Manager;
            let queue=queue::Queue::open(app.path().app_data_dir()?).map_err(std::io::Error::other)?;
            app.manage(queue);
            app.manage(diagnostics::Diagnostics::open(app.path().app_data_dir()?.join("diagnostics")));
            diagnostics::record(app.handle(), "Status", "application.started");
            app.manage(updater::InstallState::default());
            app.manage(storage::Storage::open(app.handle()).map_err(std::io::Error::other)?);
            if let Some(window)=app.get_webview_window("main") { fit_window(&window)?; window.center()?; }
            Ok(())
        })
        .on_window_event(|_window,event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if usb::preparation_active() { api.prevent_close(); }
            }
        })
        .invoke_handler(tauri::generate_handler![diagnostics::diagnostics_enabled, diagnostics::diagnostics_set, diagnostics::diagnostics_open_folder, updater::update_check, updater::update_install_supported, updater::update_download, updater::update_cancel_pending, updater::update_install, app_version, window_action, open_resource, catalog, storage::default_storage, storage::storage_current, storage::storage_set, queue::enqueue, queue::queue_list, queue::queue_remove, queue::queue_start, queue::queue_run, queue::queue_active, queue::queue_stop_after_current, queue::queue_stop_pending, queue::queue_pause, queue::queue_pause_pending, library::library_list, library::library_verify, external::choose_folder, external::external_verify, media::media_drives, media::media_filesystem, usb::media_prepare])
        .run(tauri::generate_context!())
        .expect("run NUDL desktop");
}
