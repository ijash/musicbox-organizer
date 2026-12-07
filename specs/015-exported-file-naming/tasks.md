---

description: "Task list for Exported MP3 File Naming Contract (015-exported-file-naming)"
---

# Tasks: Exported MP3 File Naming Contract

**Input**: Design documents from `/specs/015-exported-file-naming/`

**Prerequisites**: `plan.md` (required), `spec.md` (required), `research.md`, `data-model.md`, `contracts/naming-and-export-contract.md`, `quickstart.md`

**Tests**: Required per Constitution Principle V (unit, integration, and headless `egui_kittest` GUI tests).

**Organization**: Tasks are grouped by user story so each story can be implemented and verified independently.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story label (`[US1]`, `[US2]`, `[US3]`, `[US4]`)
- Exact repository-relative file paths are included in every task

## Phase 1: Setup & Constitution Alignment

**Purpose**: Amend Constitution Principle IX and verify clean test baseline on `feat/015-exported-file-naming`

- [x] T001 Amend Principle IX to the `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` contract and bump version to `2.0.0` in `.specify/memory/constitution.md`
- [x] T002 [P] Update `DeviceProfile.max_path` and `DeviceProfile.max_tracks` per `data-model.md` (`DeviceProfile.max_path`, `DeviceProfile.max_tracks`) in `src/models/compatibility.rs`

---

## Phase 2: Foundational Core Naming Engine

**Purpose**: Implement the canonical `mbx_<code>_<suffix>.mp3` grammar, base-26 codec, sanitizer, and strict parser in `src/services/naming.rs`

**CRITICAL**: All user stories depend on this phase.

- [x] T003 Define `EXPORT_PREFIX`, `CODE_WIDTH`, `MAX_TRACKS`, `MAX_FILENAME_BYTES`, `MAX_SUFFIX_BYTES` and implement `encode_order_code`, `decode_order_code`, `parse_export_filename`, `is_valid_export_filename`, `is_existing_export_mp3`, `strip_export_prefix`, `normalize_import_stem`, and `sanitize_suffix` per `data-model.md` (`Naming Contract Constants`, `ParsedExportFilename.code`, `ParsedExportFilename.suffix`) and `contracts/naming-and-export-contract.md` in `src/services/naming.rs`
- [x] T004 Update `format_export_filename` and `format_export_filename_from_title` to emit `mbx_<code>_<suffix>.mp3` capped at 128 bytes and update internal unit tests in `src/services/naming.rs`
- [x] T005 Re-export updated naming functions and constants from `src/services/mod.rs`

**Checkpoint**: Core naming codec, parser, and sanitizer compile and pass unit tests.

---

## Phase 3: User Story 1 - Export MP3 Files With Standardized Orderable Names (Priority: P1) MVP

**Goal**: Generate deterministic, 128-byte-capped `mbx_<code>_<suffix>.mp3` filenames across playlist state, table preview, and file export.

**Independent Test**: Run `cargo test --lib naming` and `cargo test --test unit_tests naming_tests` and verify indices `0..=456_975`, Unicode/punctuation/hyphen/empty/long titles, duplicate titles, and out-of-bounds rejection.

### Tests for User Story 1

- [x] T006 [P] [US1] Write comprehensive unit tests for base-26 sequence (`aaaa`..`zzzz`), 456,976 limit, `_`-only sanitization, 128-byte cap with trailing-`_` trim, duplicate title distinction, and out-of-range errors in `tests/unit/naming_tests.rs`

### Implementation for User Story 1

- [x] T007 [P] [US1] Update `SessionState::recalculate_indices` to encode 4-letter base-26 order codes via `naming::encode_order_code` in `src/models/session_state.rs`
- [x] T008 [P] [US1] Update `OrganizerTrack::formatted_filename` to format `mbx_<code>_<suffix>.mp3` using the validated order code and sanitized title/filename in `src/models/track_metadata.rs`
- [x] T009 [US1] Update `playlist_table::get_export_filename` to compute `mbx_<code>_<suffix>.mp3` preview filenames from `naming::format_export_filename_from_title` in `src/ui/playlist_table.rs`
- [x] T010 [US1] Update `ExportService::export` filename resolution to validate and use pre-formatted `mbx_` contract filenames in `src/services/export_service.rs`
- [x] T011 [P] [US1] Update `tests/unit/undo_tests.rs` and `tests/gui/playlist_tests.rs` assertions for new `mbx_` preview and order codes

**Checkpoint**: User Story 1 works independently; all playlist previews and exports emit exact `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` names within 128 bytes.

---

## Phase 4: User Story 2 - Safe Export Conflict Resolution for Existing Exported Files (Priority: P1)

**Goal**: Pre-compute all destination filenames before copying, scan destination for existing `mbx_*.mp3` files, and present one single export-level notice (`Overwrite`, `Skip`, `Cancel`) in GUI and CLI without modifying files before confirmation.

**Independent Test**: Run `cargo test --test unit_tests export_service_tests`, `cargo test --test integration_tests export_integration_tests`, and `cargo test --test gui_tests export_panel_tests` covering preflight validation, `Overwrite` (removes only `mbx_*.mp3`, preserves unrelated files), `Skip` (skips exact existing filenames), `Cancel` (0 changes), source-directory overlap guard, and Reformat bypass.

