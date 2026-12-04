# Tasks: Custom Export Location & Dedicated Export Dialog

**Input**: Design documents from `/specs/012-custom-export-location/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/export-dialog-ui.md`, `quickstart.md`

**Organization**: Ordered across models, services, CLI, UI, unit tests, integration tests, and `egui_kittest` GUI tests, with `[US#]` tags mapping every task to its user story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: User story label (`US1`, `US2`, `US3`)
- Exact file paths are included in every task description.

---

## Phase 1: Setup (Shared Infrastructure)

- [x] T001 Verify clean baseline build and test suite with `cargo test` in `Cargo.toml`

---

## Phase 2: Models (`src/models/`)

- [x] T002 [P] [US1] Add `ExportTargetMode` (`RemovableDrive`, `Directory`), `ExportJob.target_mode` (`#[serde(default)]`), and `ExportJob::new_directory` enforcing `reformat_enabled = false` in `src/models/export_job.rs` (cite: `data-model.md: ExportTargetMode`, `data-model.md: ExportJob.target_mode`)
- [x] T003 [P] [US3] Add `default_export_directory_string()` (`{$USER_HOME}/Downloads/musicbox_export` via `HOME`/`USERPROFILE` with `current_dir` fallback) and `export_mode`, `export_device_subpath`, `export_directory_path` fields with normalization/fallbacks in `src/models/preferences.rs` (cite: `data-model.md: UserPreferences.export_mode`, `data-model.md: UserPreferences.export_device_subpath`, `data-model.md: UserPreferences.export_directory_path`)

---

## Phase 3: Services (`src/services/`)

- [x] T004 [US1] Add `PathValidationStatus` and `validate_export_destination(dest_path, tracks, mode)` (write-permission probe on nearest existing ancestor with immediate cleanup, system-root guard, source-directory overlap guard, `..` path traversal guard for removable subpath) in `src/services/export_service.rs` (cite: `data-model.md: PathValidationStatus`)
- [x] T005 [US1] Decouple `ExportService::export` from `check_removable`/`is_sufficient_space` in `Directory` mode, forbid `reformat_enabled == true` in `Directory` mode, and enforce `validate_export_destination` pre-export in `src/services/export_service.rs` (cite: `data-model.md: ExportJob.target_mode`)

---

## Phase 4: CLI (`src/main.rs`)

- [x] T006 [US1] Add `--directory <PATH>` (alias `--output-dir <PATH>`) support to CLI `export` subcommand in `src/main.rs`, exporting via copy-only `ExportJob::new_directory`, enforcing `validate_export_destination`, disallowing reformat flags, and updating `help` usage text

---

## Phase 5: UI (`src/ui/`)

- [x] T007 [US1] Add `ExportPanelState.is_open`, `ExportPanelState.export_mode`, `ExportPanelState.directory_path`, `ExportPanelState.path_validation_error`, standardize `ExportPanelState::default().subpath` to `"/music"`, and collapse `render_export_panel` into a single `Export` trigger button (plus active export progress bar) in `src/ui/export_panel.rs` (cite: `data-model.md: ExportPanelState.is_open`, `data-model.md: ExportPanelState.export_mode`, `data-model.md: ExportPanelState.directory_path`, `data-model.md: ExportPanelState.path_validation_error`, `data-model.md: ExportPanelState.subpath`)
- [x] T008 [US1] Implement dedicated OS viewport `render_export_dialog_window` (`export_dialog_viewport`) and `render_export_dialog_contents` with `Export to` selector and `Directory` mode (manual `path` TextEdit + live validation + native `rfd::FileDialog::pick_folder()` `Browse` + `Export` button) in `src/ui/export_dialog.rs` (cite: `contracts/export-dialog-ui.md`)
- [x] T009 [US2] Implement `Removable Drive` mode UI in `render_export_dialog_contents` (`Found N removable drive(s)`, `Device` ComboBox, `Rescan Devices`, manual `path` TextEdit blocking `..` traversal + `Browse` anchored at mount point, `Reformat Media` checkbox + erasure warning) and strip leading `/` or `\` from `subpath` before `mount_point.join(...)` in `src/ui/export_dialog.rs` and `src/ui/export_panel.rs` (cite: `data-model.md: ExportPanelState.subpath`, `contracts/export-dialog-ui.md`)
- [x] T010 [US2] Implement mount-point containment check in `Removable Drive` `Browse` handler so picking a directory outside the selected drive's mount path shows an inline red error and reverts `subpath` to the previous valid relative subpath (default `/music`) in `src/ui/export_dialog.rs` (cite: `data-model.md: ExportPanelState.subpath`, `data-model.md: ExportPanelState.path_validation_error`)
- [x] T011 [US1] Wire `start_directory_export` and `Removable Drive` confirmation/export dispatch in `src/ui/export_panel.rs`, and wire `render_export_dialog_window` + `UserPreferences` load/save in `src/ui/app.rs`

---

## Phase 6: Unit Tests (`tests/unit/`)

- [x] T012 [P] [US3] Add unit tests for `UserPreferences` export mode/path serialization and `/music` + `Downloads/musicbox_export` fallbacks in `tests/unit/preferences_tests.rs`
- [x] T013 [P] [US2] Add unit tests for `validate_export_destination` (unwritable path, system root, source overlap, `..` traversal in removable subpath, non-existent child of writable parent) in `tests/unit/export_service_tests.rs`

---

## Phase 7: Integration Tests (`tests/integration/`)

- [x] T014 [P] [US1] Add integration test `test_directory_mode_export_copies_without_device` (verifying `XXYY-*.mp3` copy semantics and untouched source files) and CLI `export --directory <PATH>` / `--output-dir <PATH>` copy-only integration test in `tests/integration/export_integration_tests.rs`
- [x] T015 [P] [US3] Add integration test for source-overlap, permission-denied, `Directory`-mode reformat rejection, and CLI reformat-flag rejection with `--directory`/`--output-dir` in `tests/integration/export_integration_tests.rs`

---

## Phase 8: Headless GUI Tests (`tests/gui/`)

- [x] T016 [US1] Update/add `egui_kittest` tests for collapsed `Export` button in main window and `Directory` mode hiding `Device`, `Rescan Devices`, and `Reformat Media` in `tests/gui/export_panel_tests.rs`
- [x] T017 [US2] Update/add `egui_kittest` tests for `Removable Drive` mode controls (`Found N removable drive(s)`, `Device`, `Rescan Devices`, `Reformat Media` warning + two-step confirmation, outside-mount fallback) in `tests/gui/export_panel_tests.rs`
- [x] T018 [US3] Add `egui_kittest` test verifying live `path_validation_error` inline red warning disables `Export` button for invalid/`..` traversal/unwritable paths in `tests/gui/export_panel_tests.rs`

---

## Phase 9: Polish & Verification

- [x] T019 Run `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt -- --check`, and `cargo build --release` verifying binary size `< 20 MB`

---

## Dependencies & Execution Order

- **Phase 1 (Setup)** → **Phase 2 (Models: T002, T003 parallel)** → **Phase 3 (Services: T004 → T005)** → **Phase 4 (CLI: T006)** & **Phase 5 (UI: T007 → T008 → T009 → T010 → T011)** → **Phases 6–8 (Unit, Integration, GUI tests)** → **Phase 9 (Polish)**.
- **MVP Scope**: `T001`–`T008`, `T011`, `T014`, `T016`.
