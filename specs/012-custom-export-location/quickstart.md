# Quickstart & Validation Guide: 012-custom-export-location

## Prerequisites
- Rust toolchain (`rustc 1.92+`, `cargo`)
- Sample MP3 fixtures in `assets/mp3-sample/`

## Automated Validation Commands

1. **Unit & Integration Tests** (models, preferences fallback, path safety/permission guards, dual-mode `ExportService`):
   ```bash
   cargo test --lib --test unit_tests --test integration_tests
   ```
   Expected: All tests pass, including directory-mode export, source-overlap rejection, system-root rejection, and preferences round-trip with `/music` and `Downloads/musicbox_export` fallbacks.

2. **Headless GUI Tests (`egui_kittest`)**:
   ```bash
   cargo test --test gui_tests
   ```
   Expected: Verifies main window collapses export area to single `Export` button, clicking it opens the Export dialog state, switching between `Removable Drive` and `Directory` hides/shows device/reformat controls, invalid/unwritable paths disable `Export`, and `Reformat Media` still enforces two-step confirmation.

3. **Lint, Format, and Release Binary Build**:
   ```bash
   cargo clippy --all-targets -- -D warnings && cargo fmt -- --check && cargo build --release
   ```
   Expected: Zero warnings, clean formatting, and `target/release/musicbox` under `20 MB`.
