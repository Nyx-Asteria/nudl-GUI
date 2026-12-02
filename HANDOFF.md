# NUDL GUI 1.0.0 — living handoff

## Current checkpoint
2026-12-02: upstream 1.3.0 baseline; GUI branch 1.0.0 created. README, Cargo.toml, main.rs and source inventory reviewed. No GUI code or build validation yet. Update this file in every development commit.

## Architecture
Keep master upstream-compatible and retain original CLI behavior and version. Use Tauri 2 with a TypeScript frontend and separate GUI version. Extract shared Rust library APIs incrementally; do not parse terminal progress. Existing Downloader and Verifier expose progress receivers already. Preserve their algorithms and capability-scoped directory access. Extract client preparation and selector resolution from main.rs; preserve autodetected region, exact selector conjunction and ambiguity errors. Install rustls provider once per process. Keep cancellation semantics and verify worker cleanup before allowing resume.

## Feature parity
List: brand, automatic/manual region, model/name/version filters, structured catalog and raw JSON export. Download: exact selection, output directory, concurrency (default 4), retries, keep-raw option, download and postprocessing progress, interrupted resume and checksums. Verify: offline .ver verification and concurrency. CLI completion remains CLI-only. Do not weaken TLS defaults; any upstream TLS override requires explicit advanced warning. Only publicly offered firmware; no promise of historical retrieval.

## Desktop UI
Audit Comfort KiaUI and AppTheme source/license before porting. Persistent sidebar: Browse, Downloads, Library, Verify, USB Tools, Settings. Kia (default), Hyundai Light, Hyundai Dark, independent of selected vehicle brand. Centralize tokens and reusable components; no OEM artwork redistribution. Native directory dialogs and keyboard accessibility. No mock data represented as live results.

## Additional functionality
Persist queue with atomic state writes; single writer per output path; distinguish download, postprocess, verify and interrupted states. Store firmware library by brand/region/model/version without changing internal file layout. USB copy must target drive root, check capacity, confirm destination, avoid destructive formatting in initial release, verify copied files. Never mark completed until upstream verification succeeds.

## Release gates
Windows, macOS (Intel/ARM), Linux: native CI build/test matrix; CLI parity tests, selector ambiguity, cancellation/resume, corrupt files, offline verification, state persistence, theme screenshots, USB copy tests. Linux WebKitGTK 4.1 dependencies, Windows WebView2/MSVC, macOS Xcode tooling. Signing/notarization separate from unsigned test artifacts. GPL-3.0-only and upstream attribution retained. Do not submit AI-generated changes upstream without checking contributor policy.

## Next action
Inspect client/download/verify/cancel implementation and CLI flags in full; audit Comfort actual source. Establish shared library boundary with CLI regression CI before wiring Tauri commands. No tests have run at this checkpoint.

## Cycle 2
Extracted shared library module root, client preparation and selectors; CLI now imports shared modules. Audited CLI flags and cancellation: blocking tasks use CancelOnDrop, so GUI resume must wait for worker quiescence. Concurrency range 1–16, retries default 3. Build validation pending; next check cargo test and CLI parity, then typed service and Comfort audit.

## Cycle 3 — approved browser and catalog adapter
Approved UI: Country/Region (auto default), model year (All years), searchable vehicle dropdown across Kia/Hyundai/Genesis, then server-advertised firmware list. No brand tabs. Historical local copies belong in Library. Raw API has dvc_name (marketing name including year), vcl_name, media_type, platform_code, release_date (often absent), but no dedicated year field. Added catalog adapter with per-brand failures, shared region resolution, search and conservative explicit year extraction with unit test. Year ranges/abbreviations and unknown-year behavior require real catalog fixtures; do not exclude unknowns silently. Preserve variants and do not assume multiple sw_vers are independently downloadable (ccNC may list multiple component versions). Rustls provider must be initialized by caller. Build/tests pending. Source cleanup and polished README deferred until feature implementation.

