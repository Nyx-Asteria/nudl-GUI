# NUDL GUI 1.0.0

The first desktop release of NUDL GUI brings the original NUDL firmware download engine to a dedicated Windows application for Hyundai, Kia and Genesis infotainment systems. No separate CLI installation or terminal is needed.

## What's new

- **Firmware browser:** select your market, filter by model year and search for your vehicle. Inspect exact firmware versions, technical model information and update media.
- **Download manager:** persistent queue, parallel transfers, pause and resume, retry interrupted downloads, and live progress with speed and estimated time remaining.
- **Verification:** optional manual integrity checks of completed packages and existing firmware folders; automatic source and destination verification during media preparation.
- **Media Tools:** prepare removable USB or SD media in one workflow: verify source, quick format, copy and verify destination. Recognized firmware families receive automatic FAT32/exFAT selection. Windows administrator approval is requested for formatting only. Drive identity checks and explicit erase confirmation help prevent selecting the wrong volume.
- **Personalization:** four independent themes — Kia, Hyundai Light, Hyundai Dark and Genesis — and configurable firmware storage.
- **Illustrated documentation:** a beginner-friendly walkthrough, user guide and Windows build instructions.

## Getting started

Download `NUDL-GUI.exe` for Windows x64 from the release assets when published. Windows WebView2 is required. Open the application, select your vehicle's market and exact firmware package, download it, then open Media Tools to prepare the required installation media.

[Getting started](docs/TUTORIAL.md) · [User guide](docs/README.md) · [Build from source](docs/BUILDING.md)

## Important information

- Preparing media **erases all existing data on the selected volume**. Back up the drive first.
- Verification establishes file integrity, not vehicle compatibility. Follow the manufacturer's instructions for the exact system and market.
- Only publicly available firmware is supported. Some external drives may not be eligible for media preparation.
- Windows x64 is the desktop target for 1.0.0. Linux and macOS desktop releases are planned separately. The original CLI remains available from source.

## Credits

Built on [NUDL by chenxiaolong](https://github.com/chenxiaolong/nudl). Desktop GUI by [Nyx Asteria](https://github.com/Nyx-Asteria). Licensed under GPL-3.0-only; not affiliated with Hyundai Motor Group.