### Tests for User Story 2

- [x] T012 [P] [US2] Write unit tests for `build_export_plan`, `scan_export_conflicts`, `ExportConflictPolicy::FailIfConflicts`, `Overwrite` (unrelated files preserved), `Skip` (existing files skipped, new copied), and source-overlap guard in `tests/unit/export_service_tests.rs`
- [x] T013 [P] [US2] Write headless `egui_kittest` GUI tests verifying one single conflict modal with `Overwrite`, `Skip`, and `Cancel` buttons, zero changes before confirmation, and Reformat precedence in `tests/gui/export_panel_tests.rs`

### Implementation for User Story 2

- [x] T014 [US2] Implement `ExportPlanEntry`, `ExportConflictScan`, `ExportConflictPolicy`, `ExportExecutionReport`, `build_export_plan`, `scan_export_conflicts`, and `execute_export_plan` per `data-model.md` (`ExportPlanEntry.index`, `ExportPlanEntry.source_path`, `ExportPlanEntry.destination_filename`, `ExportConflictScan.existing_mbx_files`, `ExportConflictScan.exact_collisions`, `ExportConflictPolicy`, `ExportExecutionReport.files_written`, `ExportExecutionReport.files_skipped`, `ExportExecutionReport.total_bytes`) in `src/services/export_service.rs` and re-export in `src/services/mod.rs`
- [x] T015 [US2] Extend `ExportPanelState` per `data-model.md` (`ExportPanelState.show_conflict_dialog`, `ExportPanelState.pending_conflict_target`, `ExportPanelState.pending_conflict_mode`, `ExportPanelState.pending_conflict_files`, `ExportPanelState.pending_export_plan`) and add preflight check, conflict modal (`render_export_conflict_dialog`, `render_export_conflict_contents`), and policy-aware background worker execution in `src/ui/export_panel.rs`
- [x] T016 [US2] Route GUI `Export` button clicks in Directory and non-reformat Removable Drive modes through `prepare_export_or_prompt_conflict` in `src/ui/export_dialog.rs`
- [x] T017 [US2] Wire `render_export_conflict_dialog` into `MusicBoxApp::update` in `src/ui/app.rs` and re-export conflict dialog helpers in `src/ui/mod.rs`
- [x] T018 [US2] Update `ExportProgressMessage` status reporting for skipped file counts when `Skip` policy runs in `src/ui/mod.rs` and `src/ui/app.rs`
- [x] T019 [US2] Update integration tests for Directory, Removable Drive, and conflict safety flows in `tests/integration/export_integration_tests.rs`

**Checkpoint**: User Story 2 works independently; GUI and service layer enforce preflight manifest validation and single export-level conflict confirmation.

---

## Phase 5: User Story 3 - Clean Re-Import of Previously Exported MP3 Files (Priority: P2)

**Goal**: Detect exact contract filenames on import, strip exactly one leading `mbx_<code>_` prefix for logical source name and fallback title without touching disk files, and reject non-contract `mbx_*` filenames from stripping.

**Independent Test**: Run `cargo test --test unit_tests scanner_tests` and `cargo test --test unit_tests id3_tests` with valid contract files (`mbx_aaab_my_song.mp3`, `mbx_aaaa_mbx_aaab_nested.mp3`) and invalid `mbx_` variants (`mbx_1234_bad.mp3`, `mbx_AAAA_upper.mp3`, `mbx_aaaa_my-song.mp3`, `mbx_aaaa_.mp3`).

### Tests for User Story 3

- [x] T020 [P] [US3] Add unit tests for strict import prefix stripping, non-contract rejection, single-prefix stripping on nested names, and unchanged source files on disk in `tests/unit/scanner_tests.rs`
- [x] T021 [P] [US3] Update and add unit tests for ID3 fallback title prefix stripping and `apply_xxyy_rename` contract output in `tests/unit/id3_tests.rs`

### Implementation for User Story 3

- [x] T022 [P] [US3] Update `OrganizerTrack::new` to strip one valid `mbx_<code>_` prefix when setting `original_filename` while keeping `file_path` untouched in `src/models/track_metadata.rs`
- [x] T023 [US3] Update `DirectoryScanner::scan_directory` to encode base-26 codes and derive fallback title via `naming::normalize_import_stem` in `src/services/scanner.rs`
- [x] T024 [US3] Update `Id3Service::read_tags` fallback title derivation and `Id3Service::apply_xxyy_rename` prefix stripping/formatting to use the strict `mbx_` contract in `src/services/id3_service.rs`

**Checkpoint**: User Story 3 works independently; re-importing valid exported files never stacks prefixes and never strips non-contract `mbx_*` names.

---

## Phase 6: User Story 4 - Unified Contract Across Catalog, CLI, and Compatibility Audit (Priority: P2)

**Goal**: Align printable catalog exporters (PDF/TXT/RTF), CLI `musicbox export` (with single prompt and `--overwrite`/`--skip` flags), CLI `musicbox check-compat`, and `CompatibilityService` to the `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$` contract.