## Cycle 4 — typed operations
Added service.rs with exact package re-resolution (brand/region/id/name/full version vector), validated concurrency, download and offline verification wrappers, serializable byte total/delta events, final buffered event drain and concurrency unit test. TLS validation remains on. Caller initializes rustls. Cancellation/resume and destination exclusivity intentionally not exposed until worker quiescence is implemented. User approved deferring catalog year/variant polish until real NUDL output from their computer. Build/test still pending; next establish CI and desktop shell, audit Comfort theme source.

## Cycle 5 — engine CI
Added dedicated branch push/manual workflow for Linux, Windows, macOS ARM and Intel, locked cargo check/test and CLI help smoke checks. Existing upstream workflows retained. CI results not yet verified. No release publication. Next inspect CI results and repair failures before desktop integration.

## Cycle 6 — visual foundation
Engine CI run 46959897899 confirmed queued, no results yet. Reviewed Comfort 2.0.0 AppTheme, KiaUi and ComfortTheme; Comfort license AGPL-3.0, NUDL GPL-3.0-only. Do not transplant AGPL implementation code; independently implement desktop components using visual palette values and layout conventions only, no OEM assets. Added static desktop shell and CSS with exact Kia night / Hyundai light / Hyundai dark palette values, 2px corners, diagonal background, persistent appearance and navigation, approved browser controls. Kia defaults to night on desktop (explicit design choice). No Tauri bridge yet; no fake catalog or downloads. Plain JS scaffold is temporary until typed frontend integration. Next wire Tauri and validate CI.

## Cycle 7 — Tauri host
Added separate desktop Cargo workspace, Tauri 2 host, build script, window config and typed catalog IPC command. Existing CLI workspace untouched. TLS provider initialized at startup; CSP restricts frontend resources. Bundling disabled until icons/installers are ready. Frontend still needs IPC wiring; desktop lockfile and native compilation pending. GPL/AGPL compatibility clarified: independently implemented visual design avoids importing AGPL code; keep GPL-3.0-only. No verified build yet.

## Cycle 8 — live browser frontend
Wired region selection and refresh to catalog IPC, dynamic year options, searchable cross-brand vehicle list, package version display, per-brand errors and stale request suppression. Unknown model years remain visible under year filtering pending real fixtures. Multiple version strings remain grouped in their original catalog record; no historical versions invented. Download button disabled until queue bridge exists. Keyboard navigation initial implementation; native build and live tests pending. User accepts GPL/AGPL additional obligations if later needed.

## Cycle 9 — storage policy
User selected Documents/NUDL-GUI default. Added native default_storage IPC using Tauri document directory and package path helper for region/brand/model/package with traversal and Windows reserved-name rejection tests. No directory creation until download. Custom root picker, persistent setting, stable package key and collision/symlink checks remain pending; helper not yet connected to downloads. Native build/tests pending.

## Cycle 10 — simplified storage
User supersedes prior hierarchy: Documents/NUDL-GUI/<Brand>/<Vehicle display name>/<Firmware package>/, e.g. Kia/2022 K5/DL322.USA.0000.V015.012.260507. Removed region and model ID from package_path arguments. Preserve these in future library metadata; detect collisions before writing, never silently merge packages. Display-name normalization and multi-version package key policy remain pending live catalog inspection. No migration needed for this unconnected helper. Build unverified.

## Cycle 11 — queue staging
Confirmed get_cars/get_firmware_info signatures match original CLI; recent engine CI runs still queued. Added in-memory typed queue, duplicate rejection, monotonic IDs, list/remove IPC and browser enqueue + Downloads list. No transfer worker or persistence yet; UI explicitly labels staging only. Plan one active package at a time with existing NUDL internal concurrency. User deferred naming normalization/multi-version folder policy to polish; basic collision safety remains mandatory. Build unverified.

## Cycle 12 — transfer worker
Added queue_start IPC, single active job claim, default storage reservation, original NUDL download then offline verification, latest progress event and error state. Existing package directories refused (including interrupted downloads) until persistent ownership/resume is implemented. First version string is provisional folder key. Canonical parent containment check is initial only, not a complete race-proof filesystem boundary. UI start/progress wiring pending. Replaced uncertain cap-std create helper with std::fs::create_dir_all. No native build or live transfer verified.

