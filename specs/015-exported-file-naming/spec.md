# Feature Specification: Exported MP3 File Naming Contract

**Feature Branch**: `feat/015-exported-file-naming`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "Change exported MP3 file naming to the `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` contract as defined in `.specify/memory/roadmap-extra/file-naming.md`, including deterministic base-26 name generation, strict import prefix stripping, export-level conflict safety (overwrite/skip/cancel), 128-byte filename cap, full cutover across GUI/CLI/catalog/compatibility audit, and Constitution Principle IX alignment."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Export MP3 Files With Standardized Orderable Names (Priority: P1)

A user organizes a playlist and exports MP3 files to a removable drive or local folder. The system generates deterministic, lowercase ASCII filenames in the exact format `mbx_<code>_<suffix>.mp3` so primitive audio players play every track in the final playlist order.

**Why this priority**: Deterministic lexicographical playback order is the core purpose of MusicBox Organizer. Every export workflow depends on this naming contract.

**Independent Test**: Add tracks with mixed-case titles, spaces, punctuation, Unicode characters, duplicate titles, missing ID3 titles, and very long titles. Preview the export filenames in the playlist table and run an export. Verify every exported file matches `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`, sorts in final playlist order by ASCII byte order, and stays within 128 bytes.

**Acceptance Scenarios**:

1. **Given** a playlist with tracks at positions 1, 2, 26, and 27, **When** the system generates export filenames, **Then** the order codes are `aaaa`, `aaab`, `aaaz`, and `aaba` in strict 4-letter base-26 sequence.
2. **Given** a track at position 1 with ID3 title `My Song (Live) - 2026!`, **When** the system generates the export filename, **Then** the output is `mbx_aaaa_my_song_live_2026.mp3`.
3. **Given** a track at position 1 with an empty or whitespace-only ID3 title and source filename `Summer Vibes!.MP3`, **When** the system generates the export filename, **Then** the output is `mbx_aaaa_summer_vibes.mp3`.
4. **Given** a track whose ID3 title and filename stem contain only symbols or non-ASCII characters (for example `!!! ♪♪♪`), **When** the system generates the export filename, **Then** the suffix falls back to `track` (for example `mbx_aaaa_track.mp3`).
5. **Given** two tracks with the identical title `Intro` at positions 1 and 2, **When** the system generates export filenames, **Then** both tracks get distinct filenames `mbx_aaaa_intro.mp3` and `mbx_aaab_intro.mp3`.
6. **Given** a track with a title longer than 115 sanitized characters, **When** the system generates the export filename, **Then** the system truncates only the suffix so the total filename length is at most 128 bytes, removes any trailing `_`, and keeps `mbx_<code>_` and `.mp3` intact.
7. **Given** a track list with more than 456,976 tracks, **When** the user initiates export, **Then** the system rejects the export with a clear error before copying any file.

---

### User Story 2 - Safe Export Conflict Resolution for Existing Exported Files (Priority: P1)

A user exports a playlist to a destination directory or removable drive that already contains `mbx_*.mp3` files from an earlier export. Before copying or modifying any file, the system prepares all destination names, detects the existing `mbx_*.mp3` files, and shows one notice for the whole export asking the user to Overwrite, Skip, or Cancel.

**Why this priority**: Preventing silent data overwrite and preventing stale exported files from mixing into a new playlist are mandatory safety guarantees.

**Independent Test**: Create a destination folder containing existing `mbx_aaaa_old.mp3`, `mbx_aaab_keep.mp3`, and an unrelated file `notes.txt`. Trigger an export of a new playlist to that folder. Verify one single notice appears before any file changes, and verify each choice (Overwrite, Skip, Cancel) behaves as specified while leaving `notes.txt` untouched.

**Acceptance Scenarios**:

1. **Given** a destination folder containing existing `mbx_*.mp3` files and no reformat active, **When** the user starts an export, **Then** the system shows one notice for the entire export with three choices: Overwrite, Skip, and Cancel, and makes no file changes until the user confirms.
2. **Given** the conflict notice is shown, **When** the user chooses Overwrite, **Then** the system removes all existing `mbx_*.mp3` files in the destination folder, keeps unrelated non-`mbx_*.mp3` files untouched, and copies all tracks in the new playlist.
3. **Given** the conflict notice is shown, **When** the user chooses Skip, **Then** the system leaves all existing files in the destination untouched, skips copying any track whose exact destination filename already exists, and copies all remaining tracks whose destination filenames do not exist.
4. **Given** the conflict notice is shown, **When** the user chooses Cancel, **Then** the system aborts the export and leaves every file in the destination unchanged.
5. **Given** a destination folder with no existing `mbx_*.mp3` files, **When** the user starts an export, **Then** the export proceeds directly without showing a conflict notice.
6. **Given** Removable Drive export mode with Reformat Media enabled, **When** the user starts an export, **Then** the existing destructive reformat confirmation flow runs and no separate `mbx_*.mp3` conflict notice appears.
7. **Given** a destination folder that matches any source track directory, **When** the user selects or exports to that folder, **Then** the source-directory overlap guard blocks the export before any conflict check or file write occurs.

