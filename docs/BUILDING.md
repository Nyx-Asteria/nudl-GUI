# Building NUDL GUI

[Home](../README.md) · [Documentation](README.md)

Install stable Rust via [rustup](https://rustup.rs/) and the [Tauri 2 platform prerequisites](https://v2.tauri.app/start/prerequisites/). On Linux the native workflow installs WebKitGTK 4.1, appindicator, librsvg and libxdo development packages.

```sh
cargo +stable test --locked --all-targets
cargo +stable check --manifest-path desktop/src-tauri/Cargo.toml --all-targets
cargo +stable test --manifest-path desktop/src-tauri/Cargo.toml
cargo +stable build --release --manifest-path desktop/src-tauri/Cargo.toml
```

Windows output: `desktop/src-tauri/target/release/nudl-desktop.exe`. The manual native desktop workflow stages it as NUDL-GUI.exe and prints its SHA-256. Linux and macOS desktop packaging and physical validation remain pending.

The original CLI builds with `cargo build --release`. See [CLI guide](CLI.md). The desktop uses the shared Rust engine, Tauri 2 and embedded HTML/CSS/JavaScript; no separate CLI subprocess is required.

CI is manually dispatched. Preserve upstream license and attribution. 
