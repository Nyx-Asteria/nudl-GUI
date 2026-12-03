<p align="center"><img src="docs/images/banner.svg" width="1080" alt="NUDL GUI for Hyundai, Kia, and Genesis."></p>

<p align="center">
  <a href="docs/TUTORIAL.md"><strong>Start here</strong></a> ·
  <a href="docs/README.md">User guide</a> ·
  <a href="docs/BUILDING.md">Build from source</a> ·
  <a href="https://github.com/Nyx-Asteria/nudl-GUI/releases">Releases</a>
</p>

**NUDL GUI is an unofficial Windows app for finding, downloading, and checking Hyundai, Kia, and Genesis infotainment firmware.** It uses the original [NUDL engine](https://github.com/chenxiaolong/nudl) inside a desktop interface. No separate NUDL installation or terminal is needed to run the packaged app.

<p align="center"><img src="docs/images/browse.webp" width="1040" alt="NUDL GUI’s firmware browser with country, model-year, and vehicle controls and a matching firmware package card."></p>

## From catalog to update media

| Step | In the app | What you get |
| --- | --- | --- |
| **01 · Browse** | Pick the vehicle’s market, then filter by year and search by name. | A package card with the full version and available model and media details. |
| **02 · Download** | Queue one or more packages; pause or resume transfers as needed. | An organized local copy after downloading and processing. |
| **03 · Verify (optional)** | Recheck a managed package or inspect an existing firmware folder. | A clear pass or fail before you use the files. |
| **04 · Prepare** | Open Media Tools from a completed download and select the matching removable USB drive or SD card. | The app verifies the source, formats the selected volume, copies the files, and verifies the destination. |

> [!WARNING]
> **Preparing media erases the selected volume.** Back it up first. A verification pass checks file integrity, not whether the firmware belongs on your head unit. Always match the exact system and market against the manufacturer's instructions.

## Get the Windows app

**Windows x64 is the target for 1.0.0.** The packaged app is a single `NUDL-GUI.exe` and uses Windows’ WebView2 runtime. Linux and macOS desktop releases are outside the 1.0.0 scope.

- When a Windows build is published, get it from [Releases](https://github.com/Nyx-Asteria/nudl-GUI/releases).
- For development builds or if no release executable is listed, see [Building](docs/BUILDING.md).
- New to firmware updates? Start with the [illustrated tutorial](docs/TUTORIAL.md).

## Project notes

The app only browses firmware exposed by the public catalog. Availability can vary by market and system. App appearance is independent of your vehicle: choose **Kia**, **Hyundai Light**, **Hyundai Dark**, or **Genesis** without changing catalog results.

- [User guide and troubleshooting](docs/README.md)
- [Original CLI guide](docs/CLI.md)
- [Changelog](CHANGELOG.md)

## Reporting issues

Before reporting a problem, check the [user guide and troubleshooting](docs/README.md) and search [existing issues](https://github.com/Nyx-Asteria/nudl-GUI/issues). If the problem is not already reported, [open a bug report](https://github.com/Nyx-Asteria/nudl-GUI/issues/new?template=bug_report.yml) and complete every required field. Include reproducible steps and the exact error when available. Incomplete reports may be closed until the requested information is provided. Remove personal information, credentials, VINs and private paths from any attachments.

Original NUDL engine by [chenxiaolong](https://github.com/chenxiaolong). Desktop GUI by [Nyx Asteria](https://github.com/Nyx-Asteria). This fork retains the original CLI and the [GPL-3.0-only license](LICENSE). Not affiliated with Hyundai Motor Group.