---

### User Story 3 - Clean Re-Import of Previously Exported MP3 Files (Priority: P2)

A user imports MP3 files that were previously exported by MusicBox Organizer (for example `mbx_aaab_my_song.mp3`). The system detects the complete contract, strips exactly one `mbx_<code>_` prefix from the logical source name, and prevents stacked prefixes when the user edits and exports again.

**Why this priority**: Users often load files back from a USB drive or export folder to reorder a playlist. Without strict prefix stripping, re-exported names become `mbx_aaaa_mbx_aaab_my_song.mp3`.

**Independent Test**: Import a folder containing `mbx_aaab_my_song.mp3`, `mbx_aaaa_mbx_aaab_nested.mp3`, `mbx_1234_bad.mp3`, `mbx_AAAA_upper.mp3`, and `mbx_custom.mp3`. Verify only valid contract names strip one prefix, original source files on disk stay untouched, and re-exporting produces clean single-prefix names.

**Acceptance Scenarios**:

1. **Given** an imported file named `mbx_aaab_my_song.mp3` with no ID3 title, **When** the user imports it via folder scan, auto-load, or Add MP3, **Then** the system derives source name `my_song.mp3` and fallback title `my_song`, without renaming the file on disk.
2. **Given** an imported file named `mbx_aaab_my_song.mp3` reordered to position 1, **When** the user exports the playlist, **Then** the exported filename is `mbx_aaaa_my_song.mp3` (no stacked `mbx_` prefix).
3. **Given** an imported file named `mbx_aaaa_mbx_aaab_song.mp3`, **When** the system detects the contract, **Then** it removes only one leading `mbx_aaaa_` prefix, leaving `mbx_aaab_song.mp3` as the source name.
4. **Given** imported files named `mbx_1234_song.mp3`, `mbx_abc_song.mp3`, `mbx_AAAA_song.mp3`, `mbx_aaaa_MySong.mp3`, `mbx_aaaa_my-song.mp3`, or `mbx_aaaa_.mp3`, **When** the user imports them, **Then** the system does not strip any prefix because they do not satisfy the complete contract.

---

### User Story 4 - Unified Contract Across Preview, Catalog, CLI, Compatibility Audit, and Constitution (Priority: P2)

Every place in MusicBox Organizer that displays, writes, or audits exported MP3 filenames uses the exact same `mbx_<code>_<suffix>.mp3` contract. Constitution Principle IX reflects the new contract.

**Why this priority**: Mixed naming contracts between table preview, file export, printable catalogs, CLI, and `check-compat` confuse users and cause false audit failures.

**Independent Test**: Load a playlist, inspect the playlist table Export Filename column, export files via GUI and CLI, export PDF/TXT/RTF catalogs with Export Filename enabled, and run `musicbox check-compat` on the exported directory. Verify all surfaces display and validate the exact same `mbx_<code>_<suffix>.mp3` names.

**Acceptance Scenarios**:

1. **Given** tracks loaded in the GUI playlist table, **When** the user edits a title or reorders tracks, **Then** the Export Filename column updates immediately to the exact `mbx_<code>_<suffix>.mp3` filename that export will write.
2. **Given** a user exports a catalog (PDF, TXT, or RTF) with the Export Filename field enabled, **When** the catalog is generated, **Then** every track shows its `mbx_<code>_<suffix>.mp3` filename.
3. **Given** a directory exported with the new contract, **When** the user runs `musicbox check-compat <dir>`, **Then** the compatibility audit reports 100% compatible (order, ASCII, <= 128-byte length, and contract format all pass).
4. **Given** a directory containing legacy `AAAA-song.mp3` or non-contract filenames, **When** the user runs `musicbox check-compat <dir>`, **Then** the compatibility audit flags format violations.
5. **Given** a user runs CLI `musicbox export` against a destination containing existing `mbx_*.mp3` files, **When** the user runs interactively, **Then** the CLI prompts once for Overwrite, Skip, or Cancel before writing; when run non-interactively, explicit `--overwrite` or `--skip` flags control behavior and missing confirmation aborts safely without modifying files.

---

### Edge Cases

