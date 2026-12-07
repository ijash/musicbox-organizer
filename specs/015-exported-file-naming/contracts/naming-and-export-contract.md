# Contract: Naming, Import, Export Safety, CLI, and Compatibility Audit

**Feature**: `015-exported-file-naming`
**Date**: 2026-12-07

## 1. Filename Grammar Contract

```text
^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$
```

- Fixed prefix: `mbx_` (4 bytes)
- Order code: 4 lowercase ASCII base-26 letters `aaaa` (0) through `zzzz` (456,975)
- Separator: `_` (1 byte)
- Suffix: 1 to 115 lowercase ASCII characters from `[a-z0-9_]` with no leading or trailing `_` and no consecutive `__`
- Extension: `.mp3` (4 bytes, always lowercase)
- Total length: 14 to 128 bytes inclusive

## 2. Public Rust Service API (`src/services/naming.rs`)

```rust
pub const EXPORT_PREFIX: &str = "mbx";
pub const CODE_WIDTH: usize = 4;
pub const MAX_TRACKS: u32 = 456_976;
pub const MAX_FILENAME_BYTES: usize = 128;
pub const MAX_SUFFIX_BYTES: usize = 115;

pub fn encode_order_code(index: u32) -> Result<String, String>;
pub fn decode_order_code(code: &str) -> Result<u32, String>;
pub fn parse_export_filename(filename: &str) -> Option<(&str, &str)>;
pub fn is_valid_export_filename(filename: &str) -> bool;
pub fn is_existing_export_mp3(filename: &str) -> bool;
pub fn strip_export_prefix(filename: &str) -> String;
pub fn normalize_import_stem(filename: &str) -> String;
pub fn sanitize_suffix(input: &str) -> String;
pub fn format_export_filename(track_index: u32, original_filename: &str) -> Result<String, String>;
pub fn format_export_filename_from_title(
    track_index: u32,
    id3_title: &str,
    original_filename: &str,
) -> Result<String, Box<dyn std::error::Error>>;
```

Behavioral guarantees:
- `encode_order_code(0) == Ok("aaaa")`, `encode_order_code(25) == Ok("aaaz")`, `encode_order_code(26) == Ok("aaba")`, `encode_order_code(456_975) == Ok("zzzz")`, `encode_order_code(456_976).is_err()`.
- `decode_order_code` rejects uppercase letters, digits, non-ASCII, and lengths != 4.
- `strip_export_prefix("mbx_aaab_my_song.mp3") == "my_song.mp3"`.
- `strip_export_prefix("mbx_aaaa_mbx_aaab_song.mp3") == "mbx_aaab_song.mp3"` (strips exactly one prefix).
- `strip_export_prefix("mbx_1234_song.mp3") == "mbx_1234_song.mp3"` (does not strip invalid contract).
- `sanitize_suffix("My Song (Live) - 2026!") == "my_song_live_2026"`.
- `sanitize_suffix("!!! ♪♪♪") == "track"`.
- `sanitize_suffix` always returns `1..=115` ASCII bytes from `[a-z0-9_]` with no leading or trailing `_`.

## 3. Public Rust Export Preflight & Execution API (`src/services/export_service.rs`)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportConflictPolicy {
    FailIfConflicts,
    Overwrite,
    Skip,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportPlanEntry {
    pub index: u32,
    pub source_path: PathBuf,
    pub destination_filename: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExportConflictScan {
    pub existing_mbx_files: Vec<PathBuf>,
    pub exact_collisions: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExportExecutionReport {
    pub files_written: usize,
    pub files_skipped: usize,
    pub total_bytes: u64,
}

pub fn build_export_plan(tracks: &[ProjectTrack]) -> Result<Vec<ExportPlanEntry>, String>;
pub fn scan_export_conflicts(
    dest_dir: &Path,
    plan: &[ExportPlanEntry],
) -> Result<ExportConflictScan, Box<dyn Error>>;
pub fn execute_export_plan<F>(
    plan: &[ExportPlanEntry],
    dest_dir: &Path,
    mode: ExportTargetMode,
    policy: ExportConflictPolicy,
    on_step: F,
) -> Result<ExportExecutionReport, Box<dyn Error>>
where
    F: FnMut(usize, usize, &str);
```

Behavioral guarantees:
- `build_export_plan` validates all tracks and generates all destination filenames before any filesystem I/O occurs.
- `execute_export_plan` enforces `validate_export_destination` (including source-directory overlap guard) before deleting or writing any file.
- `ExportConflictPolicy::FailIfConflicts` fails before any deletion or copy when `existing_mbx_files` is non-empty.
- `ExportConflictPolicy::Overwrite` deletes only files in `existing_mbx_files` and copies every planned entry.
- `ExportConflictPolicy::Skip` deletes zero files, skips entries whose destination filename already exists (case-insensitive check), and copies all remaining entries.

## 4. GUI Conflict Dialog Contract (`src/ui/export_panel.rs`)

- Exposed functions:
  - `prepare_export_or_prompt_conflict(app: &mut MusicBoxApp)` (preflight check for both Directory and non-reformat RemovableDrive modes)
  - `render_export_conflict_dialog(app: &mut MusicBoxApp, ctx: &egui::Context)` (immediate secondary viewport with app icon)
  - `render_export_conflict_contents(app: &mut MusicBoxApp, ctx: &egui::Context)` (panel body directly testable with `egui_kittest`)
- Required visible labels/buttons:
  - Heading/notice text displaying count of existing `mbx_*.mp3` files and destination path
  - Button `"Overwrite"`
  - Button `"Skip"`
  - Button `"Cancel"`
- Single modal per export; zero per-file prompts; zero file modifications before button click.

## 5. CLI Export & Audit Contract (`src/main.rs`)

- `musicbox export [--directory <PATH> | --output-dir <PATH>] [--overwrite | --skip]`
  - Rejects `--overwrite` and `--skip` passed together (exit code 1).
  - Pre-computes all filenames with `build_export_plan`.
  - If destination contains existing `mbx_*.mp3` files and neither `--overwrite` nor `--skip` is passed:
    - Interactive TTY: prompts once for `[o]verwrite / [s]kip / [c]ancel`.
    - Non-interactive stdin: prints error requiring `--overwrite` or `--skip`, modifies 0 files, and exits with code 1.
- `musicbox check-compat <dir>`
  - Audits directory against `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`, unique 4-letter order codes, ASCII byte-order sort, ASCII-only characters, and 128-byte max filename length.