**Independent Test**: Run `cargo test --test unit_tests compatibility_tests`, `cargo test --test integration_tests catalog_exporter_test`, `cargo test --test integration_tests pdf_export_test`, and `cargo test --test integration_tests export_integration_tests` to verify catalog output, CLI conflict flags/abort behavior, and `check-compat` pass/fail audit rules.

### Tests for User Story 4

- [x] T025 [P] [US4] Update `tests/unit/compatibility_tests.rs` to verify `mbx_` contract validation, duplicate code detection, 128-byte cap violation, and legacy `AAAA-song.mp3` rejection
- [x] T026 [P] [US4] Update catalog export filename assertions in `tests/integration/catalog_exporter_test.rs`, `tests/integration/pdf_export_test.rs`, and `src/services/rtf_exporter.rs`
- [x] T027 [P] [US4] Add CLI integration tests for `musicbox export` (`--overwrite`, `--skip`, conflicting flags error, non-interactive conflict abort) and `musicbox check-compat` in `tests/integration/export_integration_tests.rs`

### Implementation for User Story 4

- [x] T028 [P] [US4] Update `CompatibilityService::validate_filenames` and `validate_directory` to validate `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`, unique 4-letter codes, ASCII byte sort, and `<= 128` byte length in `src/services/compatibility.rs`
- [x] T029 [P] [US4] Update `ExportConfigService::export_playlist` to assign valid base-26 codes via `naming::encode_order_code` in `src/services/export_config.rs`
- [x] T030 [P] [US4] Update `convert_project_tracks` to build `OrganizerTrack` entries with base-26 codes and `mbx_` contract filenames in `src/ui/export_catalog_dialog.rs`
- [x] T031 [US4] Update CLI `musicbox export` (pre-computed plan, `--overwrite`/`--skip` flags, single interactive TTY prompt, safe non-interactive abort), `export-pdf`/`export-catalog`, `check-compat`, and help text in `src/main.rs`
- [x] T032 [P] [US4] Update any remaining `tests/gui/` assertions referencing legacy `AAAA-` export filenames in `tests/gui/audio_dsp_tests.rs`, `tests/gui/export_catalog_dialog_test.rs`, and `tests/gui/theme_tests.rs`

**Checkpoint**: All four user stories pass independently and consistently across GUI, CLI, catalog exporters, and compatibility audit.

---

## Phase 7: Polish, Documentation, Full Verification, and Rebuild

**Purpose**: Update roadmap/README docs, pass all lint/format/test gates, rebuild debug and release binaries, and verify release size `< 20 MB`

- [x] T033 [P] Check off the file naming roadmap item in `.specify/memory/roadmap.md`
- [x] T034 [P] Update user-facing exported filename examples and CLI flags in `README.md` (ASD-STE100)
- [x] T035 Run full test suite (`cargo test`), clippy (`cargo clippy --all-targets -- -D warnings`), and format check (`cargo fmt --all -- --check`)
- [x] T036 Rebuild debug and release binaries (`cargo build` and `cargo build --release`) and confirm `target/release/musicbox` is `< 20 MB`
- [x] T037 Run end-to-end validation steps from `specs/015-exported-file-naming/quickstart.md` and prepare atomic Conventional Commits on `feat/015-exported-file-naming`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: Starts immediately.
- **Phase 2 (Foundational)**: Depends on Phase 1; blocks Phases 3, 4, 5, and 6.
- **Phase 3 (US1 - MVP)**: Depends on Phase 2.
- **Phase 4 (US2)**: Depends on Phase 2 and US1 (`build_export_plan` uses `naming`).
- **Phase 5 (US3)**: Depends on Phase 2; independent of Phase 4.
- **Phase 6 (US4)**: Depends on Phase 2 and Phase 4 (CLI export uses `export_service` conflict flow).
- **Phase 7 (Polish)**: Depends on Phases 3, 4, 5, and 6.

### Parallel Opportunities

- Within Phase 1: T001 and T002 can run in parallel.
- Within Phase 3 (US1): T006, T007, T008 can run in parallel.
- Within Phase 4 (US2): T012 and T013 can run in parallel.
- Within Phase 5 (US3): T020, T021, T022 can run in parallel.
- Within Phase 6 (US4): T025, T026, T027, T028, T029, T030 can run in parallel before T031.
- Within Phase 7: T033 and T034 can run in parallel.

## Implementation Strategy

### MVP First (User Story 1 + User Story 2)

1. Complete Phase 1 (Constitution IX + `DeviceProfile`) and Phase 2 (Core `naming.rs`).
2. Complete Phase 3 (US1: standardized `mbx_<code>_<suffix>.mp3` export naming) and validate.
3. Complete Phase 4 (US2: preflight manifest + single export-level conflict safety) and validate.
4. Complete Phase 5 (US3: clean re-import) and Phase 6 (US4: catalogs, CLI, `check-compat`).
5. Complete Phase 7 (docs, `cargo test`, `clippy`, `fmt`, `cargo build --release`, `< 20 MB` check).