## Cycle 13 — download UI
Added cumulative phase progress to queue state and Downloads page start/remove controls, one-second polling, phase progress, sampled download rate and ETA, error display. Polling stops when page unmounts. Manual start only; no automatic queue advancement, pause/resume, persistent state or verified native build yet. Progress event ordering needs audit against actual upstream worker (totals may precede another phase). Next prioritize CI results and persistent ownership before resume.

## Cycle 14 — concurrent progress correctness
Audited upstream download.rs: both totals are emitted before initial resumed byte deltas; download and postprocessing can overlap. Replaced single phase counter with independent download/postprocess/verify counters and separate bars; added interleaved-event regression test. CI still queued. Genesis black/copper-orange appearance requested for Comfort; proposed fourth shared theme for NUDL/Canvas during polish, not implemented here. Persistence/resume still pending; no runtime validation.

## Cycle 15 — destination ownership and retry
Added persistent exact-package ownership sidecar and advisory per-destination lock outside firmware directory. Existing directories accepted only for identical package identity; failed jobs can retry with counters reset. Original NUDL partial files retained. Queue itself remains in memory; after restart reselect same package to resume. Crash between sidecar creation and directory creation fails closed and needs recovery UI. Symlink checks are not race-proof against hostile local modifications. Native build and actual resume unverified; fs2 and serde_json added. Next persistent queue and tests.

## Cycle 16 — persistent queue
Queue JSON stored in OS app-data directory, exclusive instance lock, same-directory tempfile replacement, save on enqueue/remove/claim/finish (not per byte). Restore interrupted running jobs as failed/retryable; corrupt state fails closed rather than overwriting. Manual retry; no auto advancement yet. Completion save failure reported but in-memory completion may differ from disk until next save. Native build and crash/restart tests outstanding. Next test persistence and implement library.

## Cycle 17 — managed firmware library
Confirmed branch HEAD before work; expected SHA update guards concurrent edits. Added fixed-depth managed library scan independent of queue, exact owner identity/path validation, prior-verification sidecar outside payload, invalidation before retry, and Library page. Previously verified is historical, not proof files remain unchanged; unmanaged folders excluded, standalone verify/import and USB export pending. Native build and runtime unverified. Next configurable storage and standalone verify.

## Cycle 18 — offline managed verification
Added library_verify IPC using existing NUDL verifier, managed identity validation, destination lock, historical marker invalidation/recreation and Tauri channel progress. Library and Verify pages expose verification actions. Verify page currently reuses managed library list; arbitrary external directories and picker pending. No native build or runtime verification yet. Next configurable storage and external verify picker.

## Cycle 19 — configurable storage
Persist custom absolute root in app-data storage.json via tempfile replacement. Root immutable per application launch; Settings accepts typed path and restore default, applies next launch, no migration. Download and library/verify use shared root. Existing queue entries are not yet bound to original root; switching roots with interrupted jobs can start a fresh transfer, warned in UI; must fix before release. Native folder picker pending. Native compilation unverified.

## Cycle 20 — native folder selection and external verification
Added Tauri dialog plugin, Rust-side native folder picker, Settings Browse button, external offline verification with channel progress. External verification rejects paths overlapping active managed storage; managed verification retains ownership lock. External folders are not imported or marked verified; concurrent modification by other programs is not prevented. Native plugin compilation/platform dialog behavior unverified. Next USB export and queue root binding.

## Cycle 21 — initial USB export
Added managed source verification, destination folder picker, empty-folder requirement, capacity check, recursive file copy with create_new, progress and destination verification. No formatting/deletion. Destination may be any selected empty folder, not yet verified removable; no filesystem compatibility detection, payload allowlist audit, cancellation or race-proof destination traversal. Partial copies remain on failure. Native compilation/runtime unverified. Next audit export payload and platform drive detection, CI.

