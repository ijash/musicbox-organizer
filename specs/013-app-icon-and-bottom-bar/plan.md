# Implementation Plan: Application Icon and Bottom Action Bar

**Branch**: `feat/013-app-icon-and-bottom-bar` | **Date**: 2026-12-01 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/013-app-icon-and-bottom-bar/spec.md`

**Note**: This template is filled in by the `/speckit-plan` command; its definition describes the execution workflow.

## Summary

This feature delivers cross-platform application branding and a unified export action bar:

1. **Cross-Platform Application Icon**: Load PNG logo at runtime using `include_bytes!`, decode RGBA pixels to `Arc<egui::IconData>`, apply to main window and all secondary OS dialog viewports via `ViewportBuilder::with_icon`.

2. **Windows Build Resource**: Embed ICO file into Windows executable during build via `build.rs`.

3. **Release Packaging**: Package PNG icon + `.desktop` entry for Linux, `.icns` + `Info.plist` for macOS.

4. **Toolbar Cleanup**: Remove Export Catalog button from toolbar second row.

5. **Unified Bottom Action Bar**: Consolidate export actions into single row - two export buttons (Export Files, Export Catalog) on left, credit text on right, device count label removed.

## Technical Context

**Language/Version**: Rust 2024 Edition

**Primary Dependencies**: 
- `eframe` 0.31 (cross-platform GUI framework)
- `egui` 0.31 (immediate-mode GUI)
- `image` 0.25 (PNG image loading with `png` feature)
- `rfd` 0.18 (native file dialogs)

**Storage**: Local file system (project files, playlists)

**Testing**: `egui_kittest` headless GUI testing via `cargo test`

**Target Platform**: Linux (Wayland/X11), Windows, macOS

**Project Type**: Desktop GUI application (eframe/egui native)

**Performance Goals**: 60 FPS rendering, < 100ms startup

**Constraints**: Release binary ceiling < 20 MB; no external runtimes; no temp files left behind

**Scale/Scope**: Single-file project; one feature branch; ~5-7 file modifications

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
|-----------|-------|--------|
| I. Lightweight First | Binary size < 20 MB after changes | PASS - icon data < 1 MB, no new heavy dependencies |
| II. Cross-Platform Native | Changes apply to Linux, Windows, macOS equally | PASS - eframe/egui handles all platforms |
| III. User-Centric Simplicity | Export actions remain discoverable | PASS - moved to dedicated bottom bar |
| IV. Offline-First & Portable | No network calls, no temp files | PASS - icon embedded, no runtime downloads |
| V. Testable Core Logic | GUI tests updated for new button labels/positions | PASS - `egui_kittest` validates |
| VI. Git-First Workflow | Branch `feat/013-app-icon-and-bottom-bar` created off `Development` | PASS |
| VII. Rapid Development | Minimal diff, rebuild binary after implementation | PASS |
| VIII. DRY & KISS | Reuse existing `load_app_icon()` function; unified bottom bar | PASS |
| X. ASD-STE100 Documentation | Spec written in ASD-STE100 (Simplified Technical English) | PASS |

**GATE RESULT**: PASS - All checks satisfied. Proceed to Phase 0 research.

## Project Structure

### Documentation (this feature)

```text
specs/013-app-icon-and-bottom-bar/
├── plan.md              # This file (/speckit-plan command output)
├── research.md          # Phase 0 output (/speckit-plan command)
├── data-model.md        # Phase 1 output (/speckit-plan command)
├── quickstart.md        # Phase 1 output (/speckit-plan command)
├── contracts/           # Phase 1 output (/speckit-plan command)
│   └── gui-components-and-cli-contract.md
└── tasks.md             # Phase 2 output (/speckit-tasks command - NOT created by /speckit-plan)
```

### Source Code (repository root)

```text
src/
├── main.rs              # eframe entry point - add icon to ViewportBuilder
├── lib.rs               # Module re-exports
├── ui/
│   ├── app.rs           # Add icon loading, apply to all viewports
│   ├── toolbar.rs       # Remove Export Catalog button from second row
│   ├── export_panel.rs  # Add unified bottom bar with Export Files + Export Catalog buttons
│   └── footer.rs        # Update credit text alignment in bottom bar
├── models/
└── services/

tests/
├── gui/                 # Headless egui_kittest coverage
│   ├── playlist_tests.rs
│   ├── export_panel_tests.rs
│   ├── export_catalog_dialog_test.rs
│   ├── export_dialog_test.rs  # NEW - verify Export button behavior
│   └── mod.rs
└── integration_tests.rs
└── unit_tests.rs
```

**Structure Decision**: Single project (DEFAULT) - no changes to project structure required. All modifications are within existing source tree.

## Complexity Tracking

No violations detected. Implementation follows existing patterns:

| Concern | Mitigation |
|---------|------------|
| Icon embedding increases binary size | PNG icon ~128 KB; well under 20 MB ceiling |
| ViewportBuilder changes affect multiple viewports | Centralize `load_app_icon()` function |
| Bottom bar layout changes | Reuse existing `egui::Layout` patterns |

