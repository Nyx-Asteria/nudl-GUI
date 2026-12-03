# Build NUDL GUI for Windows

[Repository home](../README.md) · [User guide](README.md) · [Tutorial](TUTORIAL.md)

## Prerequisites

Use a Windows x64 machine with [stable Rust](https://rustup.rs/) and the [Tauri 2 Windows prerequisites](https://v2.tauri.app/start/prerequisites/), including the Microsoft C++ Build Tools and WebView2. The GUI embeds its HTML, CSS and JavaScript, so the build does not require a separate frontend dependency install. The desktop uses the shared Rust engine rather than spawning the CLI.

## Check and build

Run these commands from the repository root:

```powershell
cargo +stable test --locked --all-targets
cargo +stable check --manifest-path desktop/src-tauri/Cargo.toml --all-targets
cargo +stable test --manifest-path desktop/src-tauri/Cargo.toml
cargo +stable build --release --manifest-path desktop/src-tauri/Cargo.toml
```

The local binary is `desktop/src-tauri/target/release/nudl-desktop.exe`. This is a single executable, not an installer. The original CLI is separate and builds with `cargo build --release`; see the [CLI guide](CLI.md).

## Windows CI builds

The [Native desktop validation workflow](../.github/workflows/native-desktop.yml) is manually dispatched and currently targets Windows. It stages the executable as `NUDL-GUI.exe`, prints its SHA-256, and uploads it as the `NUDL-GUI-Windows-x64` run artifact. A CI artifact is not a published release. Linux and macOS desktop packages are outside the 1.0.0 scope.
