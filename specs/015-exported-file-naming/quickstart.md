# Quickstart Validation Guide: Exported MP3 File Naming Contract

**Feature**: `015-exported-file-naming`
**Date**: 2026-12-07

## Prerequisites

- Rust toolchain installed (`cargo`, `rustc`, `clippy`, `rustfmt`).
- Branch `feat/015-exported-file-naming` checked out cleanly.
- Sample MP3 fixtures in `assets/mp3-sample/` (never modify original fixtures; tests copy them into temporary folders).

## Automated Verification Commands

1. Run unit, integration, and headless GUI (`egui_kittest`) tests:
   ```bash
   cargo test
   ```
   Expected outcome: All unit tests (`naming_tests`, `compatibility_tests`, `scanner_tests`, `id3_tests`, `export_service_tests`), integration tests (`export_integration_tests`, `catalog_exporter_test`, `pdf_export_test`), and GUI tests (`export_panel_tests`, `playlist_tests`) pass with 0 failures.

2. Run static analysis and formatting checks:
   ```bash
   cargo clippy --all-targets -- -D warnings
   cargo fmt --all -- --check
   ```
   Expected outcome: Zero warnings and zero formatting diffs.

3. Rebuild debug and release binaries and verify release size ceiling:
   ```bash
   cargo build
   cargo build --release
   ls -lh target/release/musicbox
   ```
   Expected outcome: Both builds succeed and standalone `target/release/musicbox` stays under 20 MB.

## End-to-End Validation Scenarios

### Scenario 1: Standardized Export Naming and Audit
1. Prepare a temporary playlist with mixed-case titles, hyphens, Unicode symbols, duplicate titles, missing titles, and a 200-character title.
2. Export via GUI or CLI (`./target/release/musicbox export --directory /tmp/mbx-test-out`).
3. Inspect filenames in `/tmp/mbx-test-out`:
   - Every filename matches `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`.
   - Every filename is at most 128 bytes.
   - Sorting filenames by raw ASCII order matches playlist order.
4. Run `./target/release/musicbox check-compat /tmp/mbx-test-out`.
   - Expected outcome: `100% COMPATIBLE`.

### Scenario 2: Single Export-Level Conflict Notice (Overwrite / Skip / Cancel)
1. Place an unrelated file `notes.txt` and existing `mbx_aaaa_old.mp3` in `/tmp/mbx-test-out`.
2. Export again to `/tmp/mbx-test-out`.
3. Verify one single notice appears with `Overwrite`, `Skip`, and `Cancel` options, and zero files change before confirmation.
4. Verify:
   - `Cancel` leaves `mbx_aaaa_old.mp3` and `notes.txt` untouched.
   - `Skip` keeps existing files, skips matching filenames, and copies only non-existing filenames.
   - `Overwrite` deletes old `mbx_*.mp3` files, keeps `notes.txt`, and writes all new exported files.

### Scenario 3: Clean Re-Import Without Prefix Stacking
1. Scan `/tmp/mbx-test-out` (containing `mbx_aaaa_my_song.mp3` and an invalid `mbx_1234_keep.mp3`) into a new playlist.
2. Verify `mbx_aaaa_my_song.mp3` strips one prefix to source name `my_song.mp3` (and re-exports as `mbx_<code>_my_song.mp3`), while `mbx_1234_keep.mp3` keeps its full name and original files on disk remain unchanged.