## Cycle 22 — queue root binding and native CI
Fixed missed storage integration in worker. New jobs persist original root, claim returns package and root, Downloads displays binding. Legacy unbound jobs fail closed and require requeue at original location. Added native Tauri check/test matrix Windows, Linux, Intel and ARM macOS; no locked flag until desktop lockfile exists. Library still shows active root only. Native CI results pending. Next automatic advancement, cancellation and theme.

## Cycle 23 — sequential queue runner
Added explicit Start queued downloads action, exclusive runner guard shared with single-job starts, snapshot of eligible queued IDs, sequential download/verify, skip removed entries, continue after transfer failures but stop on persistence errors. Failed jobs require manual retry; new arrivals wait for next run. Runner exclusivity unit test added, not executed. No pause/stop yet; native CI pending verification.

## Cycle 24 — graceful queue stop
Added stop-after-current control synchronized with next-job claim and runner acquisition/release. Current package completes download and verification, remaining jobs stay queued. Active transfer pause deliberately deferred: upstream Downloader uses JoinSet and spawn_blocking, dropping futures can leave blocking writers alive. Need cooperative scheduling stop and drain, including failure paths, before exposing immediate pause. Native compile/tests pending.

## Cycle 25 — cooperative downloader groundwork
Added controlled downloader entrypoint accepting atomic stop flag. Stop prevents new download/postprocess scheduling and drains existing JoinSet tasks before returning Interrupted. First task error also drains other tasks rather than aborting their futures. Existing CLI entrypoint uses unset flag. Service exposes controlled variant; GUI pause wiring and status transition still pending. Active tasks may take substantial time; no immediate abort. Native compile and regression validation outstanding.

## Cycle 26 — GUI cooperative pause
Added persisted Paused status, controlled service invocation, pause flag and queue-stop coupling, pending UI and explicit Resume. Pause only presented during download; verification already underway finishes normally. Genuine errors remain failed except Interrupted with pause flag. Active workers drain before Paused; may take time. Resume re-resolves live catalog and uses pinned root. Native build and real pause/resume testing outstanding.

## Cycle 27 — Genesis appearance and portable Windows artifact
Added independent Genesis-inspired black/copper palette, persisted fourth theme selection, corrected stale storage warning. Native Windows CI now builds release executable and uploads NUDL-GUI.exe artifact after checks/tests; WebView2 runtime still required. No installer, signing or verified artifact yet. Prioritize portable Windows executable for initial physical testing. Genesis palette approximate pending visual polish.

## Cycle 28 — catalog metadata
Based on user-provided international raw catalog, retain English/localized names, mcode, platform/media, technical model names and release date. Desktop-only flattened CatalogVehicle preserves original normalized CLI JSON via serde skip. Expand bounded explicit year ranges, add tests. No token exposure. UI grouping and sanitized fixtures next; no compilation verified. Platform labels remain provisional; catalog ID not yet used for selection.

## Cycle 29 — grouped vehicle browser
Browser uses backend years, groups eligible entries by brand and original vehicle model name, displays English label with localized fallback, searches all package names and technical identifiers, renders each package with metadata and separate enqueue action. Exact original selector retained. Platform code shown verbatim pending verified mapping. No historical versions inferred. Grouping may need refinement for localized variants; native/UI tests pending.

## Cycle 30 — offline catalog fixtures
Reinspected supplied ZIP: 1667 entries after excluding three duplicate US Raw files (232 rows). Added allowlist-based offline fixture generator, preserving empty vs unavailable catalogs, and small actual US K5 fixture with Rust year regression test. Full sanitized snapshot not committed yet; generator and tests not executed in CI. No download tokens, server URLs or authentication metadata in fixture output.

## Cycle 31 — Media Tools initial UI
Rename USB Tools to Media Tools; allow user to indicate USB or SD, require explicit media/filesystem confirmation before copying, reset confirmation when package/media/destination changes. Existing safe copy/verify backend unchanged. No automatic media identification or enforcement yet; media selection is informational, DVD burning unsupported. Persisting authoritative media metadata without changing package identity and filesystem preflight are next. Build unverified.

