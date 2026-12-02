# NUDL GUI documentation

[Home](../README.md) · [Tutorial](TUTORIAL.md) · [Building](BUILDING.md) · [CLI](CLI.md)

## Application guide

| Page | Purpose |
| --- | --- |
| Browse | Explicit market selection, model year and searchable vehicle catalog. Review technical model, version and media type. |
| Downloads | Persistent queue, active transfers and completed local firmware. Remove from queue removes the record, not the downloaded files. |
| Verify | Recheck completed managed packages or select an external firmware directory. |
| Media Tools | Copy a verified managed package to an empty destination and verify the copy. |
| Settings | Choose appearance and storage location. Storage changes apply next launch; existing files and queued paths are not moved. |

## Storage and recovery

Default: `Documents/NUDL-GUI/<brand>/<vehicle>/<firmware version>/`. Keep the managed metadata beside package directories. Pause waits for active workers; resume uses retained partial files. An interrupted application session may be shown as failed; retry to resume. Automatic verification follows successful download and postprocessing. A failed verification must be resolved before export.

## Media safety

The destination must be empty except for recognized Windows system folders. The application does not format media, detect physical removable drives, or burn optical discs. Confirm the manufacturer's required filesystem, capacity and media type yourself. Copying never intentionally overwrites existing files. A failed copy can leave partial files; inspect the destination before retrying. Verification checks integrity, not vehicle compatibility.

## Troubleshooting

- Empty catalog: confirm market, network connectivity and refresh.
- Interrupted download: retry or resume without deleting partial files.
- Verification failure: do not install; retry download or verify again after correcting the issue.
- Missing media package: complete and successfully verify it first; confirm the current storage location.
- Storage changes: restart the app to apply the new location.

[Report an issue](https://github.com/Nyx-Asteria/nudl-GUI/issues) with OS, app version and reproducible steps. Redact usernames, paths and credentials from logs.
