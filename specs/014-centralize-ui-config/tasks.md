# Tasks: Centralize UI Configuration

**Input**: Design documents from `/specs/014-centralize-ui-config/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Unit tests required for config parsing; GUI tests via `egui_kittest` for UI verification.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Single project**: `src/`, `tests/` at repository root
- Paths shown below assume single project structure per plan.md

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and dependency setup

- [ ] T001 Add `toml = "0.8"` to `Cargo.toml` dependencies section
- [ ] T002 Create `src/ui_config.toml` with all 10 TOML sections per spec requirements
- [ ] T003 [P] Run `cargo fetch` to download `toml` crate dependencies

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

⚠️ CRITICAL: No user story work can begin until this phase is complete

- [ ] T004 Create `src/ui/config.rs` with `UiConfig` struct and `load_config()` function per `contracts/api.md`
- [ ] T005 [P] Implement `From<(f32, f32)>` for `egui::Vec2` in `src/ui/config.rs`
- [ ] T006 [P] Implement `From<f32>` for `egui::Vec2` (splat) in `src/ui/config.rs`
- [ ] T007 [P] Implement `From<(f32, f32, f32, f32)>` for `egui::Margin` in `src/ui/config.rs`
- [ ] T008 [P] Implement `From<&str>` for `egui::Color32` (hex parsing) in `src/ui/config.rs`
- [ ] T009 [P] Implement `From<&str>` for `egui::FontId` (size + family) in `src/ui/config.rs`
- [ ] T010 [P] Add `UiConfig` module re-export to `src/ui/mod.rs`

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - View Consistent UI Dimensions (Priority: P1) 🎯 MVP

**Goal**: Extract hardcoded window, dialog, panel, spacing dimensions from `src/main.rs` and `src/ui/*.rs` into `src/ui_config.toml`

**Independent Test**: Open app and verify all dialogs, panels, and controls have consistent sizing matching `ui_config.toml` values

### Implementation for User Story 1

- [ ] T011 [P] [US1] Extract window sizes (630x440, min 300x300) from `src/main.rs` → `src/ui_config.toml` [data-model.md WindowConfig]
- [ ] T012 [P] [US1] Extract dialog sizes (360x320, 340x118, 360x520, 360x290) from export dialogs → `src/ui_config.toml` [data-model.md DialogConfig]
- [ ] T013 [P] [US1] Extract panel margins (6.0) from `src/ui/*.rs` → `src/ui_config.toml` [data-model.md PanelConfig]
- [ ] T014 [P] [US1] Extract spacing values (6.0, 4.0, 2.0, 8.0, 12.0, 18.0) → `src/ui_config.toml` [data-model.md SpacingConfig]
- [ ] T015 [P] [US1] Extract font size (12.5) from `src/ui/*.rs` → `src/ui_config.toml` [data-model.md FontConfig]
- [ ] T016 [P] [US1] Extract table row height (22.0) and column widths → `src/ui_config.toml` [data-model.md TableConfig]
- [ ] T017 [P] [US1] Extract logo dimensions (20x20) from `src/ui/header.rs` → `src/ui_config.toml` [data-model.md LogoConfig]
- [ ] T018 [US1] Update `src/main.rs` to use config values for window sizing [data-model.md WindowConfig fields]
- [ ] T019 [US1] Update `src/ui/app.rs` to use config for app window dimensions [data-model.md WindowConfig fields]
- [ ] T020 [US1] Update export dialogs to use config sizes [data-model.md DialogConfig fields]
- [ ] T021 [US1] Update all UI panels to use config margins [data-model.md PanelConfig fields]
- [ ] T022 [US1] Update all UI spacing to use config values [data-model.md SpacingConfig fields]

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently

---

## Phase 4: User Story 2 - Update UI Visual Style (Priority: P2)

**Goal**: Extract colors, fonts, and Unicode glyphs from `src/ui/*.rs` into centralized config

**Independent Test**: Modify `ui_config.toml` and verify UI updates with new colors, fonts, and symbols

### Implementation for User Story 2

- [ ] T023 [P] [US2] Extract theme colors (dark/light bg, panel) from `src/ui/*.rs` → `src/ui_config.toml` [data-model.md ColorConfig]
- [ ] T024 [P] [US2] Extract warning/status colors (badge, text, success, error, warning) → `src/ui_config.toml` [data-model.md ColorConfig]
- [ ] T025 [P] [US2] Extract Unicode glyphs (📁, ➕, 🗑, ⬆, ⬇, ⚙, ▶, ⏸, ⏹, ☀, 🌙) → `src/ui_config.toml` [data-model.md SymbolConfig]
- [ ] T026 [US2] Update toolbar buttons to use config symbols [data-model.md SymbolConfig fields]
- [ ] T027 [US2] Update audio bar controls to use config symbols [data-model.md SymbolConfig fields]
- [ ] T028 [US2] Update export dialogs to use config symbols [data-model.md SymbolConfig fields]
- [ ] T029 [US2] Update all UI colors to use config values [data-model.md ColorConfig fields]
- [ ] T030 [US2] Update font rendering to use config size and family [data-model.md FontConfig fields]

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently

---

## Phase 5: User Story 3 - Maintain Standalone Binary Distribution (Priority: P1)

**Goal**: Verify binary is standalone (< 20 MB) with embedded config, no runtime file dependencies

**Independent Test**: Build release binary and verify it runs without external `ui_config.toml` file

### Implementation for User Story 3

- [ ] T031 [US3] Verify `include_str!` embedding in `src/ui/config.rs` compiles config into binary [research.md decision]
- [ ] T032 [US3] Verify binary runs without `ui_config.toml` on disk at runtime
- [ ] T033 [US3] Build release binary and verify size < 20 MB [spec.md SC-004]
- [ ] T034 [US3] Run `cargo build --release` and verify single standalone executable output

**Checkpoint**: All user stories should now be independently functional

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements affecting multiple user stories

- [ ] T035 [P] Add unit tests for `UiConfig` parsing in `tests/unit/ui_config_tests.rs`
- [ ] T036 [P] Add GUI tests for UI rendering consistency via `egui_kittest`
- [ ] T037 Run full test suite: `cargo test --workspace`
- [ ] T038 Run clippy: `cargo clippy --workspace -- -D warnings`
- [ ] T039 Run formatter: `cargo fmt --all -- --check`
- [ ] T040 Execute quickstart.md validation scenarios

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
  - User stories can then proceed in parallel (if staffed)
  - Or sequentially in priority order (P1 → P2 → P3)
- **Polish (Phase 6)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 2 (P2)**: Can start after Foundational (Phase 2) - May integrate with US1 but should be independently testable
- **User Story 3 (P1)**: Can start after Foundational (Phase 2) - Independent verification task

### Within Each User Story

- Config file creation → Struct/From implementations → UI component updates
- Core implementation before integration
- Story complete before moving to next priority

### Parallel Opportunities

- All Setup tasks marked [P] can run in parallel
- All Foundational tasks marked [P] can run in parallel (within Phase 2)
- Once Foundational phase completes, all user stories can start in parallel (if team capacity allows)
- Models within a story marked [P] can run in parallel
- Different user stories can be worked on in parallel by different team members

---

## Parallel Example: User Story 1

```bash
# Launch all dimension extraction tasks together:
Task: T011 - Extract window sizes from src/main.rs → ui_config.toml
Task: T012 - Extract dialog sizes from export dialogs → ui_config.toml
Task: T013 - Extract panel margins → ui_config.toml
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: Test User Story 1 independently
5. Deploy/demo if ready

### Incremental Delivery

1. Complete Setup + Foundational → Foundation ready
2. Add User Story 1 → Test independently → Deploy/Demo (MVP!)
3. Add User Story 2 → Test independently → Deploy/Demo
4. Add User Story 3 → Test independently → Deploy/Demo
5. Each story adds value without breaking previous stories

### Parallel Team Strategy

With multiple developers:

1. Team completes Setup + Foundational together
2. Once Foundational is done:
   - Developer A: User Story 1
   - Developer B: User Story 2
   - Developer C: User Story 3
3. Stories complete and integrate independently

---
