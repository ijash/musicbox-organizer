<p align="center">
  <img src="assets/img/logo/png/logo_mbo_256.png" alt="MusicBox Organizer Logo" width="128" height="128" />
</p>

# MusicBox Organizer

Make playlists, edit song details, and export music for your player.

## Overview

![MusicBox Organizer app](./assets/img/screenshot/musicbox-screenshot-overview-linux.png "MusicBox Organizer")

Some simple players sort songs by file name. When you export, MusicBox adds a fixed prefix and 4-letter order code to each name so songs play in playlist order. For example: `mbx_aaaa_first_song.mp3`.

## Key Features

- Add songs from a folder or select MP3 files.
- Edit song titles and artists. Undo or redo changes.
- Preview songs, trim silence, and even out volume.
- Export copies to a folder or USB/SD drive. Your original songs stay in place.
- If the destination already contains `mbx_*.mp3` files, the app shows one notice to overwrite, skip, or cancel before writing.
- The app asks you to confirm before it formats (erases) a drive.
- Make printable catalogs in PDF, TXT, or RTF format.
- Use the app offline on Linux, Windows, and Apple silicon Macs.

## Download and start

Download the package for your computer from the [latest release](https://github.com/ijash/musicbox-organizer/releases/latest).

[![GitHub Release](https://img.shields.io/github/v/release/ijash/musicbox-organizer?style=flat-square)](https://github.com/ijash/musicbox-organizer/releases/latest)

- **Linux (64-bit):** Download `musicbox-linux-x86_64.tar.gz`. Extract it. Open Terminal in the extracted folder and run `./bin/musicbox`.
- **Windows (64-bit):** Download `musicbox-windows-x86_64.zip`. Extract it and open `musicbox.exe`.
- **Mac (Apple silicon):** Download `musicbox-macos-arm64.tar.gz`. Extract it and open `MusicBoxOrganizer.app`.

To start, click **Scan Folder...** or **Add MP3**. Add songs and set their order. Then click **Export Files**.

## What is next?

- Save folder-level project configuration in TOML format.

## Changelog

<details>
<summary>Release history</summary>

### v2.0.0 (2026-12-07)

- **Breaking change: Standardized exported MP3 file naming (`015-exported-file-naming`)**:
  - Replaced legacy `XXYY-<slug>.mp3` filenames with the strict contract `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` (for example, `mbx_aaaa_my_song.mp3`).
  - Switched order codes to fixed 4-letter lowercase base-26 (`aaaa` through `zzzz`), increasing capacity from 17,576 to 456,976 tracks in ASCII sort order.
  - Sanitized suffixes to lowercase letters, digits, and `_` only (no hyphens, no Unicode), capped total exported filenames at 128 bytes (maximum 115 bytes for the suffix), and fell back to `track` when empty.
  - Updated `musicbox check-compat` to validate the new `mbx_` contract, unique order codes, and the 128-byte filename limit, rejecting legacy `XXYY-` filenames.
- **Export conflict safety**:
  - Pre-computed and validated all destination filenames before copying or removing any files.
  - Added one export-level conflict notice in GUI and CLI (`Overwrite`, `Skip`, or `Cancel`) when existing `mbx_*.mp3` files exist in a non-reformatted destination.
  - Added CLI `--overwrite` and `--skip` flags, aborting non-interactive runs safely when unconfirmed conflicts exist.
  - Preserved unrelated non-`mbx_*.mp3` files on `Overwrite` and kept the source-directory overlap guard active.
- **Clean re-import**:
  - Detected only complete `mbx_<code>_<suffix>.mp3` contract names on import and stripped one prefix for logical source names and fallback titles without modifying source files on disk.
- **Documentation & Governance**:
  - Amended Constitution Principle IX to v2.0.0 and added automated GitHub Release changelog extraction from `README.md`.

### Documentation update (2026-12-05)

- Shortened the overview and start steps for new users.
- Kept the full release history in this box.

### v1.3.0 (2026-12-05)

- **Centralized UI configuration**:
  - Moved window, dialog, panel, spacing, font, table, logo, symbol, button, and color values to `src/config/ui_config.toml`.
  - Embedded UI configuration at compile time.
  - Removed runtime dependencies on an external UI configuration file.
  - Standardized supported button labels across the application.
- **UI maintenance**:
  - Added unit tests for UI configuration parsing.
  - Added headless GUI tests for centralized UI rendering values.
  - Preserved the standalone executable size below 20 MB.

### v1.2.0 (2026-12-02)

- **Feature 013 (Application Icon and Bottom Action Bar)**:
  - Embed application icon in main window title bar and taskbar on Linux, macOS, and Windows.
  - Embed `favicon.ico` in Windows executable binary during build.
  - Package application icons in Linux (`.desktop` + PNG) and macOS (`.app` bundle `AppIcon.icns`) release archives.
  - Remove `Export Catalog...` button from toolbar second row.
  - Place `Export Files` and `Export Catalog` buttons side-by-side in bottom action bar (left side).
  - Remove removable device count status label from main window footer.
  - Bottom action bar shows credit text `Made by ijash. Github: musicbox` on right side.

### v1.1.0 (2026-12-01)

- **Feature 012 (Custom Export Location)**:
  - Dedicated auto-sized Export dialog window triggered from main-window `Export` button.
  - Custom `Directory` mode: copy-only export with native OS folder picker + manual path input, persistent path with OS `Downloads/musicbox_export` fallback.
  - Optional `Removable Drive` mode: mount-point `Browse` guard, `/music` fallback, live write-permission/source-overlap/system-root validation, theme-adaptive `Reformat Media` warning with confirmation gate.
  - CLI support: `export --directory <PATH>` / `--output-dir <PATH>` flags.
  - Full write-permission check, source-overlap detection, and system-root blocking.
  - Removable drive auto-mount detection with write-permission guard before export.

- **CLI Enhancements**: Added support for `--version` / `-v` flag in CLI (`musicbox --version`).
- **Platform Stubs**: Replaced silent `Ok(())` no-ops on macOS `format_device` and `eject_device` with honest descriptive unsupported `Err` messages.
- **Audio DSP Input Guard**: Explicitly reject non-MP3 files (`.flac`, `.wav`, etc.) in `process_track`, `trim_silence`, and `normalize_volume` with clear error messages.
- **Metadata & Documentation**:
  - Corrected repository license to `GPL-2.0-only` (GNU General Public License v2.0) matching `LICENSE`.
  - Updated Rust MSRV to `rustc 1.92+` required by dependencies.
  - Sanitized example filenames and paths.
  - Marked legacy GTK3/Relm4 specifications 006 and 007 as `Superseded by Feature 010`.

### v1.0.0 (2026-11-23)

- **Feature 011 (Unified Printable Catalog Exporter)**:
  - Multi-format catalog export for PDF, Plain Text (`.txt`), and Rich Text (`.rtf`).
  - Print-ready PDF card generator with real-world physical dimensions (10×10 cm card, 12×12 cm CD sleeve, A6, A5, A4, or custom down to 1×1 cm).
  - Exact OpenType glyph advance measurement from embedded `Roboto-Regular.ttf` (`cmap`+`hmtx`), replacing heuristic width guesswork.
  - Coupled single-source header metrics and automatic inter-column gap distribution: rightmost column terminates flush at the right margin with zero dead space and zero text overlap/clipping.
  - Dashed cut guidelines (`0.75 pt` width, `[4.0, 2.5]` pattern, `0.5 pt` edge inset) with high contrast against theme backgrounds.
  - Auto-height OS child viewport with zero vertical scrollbars and editable custom header title text.
  - Selectable visual themes via embedded JSON definitions (White Monochrome, Dark Slate, Warm Paper) and support for raster background images.
- **Naming & Device Compatibility (Constitution Principle IX)**:
  - Transitioned from bracketed `[XXXX-file.mp3]` to clean `XXYY-<sanitized_id3_title>.mp3` format (e.g., `AABA-file_name.mp3`).
  - Prioritizes sanitized ID3 Title (lowercased, underscore-delimited), falling back to original filename stem if empty.
- **Playlist Table & UI Polish**:
  - Full-row selection highlighting via `TableRow::set_selected`.
  - 1-click inline cell editing for Title and Artist with immediate auto-focus and keyboard commit/cancel.
  - Active cell edit automatically committed and cleared on track move up/down/removal.
  - Strictly left-aligned cell contents via `Label::truncate` with full-cell click target hitboxes.
- **Audio DSP & Preview Enhancements**:
  - Direct playback switching in Audio Bar without requiring Stop first.
  - Single-pass `process_track` in batch DSP worker preventing double MP3 lossy decode/encode.
  - DSP modal migrated to dedicated non-resizable centered OS child viewport.
  - Fixed dead Cancel button bug in DSP dialog.
- **Removable Media Export Safety**:
  - Dedicated separate confirmation viewport before Removable Media Export.
  - Two-step destructive warning with mandatory acknowledgment checkbox for drive reformatting.
  - Honest unsupported error reporting on Windows format and eject stubs.

### v0.3.0 (2026-11-22)

- **Feature 010 (Unified Cross-Platform GUI)**:
  - Migrated UI from Linux-only GTK3 to single pure-Rust cross-platform `eframe`/`egui` (glow backend) and `rfd` native platform file dialogs.
  - Native GUI window runs identically on Linux, Windows, and macOS with scrollable playlist table, inline Title/Artist editing, reordering, and bounded Undo/Redo.
  - Complete removal of legacy GTK3, Cocoa, and Objective-C dependencies and files.
  - Headless cross-platform GUI test harness via `egui_kittest` running under standard `cargo test` with zero display server / `xvfb-run` requirement.
  - Windows console attachment distinguishing CLI subcommands from GUI double-click launches.
  - Platform-native removable media enumeration for Linux (`/sys/block`), Windows (Win32 `GetLogicalDrives`/`GetDriveTypeW`), and macOS.
  - Two-step confirmation guard for media reformatting before export.
  - In-app audio preview playback controls (`▶ Play`, `⏸ Pause`, `⏹ Stop`) and non-blocking batch Audio DSP dialog.
  - Dark and Light theme toggle using high-contrast standard Unicode glyphs.
  - Standalone release binary size strictly constrained under `< 20 MB`.
  - Multi-OS CI workflow in `.github/workflows/release.yml` executing `cargo test` across Linux, Windows, and macOS.

### v0.1.0 (2026-11-20)

- Initial core release with base-26 lexicographical sort prefix.
- Removable media export to connected USB/SD devices with automatic space checks.
- Two-step FAT32/exFAT device reformat with confirmation warning.
- Non-recursive folder scanner and inline ID3v2 tag editor.
- Audio preview player via `rodio` with play, pause, and stop controls.
- 10-step bounded in-memory undo/redo stack.
- Multi-format playlist exporter (`.txt`, `.rtf`) to `playlist-text/` folder with clear-all behavior.
- Primitive device compatibility audit CLI (`check-compat`).
- GTK3 native desktop GUI with independent dark/light themes.
- Application icon branding assets added under `assets/img/logo/`.

</details>

## License

This app uses the GNU General Public License v2. See [LICENSE](LICENSE).
