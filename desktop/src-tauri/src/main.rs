// SPDX-License-Identifier: GPL-3.0-only
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod storage;
mod queue;
mod ownership;

#[tauri::command]
async fn catalog(region: Option<String>) -> Result<Vec<nudl::catalog::BrandCatalog>, String> {
    nudl::catalog::load_catalog(region.as_deref()).await.map_err(|e| format!("{e:#}"))
}

fn main() {
    rustls::crypto::ring::default_provider().install_default()
        .expect("initialize TLS provider");
    tauri::Builder::default()
        .manage(queue::Queue::default())
        .invoke_handler(tauri::generate_handler![catalog, storage::default_storage, queue::enqueue, queue::queue_list, queue::queue_remove, queue::queue_start])
        .run(tauri::generate_context!())
        .expect("run NUDL desktop");
}
