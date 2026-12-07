# Research: Exported MP3 File Naming Contract

**Feature**: `015-exported-file-naming`
**Date**: 2026-12-07

## Decision 1: Pure Standard Library Contract Parser and Base-26 Codec

- **Decision**: Implement `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` validation, parsing, and true 4-letter base-26 encoding/decoding in pure Rust `std` inside `src/services/naming.rs` with zero new crates.
- **Rationale**: The contract is a fixed ASCII byte grammar (`mbx_` + 4 bytes in `a..=z` + `_` + 1+ bytes in `a..=z | 0..=9 | _` + `.mp3`). Pure byte checks are faster, zero-allocation, compile instantly, and preserve the `< 20 MB` standalone binary ceiling (Constitution Principle I).
- **Alternatives considered**:
  - Adding the `regex` crate: Rejected because it increases binary size and compile time for a 10-line ASCII check.
  - Keeping the old `XXYY` (`c0*676 + c1*26 + c3`, `c2 = c0`, 17,576 tracks) encoder: Rejected because the new contract mandates true base-26 (`aaaa..zzzz`, `26^4 = 456,976` tracks).

## Decision 2: Suffix Sanitization and 128-Byte Filename Cap

- **Decision**: Sanitize suffixes strictly to `[a-z0-9_]+` (converting `-`, spaces, punctuation, and non-ASCII characters to `_`), collapse repeated `_`, trim leading/trailing `_`, cap suffix length at 115 bytes (`128 - 13` fixed contract bytes), trim trailing `_` after truncation, and fall back to `track` if empty.
- **Rationale**: Keeps total exported filenames at most 128 bytes across FAT32, NTFS, ext4, APFS, Windows `MAX_PATH` budgets, and embedded microcontroller players (`DeviceProfile::microcontroller`). Replacing `-` with `_` guarantees sanitizer output always satisfies the contract regex with no mismatches.
- **Alternatives considered**:
  - 255-byte FAT32 limit: Rejected because Windows full paths and embedded players often fail above 128 bytes.
  - Allowing hyphens `-` in suffix: Rejected because `file-naming.md` explicitly requires `_` only (`^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`).

## Decision 3: Non-Destructive Strict Import Prefix Stripping

- **Decision**: Add `parse_export_filename`, `strip_export_prefix`, and `normalize_import_stem` in `src/services/naming.rs`, and apply them on import (`DirectoryScanner::scan_directory`, `Id3Service::read_tags`, `OrganizerTrack::new`, and fallback stem resolution in `format_export_filename_from_title`). Keep `file_path` unchanged so source files on disk are never renamed.
- **Rationale**: Stripping one leading `mbx_<code>_` only when the filename matches the complete contract prevents double prefixes on re-export (`mbx_aaaa_mbx_aaab_song.mp3`) while never touching non-contract filenames like `mbx_1234_song.mp3` or `mbx_AAAA_song.mp3`.
- **Alternatives considered**:
  - Stripping any `mbx_` prefix loosely: Rejected because `file-naming.md` forbids trusting `mbx_` without the complete contract.
  - Renaming source files on disk during import: Rejected because import must be non-destructive.

## Decision 4: Unified Pre-Computed Export Manifest and Single Conflict Gate

- **Decision**: Introduce `ExportPlanEntry`, `ExportConflictScan`, `ExportConflictPolicy`, `build_export_plan`, `scan_export_conflicts`, and `execute_export_plan` in `src/services/export_service.rs`, shared by GUI (`src/ui/export_panel.rs`, `src/ui/export_dialog.rs`) and CLI (`src/main.rs`).
- **Rationale**: Pre-computing and validating all destination filenames before any delete or copy guarantees atomic preflight validation. Scanning destination for `mbx_*.mp3` (case-insensitive prefix and extension match) enables a single export-level confirmation notice (`Overwrite`, `Skip`, `Cancel`) in GUI (modal viewport testable via `egui_kittest`) and CLI (one interactive prompt or `--overwrite` / `--skip` flags), with safe abort if unconfirmed.
- **Alternatives considered**:
  - Per-file overwrite prompt: Rejected because `file-naming.md` forbids asking once per file.
  - Separate copy implementations in GUI and CLI: Rejected to uphold DRY (Constitution Principle VIII) and ensure identical conflict safety across GUI and CLI.

## Decision 5: Full Cutover Across Compatibility Audit, Catalogs, and Constitution

- **Decision**: Switch `CompatibilityService`, `DeviceProfile`, `OrganizerTrack::formatted_filename`, `playlist_table::get_export_filename`, catalog exporters (PDF/TXT/RTF), `Id3Service::apply_xxyy_rename`, CLI help/commands, and `.specify/memory/constitution.md` Principle IX (version `2.0.0`) fully to the `mbx_` contract.
- **Rationale**: Eliminates dual-format ambiguity between GUI preview, exported MP3 files, printed catalogs, and `musicbox check-compat`. Matches Governance semver rules (`1.10.1 -> 2.0.0` for Principle IX redefinition).
- **Alternatives considered**:
  - Accepting legacy `XXYY-` alongside `mbx_` in `check-compat`: Rejected per user decision for clean full cutover.
