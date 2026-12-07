# Data Model: Exported MP3 File Naming Contract

**Feature**: `015-exported-file-naming`
**Date**: 2026-12-07

## Entities and Types

### 1. Naming Contract Constants (`src/services/naming.rs`)

| Constant | Type | Value | Rule |
|---|---|---|---|
| `EXPORT_PREFIX` | `&str` | `"mbx"` | Identifies MusicBox Organizer exported MP3 files. |
| `CODE_WIDTH` | `usize` | `4` | Fixed 4-letter order code width within every export. |
| `MAX_TRACKS` | `u32` | `456_976` | Base-26 capacity (`26^4`), valid indices `0..=456_975`. |
| `MAX_FILENAME_BYTES` | `usize` | `128` | Maximum total exported filename length in bytes. |
| `MAX_SUFFIX_BYTES` | `usize` | `115` | `128 - ("mbx_".len() + 4 + "_".len() + ".mp3".len())`. |

### 2. ParsedExportFilename (`src/services/naming.rs`)

| Field | Type | Constraints |
|---|---|---|
| `code` | `&str` | Exactly 4 lowercase ASCII letters `[a-z]{4}` (`aaaa`..`zzzz`). |
| `suffix` | `&str` | Non-empty lowercase ASCII `[a-z0-9_]+`. |

Validation rules:
- Input must match `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` completely.
- Any uppercase letter, hyphen, space, non-ASCII byte, empty suffix, wrong code width, or non-`.mp3` extension returns `None`.

### 3. ExportPlanEntry (`src/services/export_service.rs`)

| Field | Type | Description |
|---|---|---|
| `index` | `u32` | Final 0-based playlist position (`0..456_976`). |
| `source_path` | `PathBuf` | Real on-disk source MP3 path (never modified). |
| `destination_filename` | `String` | Pre-computed contract-compliant filename (`<= 128` bytes). |

Validation rules:
- Every entry in an export plan is generated from final playlist order before any file deletion or copy starts.
- Every `destination_filename` satisfies `is_valid_export_filename` and `len() <= 128`.
- Duplicate titles produce distinct entries because each entry has a unique 4-letter order code.

### 4. ExportConflictScan (`src/services/export_service.rs`)

| Field | Type | Description |
|---|---|---|
| `existing_mbx_files` | `Vec<PathBuf>` | Sorted paths of existing destination files matching `mbx_*.mp3` (case-insensitive prefix and extension). |
| `exact_collisions` | `Vec<String>` | Planned `destination_filename` entries that already exist in destination (case-insensitive comparison). |

Helper methods:
- `has_conflicts(&self) -> bool`: Returns `!self.existing_mbx_files.is_empty()`.
- `existing_count(&self) -> usize`: Returns `self.existing_mbx_files.len()`.

### 5. ExportConflictPolicy (`src/services/export_service.rs`)

| Variant | Behavior when `existing_mbx_files` is non-empty |
|---|---|
| `FailIfConflicts` | Abort before deleting or writing any file; return error requiring confirmation. |
| `Overwrite` | Delete only files listed in `existing_mbx_files` (keep unrelated files untouched), then copy all planned entries. |
| `Skip` | Keep all existing files untouched; skip copying entries whose exact destination filename already exists; copy all remaining entries. |

### 6. ExportExecutionReport (`src/services/export_service.rs`)

| Field | Type | Description |
|---|---|---|
| `files_written` | `usize` | Number of tracks copied to destination. |
| `files_skipped` | `usize` | Number of tracks skipped under `ExportConflictPolicy::Skip`. |
| `total_bytes` | `u64` | Total bytes written across copied tracks. |

### 7. ExportPanelState Extensions (`src/ui/export_panel.rs`)

| New Field | Type | Default | Description |
|---|---|---|---|
| `show_conflict_dialog` | `bool` | `false` | Controls visibility of the single export-level conflict modal. |
| `pending_conflict_target` | `Option<PathBuf>` | `None` | Destination directory awaiting conflict decision. |
| `pending_conflict_mode` | `Option<ExportTargetMode>` | `None` | Mode (`Directory` or `RemovableDrive`) for pending export. |
| `pending_conflict_files` | `Vec<PathBuf>` | `Vec::new()` | Existing `mbx_*.mp3` files detected during preflight scan. |
| `pending_export_plan` | `Vec<ExportPlanEntry>` | `Vec::new()` | Pre-computed manifest awaiting user decision. |

### 8. DeviceProfile Updates (`src/models/compatibility.rs`)

| Profile | `max_path` | `max_tracks` |
|---|---|---|
| `portable_player()` | `128` | `456_976` |
| `car_head_unit()` | `128` | `9_999` |
| `microcontroller()` | `128` | `1_000` |

## State Transitions: GUI Export Flow

1. **Idle -> Preflight**: User clicks `Export` in Export Dialog.
2. **Preflight -> Error**: `build_export_plan` fails (empty playlist or `> 456,976` tracks) OR `validate_export_destination` fails (source overlap, system root, unwritable). No files modified.
3. **Preflight -> ReformatConfirm**: Mode is `RemovableDrive` and `reformat_enabled == true`. Existing destructive reformat modal opens (supersedes conflict modal).
4. **Preflight -> ConflictNotice**: Mode is `Directory` OR (`RemovableDrive` with `reformat_enabled == false`), AND `scan_export_conflicts` finds `>= 1` existing `mbx_*.mp3` file. Single modal opens; zero files written or deleted.
5. **Preflight -> Exporting**: No existing `mbx_*.mp3` files found. Background worker starts directly.
6. **ConflictNotice -> Exporting (Overwrite)**: User clicks `Overwrite`. Modal closes; worker deletes `existing_mbx_files` and copies all planned entries.
7. **ConflictNotice -> Exporting (Skip)**: User clicks `Skip`. Modal closes; worker leaves existing files untouched, skips matching filenames, and copies remaining entries.
8. **ConflictNotice -> Idle (Cancel)**: User clicks `Cancel` or closes modal. Pending state clears; zero files written or deleted.