- **Suffix truncation leaving trailing underscores**: If truncating the suffix to 115 bytes cuts inside a word boundary and leaves trailing `_` characters, the system trims trailing `_`. If the result is empty, the system uses `track`.
- **Upper-case or mixed-case source extension**: A source file named `Track.MP3` or `Track.Mp3` always exports with lowercase `.mp3`.
- **Destination does not exist yet**: When exporting to a new directory path that does not exist on disk yet, no existing `mbx_*.mp3` files exist; the system creates the directory and exports directly without a conflict notice.
- **Case-insensitive filesystems (FAT32, Windows, macOS)**: Existing conflict detection matches files whose name starts with `mbx_` and ends with `.mp3` case-insensitively (for example `MBX_AAAA_SONG.MP3` on FAT32) so overwrite/skip checks remain reliable across operating systems.
- **Unrelated files in destination**: Non-`mbx_*.mp3` files in the destination (for example `playlist.pdf`, `cover.jpg`, `other.mp3`) are never deleted on Overwrite and never trigger the `mbx_*.mp3` conflict notice.
- **Skip leaves mixed old/new files**: When the user chooses Skip and the destination has `mbx_aaaa_old.mp3` while the new playlist exports `mbx_aaaa_new.mp3`, `mbx_aaaa_new.mp3` does not exist so it is copied, while any track whose exact filename already exists is skipped. The notice explains clearly that Overwrite replaces existing `mbx_*.mp3` files and Skip keeps existing files and skips matching names.
- **Partial export failure**: All destination names are generated and validated before any file is deleted or copied. If any track fails name generation (for example index out of range) or validation fails, zero destination files are deleted or written.
- **Non-MP3 or missing source file**: If a source file disappears before copy starts, export fails cleanly with a clear error message.
- **Playlist reorder before export**: Order codes are always computed from the final playlist order at export time, never from random values or stale cached codes.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST format every exported MP3 filename to match the complete contract `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`.
- **FR-002**: System MUST encode the 0-based final playlist position into a fixed-width 4-letter lowercase base-26 order code from `aaaa` (index 0) through `zzzz` (index 456,975), supporting 456,976 tracks (`26^4`) where ASCII byte order matches playlist order.
- **FR-003**: System MUST reject any track index outside `0..=456_975` and any order code outside `[a-z]{4}` with a clear error.
- **FR-004**: System MUST derive the filename suffix from the track ID3 title when non-empty after trimming whitespace, and fall back to the logical source filename stem when the title is empty.
- **FR-005**: System MUST sanitize the suffix by converting ASCII uppercase letters to lowercase, converting spaces, hyphens, punctuation, non-ASCII characters, and any character outside `[a-z0-9]` to `_`, collapsing consecutive `_` characters into one `_`, removing leading and trailing `_` characters, and using `track` if the sanitized suffix is empty.
- **FR-006**: System MUST cap the total exported filename length at 128 bytes by truncating only the suffix to at most 115 bytes, removing any trailing `_` after truncation, falling back to `track` if empty, and preserving `mbx_<code>_` and `.mp3` intact.
- **FR-007**: System MUST detect an exported filename on import ONLY when the filename matches the complete contract `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`.
- **FR-008**: When importing a filename that matches the complete contract, system MUST strip exactly one leading `mbx_<code>_` prefix to derive the logical source name `<suffix>.mp3` (and fallback title `<suffix>` when ID3 title is empty), MUST NOT rename the source file on disk, and MUST NOT stack another `mbx_` prefix on re-export.
- **FR-009**: System MUST NOT strip any prefix from filenames that start with `mbx_` without satisfying the complete contract.
- **FR-010**: System MUST generate and validate all destination filenames for the entire playlist before deleting or copying any file in the destination.
- **FR-011**: Before copying files to a non-reformatted destination, system MUST scan the destination directory for existing `mbx_*.mp3` files (case-insensitive prefix and extension match).
- **FR-012**: When one or more existing `mbx_*.mp3` files are found in the destination (and Reformat Media is not enabled), system MUST present ONE export-level conflict notice for the entire export asking the user to choose Overwrite, Skip, or Cancel, and MUST NOT prompt per file and MUST NOT modify any destination file before user confirmation.
- **FR-013**: When the user selects Overwrite in the conflict notice, system MUST delete all existing `mbx_*.mp3` files in the destination directory (leaving all non-`mbx_*.mp3` files untouched) and then copy all exported tracks.
- **FR-014**: When the user selects Skip in the conflict notice, system MUST leave existing destination files untouched, skip copying any track whose exact destination filename already exists, and copy all remaining tracks.
- **FR-015**: When the user selects Cancel in the conflict notice, system MUST abort the export without modifying any file in the destination.
- **FR-016**: System MUST retain the existing source-directory overlap guard and forbid using any destination directory that matches a source track directory.
- **FR-017**: System MUST display and export the same `mbx_<code>_<suffix>.mp3` filenames consistently across the GUI playlist table, GUI Directory export, GUI Removable Drive export, CLI `musicbox export`, catalog exporters (PDF, TXT, RTF), and in-place rename helpers.
- **FR-018**: System MUST support export conflict confirmation in CLI `musicbox export` via a single interactive prompt (Overwrite, Skip, Cancel) or explicit `--overwrite` / `--skip` flags, and MUST abort safely without modifying files if conflicts exist without confirmation.
- **FR-019**: System MUST update the compatibility audit (`musicbox check-compat`) to validate the complete `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` contract, unique order codes, ASCII byte-order sorting, and the 128-byte maximum filename length.
- **FR-020**: System MUST amend `.specify/memory/constitution.md` Principle IX to specify the `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` contract (replacing `XXYY-<slug>.mp3`) with proper semver governance metadata.

