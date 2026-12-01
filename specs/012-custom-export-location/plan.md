# Implementation Plan: Custom Export Location & Dedicated Export Dialog

**Branch**: `feat/012-custom-export-location` | **Date**: 2026-12-01 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/012-custom-export-location/spec.md`

## Summary

Collapse the main window's bottom export panel into a single `Export` button that opens a dedicated separate OS window (`export_dialog_viewport`) with two modes: `Removable Drive` (device scan/selection, relative subpath defaulting to `/music` + `Browse`, `Reformat Media` with strict secondary confirmation) and `Directory` (hides device/reformat controls, shows custom `path` + native OS `Browse` defaulting to `{$USER_HOME}/Downloads/musicbox_export`). Persist mode and paths in `UserPreferences`, decouple `ExportService` from mandatory removable-device validation for `Directory` mode, and enforce live + pre-export write permission, source-overlap, and system-root guards.

## Technical Context

**Language/Version**: Rust 2024 edition (`rustc 1.92+`)  
**Primary Dependencies**: `eframe 0.31`, `egui 0.31`, `rfd 0.18`, `serde` / `serde_json` (no new crates)  
**Storage**: Local JSON preferences (`.musicbox_config.json`) + local filesystem MP3 copy  
**Testing**: `cargo test` (`unit_tests`, `integration_tests`, `gui_tests` via `egui_kittest`)  
**Target Platform**: Linux, Windows, macOS (pure-Rust native GUI + OS dialogs)  
**Project Type**: Desktop application (`src/lib.rs` + `src/main.rs`)  
**Performance Goals**: Non-blocking UI thread; background `std::thread::spawn` + `mpsc` export progress  
**Constraints**: Release binary `< 20 MB`, zero temp files left behind, zero FFmpeg dependencies  
**Scale/Scope**: Single-user desktop playlist export (1 to 1,000+ MP3 tracks)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Lightweight First**: Pass — zero new dependencies; `std::env` resolves home/Downloads fallback.
- **II. Cross-Platform Native**: Pass — `eframe`/`egui` immediate viewport + `rfd::FileDialog::pick_folder()` across Linux/Windows/macOS.
- **III. User-Centric Simplicity & Destructive Safety**: Pass — dedicated Export OS window; `Reformat Media` forbidden in `Directory` mode and gated by strict secondary confirmation in `Removable Drive` mode.
- **IV. Offline-First & Portable**: Pass — copy-only semantics; write-permission probe cleans up immediately.
- **V. Testable Core Logic & GUI Interaction Verification**: Pass — unit, integration, and `egui_kittest` GUI tests planned.
- **VI. Git-First Workflow & Conventional Commits**: Pass — working on `feat/012-custom-export-location` off `Development`.
- **VII. Rapid Development & Continuous Rebuild**: Pass — `cargo build --release` and `cargo build` will run upon completion.
- **VIII. DRY & KISS**: Pass — shared `ExportService` copy/validation logic for both modes.
- **IX. Device Compatibility & Naming**: Pass — `XXYY-<slug>.mp3` naming preserved identically for both modes.

## Project Structure

### Documentation (this feature)

```text
specs/012-custom-export-location/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   └── export-dialog-ui.md
└── tasks.md             # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
src/
├── main.rs                  # CLI `export --directory <PATH>` / `--output-dir <PATH>` copy-only parity
├── models/
│   ├── export_job.rs        # ExportTargetMode + ExportJob::new_directory
│   └── preferences.rs       # export_mode, export_device_subpath, export_directory_path + fallbacks
├── services/
│   └── export_service.rs    # Dual-mode export(), validate_export_destination() (permissions, overlap, sys-root, .. traversal)
└── ui/
    ├── app.rs               # Render dedicated Export viewport + load/save preferences
    ├── export_panel.rs      # Collapsed single "Export" trigger button + background export runner
    └── export_dialog.rs     # Dedicated two-mode Export OS window UI (manual + Browse) + CLI ExportDialog compat

specs/010-cross-platform-gui/contracts/
└── gui-components-and-cli-contract.md  # Update section 2 export_panel/export_dialog contract

tests/
├── gui/export_panel_tests.rs                # egui_kittest tests for collapsed button, dialog modes, guards
├── integration/export_integration_tests.rs  # Directory mode export + overlap/permission guard tests
└── unit/
    ├── export_service_tests.rs              # Path validation unit tests
    └── preferences_tests.rs                 # Mode/path persistence & fallback tests
```

**Structure Decision**: Reuse the existing single-crate `models`/`services`/`ui` layout. Keep `export_panel.rs` focused on the main-window trigger + background worker orchestration, and house the dedicated two-mode Export OS window UI in `export_dialog.rs` alongside `ExportDialog`.

## Complexity Tracking

No Constitution violations; no extra complexity layers introduced.
