# Implementation Plan: Exported MP3 File Naming Contract

**Branch**: `feat/015-exported-file-naming` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/015-exported-file-naming/spec.md`

## Summary

Replace the legacy `XXYY-<slug>.mp3` naming scheme with the standardized `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` contract across MusicBox Organizer. Implement a pure-Rust base-26 codec (`aaaa`..`zzzz`, 456,976 tracks), strict `_`-only suffix sanitizer capped at 128 total filename bytes (115-byte suffix), strict non-destructive import prefix stripping, pre-computed export manifests with single export-level conflict confirmation (`Overwrite`, `Skip`, `Cancel`) in GUI and CLI, updated `check-compat` validation, catalog/table parity, and Constitution Principle IX amendment (`v2.0.0`).

## Technical Context

**Language/Version**: Rust (Edition 2024, stable toolchain)

**Primary Dependencies**: `eframe 0.31`, `egui 0.31`, `egui_extras 0.31`, `rfd 0.18`, `id3 1.14`, `krilla 0.8.2`, `serde 1`, `toml 0.8`, `chrono 0.4`, `uuid 1`, `tempfile 3` (zero new dependencies added)

**Storage**: Local filesystem (MP3 files, project `.txt` files, TOML UI config, JSON preferences)

**Testing**: `cargo test` (`unit_tests`, `integration_tests`, `gui_tests` via headless `egui_kittest`)

**Target Platform**: Cross-platform desktop (Linux, Windows, macOS)

**Project Type**: Single-crate Rust desktop GUI + CLI application

**Performance Goals**: Zero-overhead ASCII naming/validation (< 1 ms for 1,000 tracks); non-blocking background thread export with `mpsc` progress channel

**Constraints**: Release binary `< 20 MB`; zero network calls; zero temp files left behind; FAT32/Windows/macOS/Linux and primitive player compatibility (`<= 128` byte filenames, ASCII-only lowercase)

**Scale/Scope**: Up to 456,976 tracks (`26^4`) per export; touches naming, import, export service, GUI export dialog/panel/table/catalog, CLI, compatibility audit, constitution, and test suites

## Constitution Check

*GATE: Evaluated before Phase 0 research and re-checked after Phase 1 design.*

| Principle | Status | Notes |
|---|---|---|
| I. Lightweight First (`< 20 MB`) | PASS | Zero new crate dependencies; pure `std` ASCII parser and base-26 codec. |
| II. Cross-Platform Native | PASS | Pure `eframe`/`egui` modal viewport and `std::fs` case-insensitive conflict detection work identically on Linux, Windows, and macOS. |
| III. User-Centric Simplicity & Destructive Safety | PASS | Single export-level conflict confirmation dialog (`Overwrite`, `Skip`, `Cancel`) prevents accidental overwrites without per-file prompts; existing Reformat Media double-confirmation stays intact. |
| IV. Offline-First & Portable | PASS | Pure local filesystem operations; zero temp files left behind. |
| V. Testable Core Logic & GUI Verification | PASS | Core naming, import, export preflight/conflict logic decoupled in `src/services/`; conflict modal testable headlessly via `egui_kittest` (`render_export_conflict_contents`). |
| VI. Git-First & Conventional Commits | PASS | Work isolated on `feat/015-exported-file-naming` branched off fast-forwarded `Development`; no direct commits to `Development` or `Main`; no merge/push without user instruction. |
| VII. Rapid Development & Continuous Rebuild | PASS | Final verification rebuilds both `cargo build` and `cargo build --release`. |
| VIII. DRY & KISS | PASS | Single shared `naming` module and single shared `export_service` preflight/execution pipeline used by GUI, CLI, and catalogs. |
| IX. Device Compatibility & Naming | AMENDMENT INCLUDED | Specification FR-020 explicitly amends Principle IX in `.specify/memory/constitution.md` (`v1.10.1 -> v2.0.0`) from `XXYY-<slug>.mp3` to `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`. |
| X. ASD-STE100 Documentation | PASS | All specification, design, constitution, and README artifacts follow Simplified Technical English. |

## Project Structure

### Documentation (this feature)

```text
specs/015-exported-file-naming/
├── spec.md                                  # Feature specification (approved)
├── plan.md                                  # This implementation plan
├── research.md                              # Architecture decisions and rationale
├── data-model.md                            # Entities, validation rules, GUI state transitions
├── quickstart.md                            # End-to-end validation guide
├── checklists/
│   └── requirements.md                      # Specification quality checklist
├── contracts/
│   └── naming-and-export-contract.md        # Filename grammar, Rust API, GUI, CLI contracts
└── tasks.md                                 # Created in Phase 3 after Plan approval
```

### Source Code (repository root)

```text
.specify/
└── memory/
    ├── constitution.md                      # Amend Principle IX to mbx_ contract (v2.0.0)
    └── roadmap.md                           # Mark file-naming item complete upon delivery

