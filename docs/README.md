# NUDL GUI user guide

[Repository home](../README.md) · [First-download tutorial](TUTORIAL.md) · [Building](BUILDING.md) · [CLI](CLI.md)

Use the [tutorial](TUTORIAL.md) for a full walkthrough. This page explains what each screen does and how to recover when a step doesn’t go as expected.

## Which screen do I need?

| Screen | Use it to… |
| --- | --- |
| **Browse** | Search the public catalog by market, year, and vehicle. Compare exact package versions and platform details before queuing. |
| **Downloads** | Start, pause, resume, or retry packages. Check progress and find completed packages. Removing a queue entry doesn’t delete the downloaded files. |
| **Verify** | Recheck a complete managed download or verify a firmware folder that’s already on your computer. |
| **Media Tools** | Prepare an eligible removable volume from completed managed firmware. This includes formatting; it isn’t a copy-only tool. |
| **Settings** | [Change the app appearance](#appearance-themes) or choose the folder for future downloads. |

## Downloads and storage

Packages are organized by default under:

```text
Documents/
└── NUDL-GUI/
    └── <brand>/
        └── <vehicle>/
            └── <firmware version>/
```

- Keep partial files and app-managed metadata in place if you plan to resume. Use **Resume download** or **Retry / resume**, not a new folder for the same job.
- A successful download is processed automatically. Completed managed packages appear in **Verify** and eligible packages appear in **Media Tools**. Use **Media Tools** on a completed download to preselect it. Manual verification is optional; Media Tools always verifies the source before formatting and the destination after copying.
- **Save location** or **Restore default** applies after relaunch. Neither action moves existing downloads or changes the storage assigned to existing queue entries.

## Appearance themes

In **Settings → Application appearance**, choose a theme. It takes effect immediately and only changes how the app looks. You can browse and download firmware for any supported brand with any theme.

| Kia (default) | Hyundai Light |
| --- | --- |
| ![Firmware Browser in Kia theme](images/browse.webp) | ![Firmware Browser in Hyundai Light theme](images/theme-hyundai-light.webp) |
| **Hyundai Dark** | **Genesis** |
| ![Firmware Browser in Hyundai Dark theme](images/theme-hyundai-dark.webp) | ![Firmware Browser in Genesis theme](images/theme-genesis.webp) |

## Media preparation

| Check | What to do |
| --- | --- |
| **Compatibility** | Match the vehicle's market and exact head unit against the manufacturer’s update guide. Verification checks files and does not establish compatibility. |
| **Drive selection** | Use an eligible USB drive or SD card. System and boot volumes are excluded. Some external disks won’t appear if Windows reports them as fixed rather than removable. |
| **Filesystem** | Use the app’s selection for known families and the official guide for unknown ones. FAT32 and exFAT are supported in Media Tools; Windows and individual file sizes can impose limits. |
| **Capacity** | Follow the manufacturer’s capacity requirements and leave room for the package and filesystem overhead. There isn’t one safe size for every system. |
| **Format** | Back up the selected volume and confirm its letter, label, and capacity. Formatting is mandatory. Approve the Windows UAC prompt when the app requests permission to format. |
| **Completion** | Wait for destination verification and **Preparation complete**. Safely eject before unplugging. A failed preparation can leave incomplete media. |

## Troubleshooting

| What you see | What to try |
| --- | --- |
| No vehicles or missing brands | Confirm the market, check the year filter and connection, then select **Refresh catalog**. Not every package is available publicly. |
| Download stopped or failed | Check the error and free space. Leave partial files in place and use **Retry / resume**. |
| Verification failed | Don’t install. Check the error, fix missing or damaged files or retry the managed download, then verify again. |
| A package is missing from Media Tools | Finish the managed download and reopen Media Tools. Optical media is unsupported. A folder verified externally doesn’t become a managed package. |
| The USB drive or card is missing | Confirm it has a drive letter and appears in Windows, then select **Refresh drives**. The tool only lists eligible removable volumes. |
| Formatting requires administrator permissions or the UAC prompt was declined | Error code 4 may appear when the elevated formatter cannot launch, including when you decline UAC. Select **Refresh drives**, reselect the intended drive, and approve the Windows administrator prompt when retrying. If permissions are managed by your organization, contact its administrator. | 
| Media preparation failed or the drive selector is empty after a failure | Read and resolve the error, then select **Refresh drives**. Reselect the intended drive, check its identity and filesystem, and confirm the erase warning again. Do not use incomplete media. |
| The location still looks unchanged | Restart after **Save location**. Existing jobs and files stay where they were. |

Check [existing issues](https://github.com/Nyx-Asteria/nudl-GUI/issues) before [opening a bug report](https://github.com/Nyx-Asteria/nudl-GUI/issues/new?template=bug_report.yml). Complete every required field in the form. Remove usernames, private paths, VINs and credentials from screenshots or logs.