### Key Entities

- **Exported Filename Contract**: Immutable naming rule `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` with fixed 4-letter base-26 order code, lowercase ASCII/digit/underscore suffix, `.mp3` extension, and 128-byte max length.
- **Export Manifest / Plan**: Pre-computed ordered list of `(source_path, destination_filename)` entries generated and validated for the whole playlist before any filesystem write occurs.
- **Export Conflict Scan Result**: Summary of existing `mbx_*.mp3` files detected in the destination directory before export execution.
- **Export Conflict Resolution**: User decision for the entire export: `Overwrite` (replace existing `mbx_*.mp3` set), `Skip` (skip matching destination filenames), or `Cancel` (abort export).

## Boundaries

- **Always**:
  - Keep all filenames strictly ASCII lowercase (`a-z`, `0-9`, `_`, and `.mp3`) and at most 128 bytes.
  - Validate and pre-compute the full export manifest before any filesystem write or delete.
  - Require explicit user confirmation before overwriting or deleting existing `mbx_*.mp3` files.
  - Verify core naming, import, export conflict safety, compatibility audit, and GUI conflict dialog interactions with automated unit, integration, and `egui_kittest` tests.
  - Rebuild the application binary (`cargo build` and `cargo build --release`) after implementation completes.
- **Ask First**:
  - Adding any new external crate dependency (keep binary footprint `< 20 MB` and prefer zero new dependencies).
  - Changing contract format or version rules after release.
  - Merging `feat/015-exported-file-naming` into `Development` or `Main`, or pushing branches/tags.
- **Never**:
  - Rename or modify original source MP3 files during import.
  - Delete unrelated non-`mbx_*.mp3` files in a destination folder during Overwrite.
  - Prompt once per file during export conflict handling.
  - Silently change the naming contract without versioned migration.
  - Commit directly to `Development` or `Main`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of generated export filenames across valid playlists (indices `0..=456_975`, arbitrary Unicode/symbol/long/empty titles) match `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` and are at most 128 bytes long.
- **SC-002**: Sorting any exported playlist by raw ASCII byte order matches the final playlist order with 0 ordering discrepancies across the full 456,976-track range.
- **SC-003**: 100% of valid exported files re-imported and re-exported keep a single `mbx_<code>_` prefix, and 0 invalid `mbx_*` filenames are mistakenly stripped.
- **SC-004**: Exporting to a destination with existing `mbx_*.mp3` files triggers at most 1 confirmation notice per export, writes or deletes 0 files prior to confirmation, deletes 0 unrelated files on Overwrite, and modifies 0 files on Cancel.
- **SC-005**: 100% of GUI surfaces (playlist table, export dialog, conflict notice, catalog export), CLI commands (`export`, `check-compat`), and `cargo test` unit/integration/headless GUI test suites pass without regression.
- **SC-006**: Standalone release binary remains `< 20 MB` with zero new external runtime dependencies.

## Out of Scope (Deferred)

- **Future metadata fields in filename suffix**: Reserved for a future versioned naming contract; this version uses `mbx_<code>_<suffix>.mp3` only.
- **Automatic migration tool to batch-rename old `XXYY-` USB drives in place**: Users re-export playlists from MusicBox Organizer instead.
- **Subdirectory / multi-folder export structures**: Export writes a flat playlist directory for primitive player compatibility.

## Assumptions

- Fixed 4-letter order codes (`aaaa`..`zzzz`, 456,976 tracks) cover all practical playlists and never mix widths within one export.
- The 128-byte filename limit (115-byte suffix limit) satisfies FAT32, NTFS, ext4, APFS, Windows path budgets, and microcontroller/portable audio player constraints.
- Overwrite removes only existing `mbx_*.mp3` files in the target export directory and preserves unrelated files; Skip preserves all existing files and skips copying only tracks whose exact destination filename already exists.
- The `.mp3` extension is always lowercase regardless of source filename casing.
- No new third-party dependencies (such as a regex crate) are required because contract validation (`^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`) is simple, fast, and exact in pure Rust standard library code.
- Constitution Principle IX amendment is included as part of this feature branch so repository governance matches the implemented contract.
