# Implementation Plan: Centralize UI Configuration

**Branch**: `chore/centralize-ui-config` | **Date**: 2026-12-02 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/014-centralize-ui-config/spec.md`

**Note**: This template is filled in by the `/speckit-plan` command; its definition describes the execution workflow.

## Summary

Extract all hardcoded UI configuration values (dimensions, colors, fonts, symbols, logo paths) from `src/main.rs` and `src/ui/*.rs` into a centralized `src/ui_config.toml` file grouped into logical TOML sections. The configuration is embedded at compile time using `include_str!` and parsed at runtime using `serde` and `toml` crate, maintaining the app as a single standalone offline binary under 20 MB.

## Technical Context

**Language/Version**: Rust 1.75+ (edition 2024)

**Primary Dependencies**: `toml` (add), `serde` (already present, derive feature enabled)

**Storage**: Embedded TOML string in binary via `include_str!` at compile time

**Testing**: `cargo test` with `egui_kittest` for GUI verification; unit tests for config parsing

**Target Platform**: Windows, macOS, Linux (cross-platform via eframe/egui)

**Project Type**: Desktop GUI application (eframe/egui)

**Performance Goals**: 60 fps UI rendering; config loaded once at startup

**Constraints**: Binary size < 20 MB; standalone offline binary; no external config file dependencies

**Scale/Scope**: Centralizes ~30-40 UI values across 10-12 source files

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Lightweight First | ✅ PASS | Adds `toml` dependency; embedded config keeps binary self-contained |
| II. Cross-Platform Native | ✅ PASS | Uses pure Rust `toml` crate; no platform-specific code |
| III. User-Centric Simplicity | ✅ PASS | No user-facing changes; config centralized for developer experience |
| IV. Offline-First & Portable | ✅ PASS | Config embedded at compile time; no runtime file access |
| V. Testable Core Logic | ✅ PASS | Config parsing unit testable; GUI tests via `egui_kittest` |
| VI. Git-First Workflow | ✅ PASS | Feature branch `chore/centralize-ui-config` created per convention |
| VII. Rapid Development | ✅ PASS | One-time setup; future UI changes via single config file |
| VIII. DRY & KISS | ✅ PASS | Extracts duplicates to single source; simple TOML format |
| IX. Device Compatibility | ✅ PASS | No impact on exported playlist naming or device sorting |
| X. ASD-STE100 Documentation | ✅ PASS | All spec/plan/docs use simplified English |

**Gate Result**: ✅ PASS - All constitution principles satisfied.

## Project Structure

### Documentation (this feature)

```text
specs/014-centralize-ui-config/
├── plan.md              # This file (/speckit-plan command output)
├── research.md          # Phase 0 output (/speckit-plan command)
├── data-model.md        # Phase 1 output (/speckit-plan command)
├── quickstart.md        # Phase 1 output (/speckit-plan command)
├── contracts/           # Phase 1 output (/speckit-plan command)
└── tasks.md             # Phase 2 output (/speckit-tasks command - NOT created by /speckit-plan)
```

### Source Code (repository root)

```text
src/
├── main.rs                      # Main entry point (will use config)
├── ui/
│   ├── mod.rs                   # UI module exports
│   ├── config.rs                # NEW: Config loading/parsing (SERDE/TOML)
│   ├── app.rs                   # App window (will use config)
│   ├── toolbar.rs               # Toolbar buttons (will use config)
│   ├── header.rs                # Header/logo (will use config)
│   ├── playlist_table.rs        # Table rows/columns (will use config)
│   ├── audio_bar.rs             # Playback controls (will use config)
│   ├── export_dialog.rs         # Export dialog (will use config)
│   ├── export_catalog_dialog.rs # Catalog export (will use config)
│   ├── export_panel.rs          # Export panel (will use config)
│   ├── warnings.rs              # Warning dialogs (will use config)
│   └── footer.rs                # Footer layout (will use config)
└── ui_config.toml               # NEW: Centralized UI configuration

tests/
├── integration/                 # GUI tests via egui_kittest
└── unit/                        # Unit tests for config parsing
```

**Structure Decision**: Single-project structure (already established). New file `src/ui/config.rs` for config loading; new file `src/ui_config.toml` for configuration data. All existing UI files refactored to read from config struct instead of hardcoded literals.

## Complexity Tracking

> No violations - all constitution principles satisfied. No additional projects or patterns needed.
