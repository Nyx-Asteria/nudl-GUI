# Your first firmware download

[Repository home](../README.md) · [User guide](README.md) · [Building](BUILDING.md)

This walkthrough starts with the Windows executable and ends with a verified USB drive or SD card. You can stop after downloading if you only want a local copy, or optionally verify it. The screenshots use a Kia K5 as an example; do not copy its version or market for another head unit.

## Before you start

- Open `NUDL-GUI.exe`. See [Releases](https://github.com/Nyx-Asteria/nudl-GUI/releases) for published builds or [Building](BUILDING.md) for development builds.
- Check your vehicle’s installed software version and exact head unit in the vehicle’s system information. Use the update guide for **its** market, not necessarily where you are now.
- Leave room on your computer for firmware and temporary download files. If preparing media, use a spare USB drive or SD card that matches the manufacturer’s instructions, and back it up first.

U.S. examples: [Hyundai](https://update.hyundai.com/US/EN/home) · [Kia](https://update.kia.com/US/EN/home) · [Genesis](https://update.genesis.com/US/EN/home). If your vehicle is from another market, choose that market on the appropriate site.

## 1. Find the exact package

1. In **Browse**, select your country or region and model year. Then search for your vehicle or select it from the **Vehicle** dropdown.
2. Check the full firmware version, platform code, technical model and **Update media** when shown. Two entries with the same marketing name can target different systems. If the package card lists several versions together, they belong to that catalog package.
3. Choose **Add to downloads** on the correct card. **Added to queue** confirms it was queued; it hasn't started yet.

![Browse screen with vehicle selection and a firmware package card](images/browse.webp)

## 2. Download the firmware

1. Open **Downloads** and select **Start download** for the package, or **Start queued downloads** to work through the queue.
2. Let downloading and postprocessing finish. Download and postprocessing can advance together.
3. If you need to stop, choose **Pause active download** and wait for the pause to finish. Use **Resume download** or **Retry / resume** when you return. **Stop after current package** lets the current package finish without starting the next one.

![Downloads screen showing completed and paused firmware packages](images/downloads.webp)

## 3. Optional: verify the downloaded firmware

You do not need to run a manual verification before preparing media. Media Tools automatically verifies the source before formatting and the destination after copying.

If you only want to check a local copy, open **Verify**, find your download, and select **Verify firmware**. Wait for **Verification passed**. If the check fails, don’t use the files.

![Verify screen showing a downloaded firmware package and its Verify firmware button](images/verify.webp)

## 4. Prepare a spare USB drive or SD card

> [!CAUTION]
> **Formatting is required. All existing data on the selected volume will be erased.** Use a backed-up removable drive or card. Read the drive letter, label, and capacity in the confirmation dialog before you approve it. Windows requests administrator approval for formatting only.

1. Select **Media Tools** on the completed download to open it with that package selected, or choose a completed package from the Media Tools sidebar page. Choose the matching **Media type** and insert the drive or card. Use **Refresh drives** if it doesn’t appear.
2. Check the selected package, physical drive, and filesystem. For a recognized firmware family, the app selects a filesystem. For an unknown family, use the filesystem documented for your exact head unit. Don't guess or switch formats just to get past an error.
3. Choose **Prepare USB drive** or **Prepare SD card**, then confirm with **Format and prepare** only after verifying the target.
4. Approve the Windows UAC prompt if it appears. Keep the app open and wait for **Preparation complete**. The sequence is source verification → format → copy → destination verification. If any step fails, don’t use the media. Safely eject it in Windows after success.

**If preparation fails or you decline the Windows administrator prompt:** the drive selection is cleared. Read the error and resolve its cause, select **Refresh drives**, choose the intended drive again, check the filesystem and confirm the erase warning before retrying. Do not use partially prepared media.

![Media Tools with a downloaded package, removable drive, filesystem and erase warning](images/media-select.webp)

*Drive selection before formatting. Screenshots may show earlier button labels; your drive letter, size and filesystem may differ.*

<details>
<summary>What copying looks like</summary>

![Media Tools status and progress bar while firmware is copying](images/media-copy.webp)

Copying is still in progress. The app reports percentage, processed size, speed and estimated time remaining during source verification, copying and destination verification. Formatting displays an indeterminate indicator. You can use other pages during preparation. Screenshots may show an earlier layout. Wait for destination verification and **Preparation complete** before ejecting.

</details>

## 5. Follow the manufacturer’s in-vehicle instructions

NUDL GUI doesn't install the update in the car. Follow the manufacturer’s directions for your exact head unit, version and market. Passing verification does not prove vehicle compatibility.

## Optional: choose a theme or storage folder

Open **Settings** to select a theme. To change where new packages are stored, select **Browse…**, choose a folder, select **Save location**, and restart NUDL GUI. Existing files stay in place; queued jobs retain their original storage location.

![Settings screen showing application appearance and firmware storage controls](images/settings.webp)

[More help and troubleshooting](README.md)