src/
├── models/
│   ├── compatibility.rs                     # Update DeviceProfile max_path=128, max_tracks=456_976
│   ├── session_state.rs                     # Use encode_order_code on track reorder
│   └── track_metadata.rs                    # Strip valid mbx_ prefix on import; format mbx_ filenames
├── services/
│   ├── naming.rs                            # Base-26 codec, contract parser, 128B sanitizer, import strip
│   ├── scanner.rs                           # Strip valid mbx_ prefix for fallback title & source name
│   ├── id3_service.rs                       # Strip valid mbx_ prefix in read_tags & apply_xxyy_rename
│   ├── export_service.rs                    # ExportPlanEntry, conflict scan, Overwrite/Skip/Fail execution
│   ├── export_config.rs                     # Use encode_order_code when building OrganizerTrack for RTF
│   ├── compatibility.rs                     # Validate ^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$, unique codes, <=128B
│   └── mod.rs                               # Re-export updated naming & export conflict symbols
├── ui/
│   ├── playlist_table.rs                    # Preview mbx_<code>_<suffix>.mp3 via naming service
│   ├── export_catalog_dialog.rs             # Convert tracks with mbx_<code>_<suffix>.mp3 filenames
│   ├── export_panel.rs                      # Conflict dialog state/UI + preflight + background worker
│   ├── export_dialog.rs                     # Route Export click through conflict preflight check
│   ├── app.rs                               # Render export conflict dialog in eframe update loop
│   └── mod.rs                               # Re-export conflict dialog functions for GUI tests
└── main.rs                                  # CLI export (--overwrite/--skip/prompt), check-compat, help

tests/
├── unit/
│   ├── naming_tests.rs                      # Base-26, sanitizer, 128B cap, import stripping tests
│   ├── compatibility_tests.rs               # mbx_ audit, legacy rejection, 128B length limit tests
│   ├── scanner_tests.rs                     # Re-import prefix stripping tests
│   ├── id3_tests.rs                         # Fallback title stripping & rename tests
│   └── export_service_tests.rs              # Preflight plan, conflict scan, Overwrite/Skip/Cancel tests
├── integration/
│   ├── export_integration_tests.rs          # End-to-end GUI/CLI export & conflict safety tests
│   ├── catalog_exporter_test.rs             # Catalog export filename format assertions
│   └── pdf_export_test.rs                   # PDF export filename format assertions
└── gui/
    ├── export_panel_tests.rs                # egui_kittest tests for single conflict modal (Overwrite/Skip/Cancel)
    └── playlist_tests.rs                    # Playlist table Export Filename preview assertions
```

**Structure Decision**: Preserve the single-crate layered architecture (`src/models/`, `src/services/`, `src/ui/`, `src/main.rs`) with all naming rules centralized in `src/services/naming.rs` and all export preflight/conflict rules centralized in `src/services/export_service.rs`.

## Risks and Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Existing unit/integration/GUI tests assert legacy `AAAA-song.mp3` names | High | Audit and update every test assertion to `mbx_aaaa_...` while adding comprehensive edge-case coverage for base-26, 128-byte cap, strict import stripping, and conflict resolution. |
| Case-insensitive filesystem collisions on FAT32/Windows/macOS | Medium | Compare existing `mbx_*.mp3` files and exact skip collisions case-insensitively while generating strictly lowercase ASCII output. |
| Accidental deletion of non-exported user files during Overwrite | High | Restrict Overwrite deletion strictly to files matching `is_existing_export_mp3` (`mbx_*.mp3`) inside the target directory, verified by automated tests with unrelated files (`notes.txt`, `cover.jpg`, `other.mp3`). |
| Unconfirmed overwrite in non-interactive CLI invocations | Medium | Enforce `ExportConflictPolicy::FailIfConflicts` by default; prompt once only on interactive TTY (`IsTerminal`), or require explicit `--overwrite` / `--skip` flags. |
| 1-based vs 0-based track index mismatch in `export_catalog_dialog.rs` | Medium | Derive `OrganizerTrack::formatted_filename` from the validated 4-letter order code (`xxyy_prefix`) so 1-based display numbering never shifts exported codes. |

## Complexity Tracking

No unjustified Constitution violations. Principle IX amendment is an explicit, user-approved specification requirement (FR-020).
