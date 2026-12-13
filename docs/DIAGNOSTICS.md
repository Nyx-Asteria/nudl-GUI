# Diagnostic logging (1.1.0)

Settings > Diagnostic logging enables a local, opt-in journal. It is disabled by default; the preference is persisted and changes take effect immediately. Open log folder opens the application's own diagnostics directory. Disabling logging does not delete existing files. No logs are uploaded.

The journal records Unix timestamps, severity (`[Status]`, `[Warning]`, `[Error]`) and static event identifiers for startup, firmware downloads, managed/external verification, media preparation and updater operations. Raw network responses, credentials and personal paths are not intentionally collected. The journal is not a detailed engine trace: failure causes remain in the existing operation UI. A current 1 MiB log and one previous log are retained during normal app-managed rotation. Logging write failures are best-effort and do not fail firmware operations.

## Integrated validation (not yet executed)

- Confirm default-off behavior on a clean profile, immediate toggling, persistence after restart, and no new events while disabled.
- Confirm folder opening on Windows and Debian; verify errors are surfaced if opening fails.
- Exercise downloads, pause/resume, failed verification, media preparation and signed update lifecycle; compare event ordering with actual outcomes.
- Confirm log rotation and absence of raw credentials, paths or network payloads.
- Confirm Settings navigation during a preference change preserves the correct checkbox state.
- Validate Phase 4 UI on all four palettes: 160 ms directional transitions, reduced motion, rapid switching, scroll retention, active operations while navigating, narrow sidebar and 9/10/99/100% labels without wrapping, and updater dialog reopening from sidebar.

No builds, automated tests or live media tests have been performed for this implementation phase. Windows and Linux runtime checks remain part of integrated validation.
