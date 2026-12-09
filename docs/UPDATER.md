# Application updates — 1.1.0 design

## Distribution
The 1.0.0 release is a standalone Windows executable, not an installed NSIS bundle. Introduce a signed Tauri v2 NSIS installer for 1.1.0. Existing portable users must manually download/install 1.1.0 once; preserve portable distribution if desired, but do not launch an installer from a portable build without clearly identifying the migration. Keep the application identifier and storage locations unchanged.

## Update flow
- Check stable GitHub release metadata asynchronously after launch; manual check in Settings. No automatic installation, no startup network dependency.
- Themed Update / Later dialog with current and candidate versions, release notes, and progress. Later dismisses the prompt for the current session.
- Use the official Tauri v2 updater for installed Windows builds, separating download from installation. Verify against a public key embedded in the app; reject missing or invalid signatures and non-newer versions.
- Enforce an atomic backend operation gate: downloads (including queued work), managed and external verification, media copy, formatting and other destructive operations must be idle before installer launch. Prevent new operations during final install handoff. If busy, defer installation and keep user informed; allow canceling the pending update. Flush persisted state before installer launch. Do not interrupt active firmware work.
- On Windows launch installer and exit via updater; validate installer relaunch behavior in VM. Failure before launch leaves app running. Never remove firmware or configuration.
- Debian and Flatpak builds defer installation to their package managers; do not overwrite package-managed files with the Windows/AppImage updater.

## Release pipeline
Generate updater signing key outside source control. Store private key/password in GitHub Actions secrets and pin only public key in application config. Publish signed NSIS artifact, signature and latest.json alongside existing release assets; preserve explicit release approval and exact tested artifact provenance. Stable endpoint: https://github.com/Nyx-Asteria/nudl-GUI/releases/latest/download/latest.json . No key or endpoint activation until provisioning is complete.

## Acceptance
Test 1.1.0 to a higher test version on Windows VM: offline startup, no update, Later, valid update, invalid signature, failed download, busy operations, cancel pending install, restart and settings/library persistence. Verify that queued work cannot race installation. Test migration from standalone 1.0.0 and confirm package-managed Linux behavior. Do not publish test releases as stable.
