# Data Model: Custom Export Location & Dedicated Export Dialog

## Entities

### 1. `ExportTargetMode` (in `src/models/export_job.rs`)
Represents the export destination mode.
- Variants:
  - `RemovableDrive` (default)
  - `Directory`
- Derives: `Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default`

### 2. `ExportJob` (updated in `src/models/export_job.rs`)
- Existing fields preserved: `id`, `device_id`, `status`, `tracks`, `total_bytes`, `bytes_written`, `files_written`, `reformat_enabled`, `reformat_confirmed`, `started_at`, `completed_at`, `error_message`.
- New field:
  - `pub target_mode: ExportTargetMode` (`#[serde(default)]`)
- Constructors:
  - `ExportJob::new(device_id, tracks, reformat_enabled)` — sets `target_mode: ExportTargetMode::RemovableDrive` (backwards-compatible).
  - `ExportJob::new_directory(tracks)` — sets `target_mode: ExportTargetMode::Directory`, `device_id: String::new()`, `reformat_enabled: false`, `reformat_confirmed: false`.
- Validation rules:
  - If `target_mode == ExportTargetMode::Directory`, `reformat_enabled` MUST always be `false`.
  - If `target_mode == ExportTargetMode::RemovableDrive` and `reformat_enabled == true`, `reformat_confirmed` MUST be `true` before `start_formatting()`.

### 3. `UserPreferences` (updated in `src/models/preferences.rs`)
- Existing fields preserved: `dark_mode`, `formats`, `catalog_config`.
- New fields (with `#[serde(default = ...)]` for backwards-compatible JSON deserialization):
  - `pub export_mode: ExportTargetMode` (default: `ExportTargetMode::RemovableDrive`)
  - `pub export_device_subpath: String` (default: `"/music"`)
  - `pub export_directory_path: String` (default: `default_export_directory_string()`, i.e. `{$USER_HOME}/Downloads/musicbox_export`)
- Normalization on load/save:
  - Empty/whitespace `export_device_subpath` falls back to `"/music"`.
  - Empty/whitespace `export_directory_path` falls back to `default_export_directory_string()`.

### 4. `PathValidationStatus` (in `src/services/export_service.rs`)
Represents live and pre-export validation outcome for a resolved destination path.
- `Valid`
- `Invalid(String)` — human-readable reason (empty path, `..` path traversal in removable subpath, system-root path, source-directory overlap, not a directory, or write permission denied).

### 5. `ExportPanelState` (updated in `src/ui/export_panel.rs`)
- Adds:
  - `pub is_open: bool` (controls dedicated Export OS viewport)
  - `pub export_mode: ExportTargetMode`
  - `pub directory_path: String`
  - `pub path_validation_error: Option<String>`
- Existing `subpath` defaults to `"/music"`. Both `subpath` and `directory_path` support manual `TextEdit` editing with live validation on edit; manual `subpath` rejects `..` traversal components. When `Browse` in `RemovableDrive` mode returns a directory outside the selected device's mount point, `path_validation_error` is set to an inline red error message and `subpath` reverts to the previous valid relative subpath (defaulting to `"/music"`).