## Cycle 32 — persistent media metadata
Optional media type on queue job (not Package identity), validated known values, persisted in atomic sidecar outside payload under ownership lock. Library exposes optional media type; browser passes catalog value and Media Tools recommends USB/SD. Old jobs and library entries remain readable; unknown media requires manual confirmation. Metadata is catalog/UI supplied, advisory only; DVD unsupported and physical media validation pending. Native build unverified.

## Cycle 33 — CI backlog control
Latest ten Actions runs inspected, all queued. Add per-workflow/per-ref concurrency cancellation for superseded runs in both desktop workflows. Windows first in native matrix (not a scheduling guarantee). Existing historical queued runs may require manual cancellation; no build result or executable verified. Prioritize first Windows executable and compile fixes before further feature expansion.

## Cycle 34 — conservative CI policy
Both development workflows now manual dispatch only. Native workflow defaults to one Windows runner, optional full matrix; runs engine regression tests before desktop checks and executable build. No dispatch initiated this cycle. Latest previous runs canceled by user. Avoid repeated matrix runs; batch fixes and validate at deliberate milestones.

## Cycle 35 — Windows icon
Moved approved ICO into Tauri's default icons/icon.ico path using existing Git blob. Windows build requires manual dispatch. No automatic CI triggered.

## Cycle 36 — Windows physical test and fixed navigation
User screenshots confirm Windows app launches, US catalog returns 232 entries, 2022 K5 selection works, queue contains K5/EV6/Ioniq 6, live download and postprocess counters advance, and Kia/Genesis/Hyundai Light themes render. Download completion, verification, resume and media export not yet confirmed. Fixed viewport grid: header/footer remain stationary, navigation scrolls only independently if needed, main content owns its scroll. Removed stale backend-pending footer. No CI dispatch; validate layout in next batched Windows build.

## Cycle 37 — first Windows polish batch
User reports download, pause and verification pass. Feedback: explicit region (no automatic), searchable dropdown affordance and retained browse state, per-job pause and horizontal actions, merge library/downloads, hide incomplete from Verify, require verified for media, navigation shortcuts, fixed-size window candidate, form spacing and documentation. This commit addresses explicit region, dropdown arrow, retained Browse DOM and scroll, per-job pause, horizontal job/storage actions, full-width storage path, media selector spacing and checkbox alignment. Remaining: backend completion/verification gating and merged library/navigation, sizing decision, documentation and physical regression. No CI dispatch.

## Cycle 38 — permanent attribution
Replaced development footer with Credits · chenxiaolong for NUDL · Nyx Asteria for GUI. Plain text until safe external-link handling is implemented; full upstream attribution and GPL notices remain documentation requirements. Approved preferred window size 1200×750 logical pixels, adaptive fixed sizing pending. No CI dispatch.

## Cycle 39 — clickable credits and help
Footer has four allowlisted external resources via Rust opener plugin and open_resource command; no arbitrary URL accepted. Added preliminary docs/README.md and docs/TUTORIAL.md on 1.0.0 so links have real destinations. Final screenshots, comprehensive documentation, cross-platform opener validation and dependency build pending. No CI dispatch.

## Cycle 40 — integrated polish candidate
Added themed frameless draggable title bar with minimize/close via allowlisted Rust commands, preferred 1200×750 logical size capped to startup monitor work area, fixed resizing. Per-monitor relocation resizing and icon inside custom header still pending. Merged local completed firmware into Downloads, removed Library nav, added Verify and Media Tools navigation shortcuts, completion marker after download/postprocess, filtered incomplete Verify entries, verified-only media UI and backend check under ownership lock. Automatic verification remains in download engine; explicit Verify permits recheck. Legacy verified markers accepted. No CI dispatch; compile and physical regression required. Documentation and screenshot pass still pending.

## Cycle 41 — themed title glyph
Added inline folder-download SVG to draggable header, using active theme accent. Executable icon unchanged. User approved cleanup and finalization after testing. No manual CI dispatch; compilation and physical testing pending.
