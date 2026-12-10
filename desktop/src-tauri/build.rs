fn main() {
    println!("cargo:rerun-if-env-changed=NUDL_UPDATER_PUBLIC_KEY");
    println!("cargo:rerun-if-env-changed=NUDL_INSTALLED_BUILD");
    tauri_build::build()
}
