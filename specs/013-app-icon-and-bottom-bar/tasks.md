---
description: "Task list for Feature 013: Application Icon and Bottom Action Bar"
---

# Tasks: Application Icon and Bottom Action Bar

**Input**: Design documents from `/specs/013-app-icon-and-bottom-bar/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Not included (not requested in feature specification)

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- Single project: `src/`, `tests/` at repository root
- Paths reflect actual project structure

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and Windows build configuration

- [x] T001 [P] Add `winresource = "0.1"` to `[build-dependencies]` section in Cargo.toml (Windows-only build dependency)
- [x] T002 Create build.rs at repository root with Windows ICO embedding via winresource crate (conditional compilation for target_os = "windows")

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core icon loading infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T003 Create `load_app_icon() -> Arc<egui::IconData>` function in src/ui/app.rs using `include_bytes!("../../assets/img/logo/png/logo_mbo_256.png")` and image crate PNG decoding per data-model.md function signature

**Checkpoint**: Icon loading function ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Application Identity and Branding (Priority: P1) 🎯 MVP

**Goal**: Application shows its logo icon in the operating system window title bar and taskbar on all platforms (Linux, Windows, macOS). Users can identify the MusicBox Organizer application among other open windows by its icon.

**Independent Test**: Launch the application on Linux, Windows, and macOS. The window title bar and taskbar entry show the MusicBox logo icon. Open Export dialog and verify secondary viewport also shows the icon.

### Implementation for User Story 1

- [x] T004 [P] [US1] Apply icon to main window ViewportBuilder in src/main.rs by calling `load_app_icon()` and passing result to `ViewportBuilder::with_icon()` before `eframe::run_native` per contracts/icon-and-bottom-bar-contract.md Section 2.1
- [x] T005 [US1] Verify icon propagates to secondary OS dialog viewports (rfd file dialogs, export dialogs) using Arc sharing per contracts/icon-and-bottom-bar-contract.md Section 2.2

**Checkpoint**: At this point, User Story 1 should be fully functional - application icon appears in all window decorations

---

## Phase 4: User Story 2 - Streamlined Toolbar (Priority: P2)

**Goal**: The toolbar contains only the most frequently used actions. The Export Catalog button is moved from the toolbar to the bottom bar to reduce clutter.

**Independent Test**: Open the application. The toolbar second row does not contain an Export Catalog button.

### Implementation for User Story 2

- [x] T006 [US2] Remove "Export Catalog..." button from toolbar second row in src/ui/toolbar.rs per contracts/icon-and-bottom-bar-contract.md Section 4.1 (preserve toolbar first row buttons: Add Files, Clear Playlist)

**Checkpoint**: At this point, User Story 2 should be complete - toolbar no longer contains Export Catalog action

---

## Phase 5: User Story 3 - Unified Export Actions in Bottom Bar (Priority: P1) 🎯 MVP

**Goal**: Export actions are consolidated in a dedicated bottom action bar with two clearly labeled buttons: Export Files and Export Catalog. The device count status text is removed.

**Independent Test**: Open the application. The bottom bar shows two export buttons on the left (Export Files with icon, Export Catalog with icon) and credit text "Made by ijash. Github: musicbox" on the right. Device count status text does not appear.

### Implementation for User Story 3

- [x] T007 [P] [US3] Remove device count status label "Found N removable device(s)" from bottom-left area of main window
- [x] T008 [US3] Add unified bottom action bar in src/ui/export_panel.rs or src/ui/app.rs using `egui::TopBottomPanel::bottom` with horizontal layout per contracts/icon-and-bottom-bar-contract.md Section 3.1 (left section: Export Files button with 🗂 icon + Export Catalog button with 📄 icon, right section: credit text right-aligned)
- [x] T009 [US3] Wire Export Files button click handler to set `show_export_dialog = true` and Export Catalog button click handler to set `show_catalog_export_dialog = true` per contracts/icon-and-bottom-bar-contract.md Section 3.2
- [x] T010 [US3] Update GUI tests in tests/gui/export_panel_tests.rs to verify Export Files button and Export Catalog button exist in bottom bar and toolbar no longer contains Export Catalog button

**Checkpoint**: At this point, User Story 3 should be fully functional - bottom bar consolidates export actions with clear button labels

---

## Phase 6: Release Packaging & Cross-Platform Integration

**Purpose**: Package application icon for Linux and macOS release distributions

- [x] T011 [P] Update .github/workflows/release.yml Linux packaging step to include logo_mbo_256.png in share/icons/musicbox-organizer.png and create .desktop file in share/applications/musicbox-organizer.desktop per contracts/icon-and-bottom-bar-contract.md Section 6.1
- [x] T012 [P] Update .github/workflows/release.yml macOS packaging step to create MusicBoxOrganizer.app bundle with Contents/MacOS/musicbox-organizer executable, Contents/Resources/AppIcon.icns icon (converted from PNG), and Contents/Info.plist metadata per contracts/icon-and-bottom-bar-contract.md Section 6.2

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Final verification and documentation updates

- [x] T013 Run quickstart.md verification workflow to confirm icon appears in window decorations on all platforms and bottom bar buttons function correctly
- [x] T014 Rebuild binary with `cargo build --release` and `cargo build` to verify application is ready for immediate execution and testing per .specify/memory/constitution.md Principle VII

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3, 4, 5)**: All depend on Foundational phase completion
  - User Story 1 (P1) can proceed after Foundational
  - User Story 2 (P2) can proceed after Foundational
  - User Story 3 (P1) can proceed after Foundational
  - Stories 1, 2, and 3 can proceed in parallel (different files)
- **Release Packaging (Phase 6)**: Can proceed in parallel with user stories (different files: .github/workflows/release.yml)
- **Polish (Phase 7)**: Depends on all user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 2 (P2)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 3 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories

### Within Each User Story

- User Story 1: T004 and T005 are sequential (verify after apply)
- User Story 2: Single task (T006)
- User Story 3: T007 is independent, T008-T009 are sequential (wire handlers after creating UI), T010 runs after T008-T009 complete

### Parallel Opportunities

- Phase 1: T001 and T002 can run in parallel (different files: Cargo.toml and build.rs)
- Phase 2: Single foundational task (T003)
- User Stories: Once Foundational completes, User Story 1, User Story 2, and User Story 3 can all start in parallel (different files: main.rs, toolbar.rs, export_panel.rs)
- Phase 6: T011 and T012 can run in parallel (different workflow steps for Linux and macOS)

---

## Parallel Example: All User Stories After Foundational

```bash
# After Phase 2 completes, launch all user stories in parallel:

# User Story 1 (src/main.rs):
Task: "Apply icon to main window ViewportBuilder in src/main.rs"
Task: "Verify icon propagates to secondary OS dialog viewports"

# User Story 2 (src/ui/toolbar.rs):
Task: "Remove Export Catalog button from toolbar second row"

# User Story 3 (src/ui/export_panel.rs or src/ui/app.rs):
Task: "Remove device count status label"
Task: "Add unified bottom action bar with Export Files + Export Catalog buttons"
Task: "Wire Export Files and Export Catalog button click handlers"
Task: "Update GUI tests for bottom bar buttons"

# Release Packaging (.github/workflows/release.yml):
Task: "Update Linux packaging step for .desktop and PNG icon"
Task: "Update macOS packaging step for .app bundle with ICNS icon"
```

---

## Implementation Strategy

### MVP First (User Stories 1 and 3 Only)

Both User Story 1 and User Story 3 are Priority P1 and form the MVP:

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1 (application icon branding)
4. Complete Phase 5: User Story 3 (unified bottom bar)
5. **STOP and VALIDATE**: Test icon display and bottom bar functionality independently
6. Deploy/demo if ready

### Incremental Delivery

1. Complete Setup + Foundational → Foundation ready
2. Add User Story 1 → Test independently → Deploy/Demo (Icon branding working!)
3. Add User Story 3 → Test independently → Deploy/Demo (Unified bottom bar working!)
4. Add User Story 2 → Test independently → Deploy/Demo (Toolbar cleanup complete!)
5. Add Release Packaging → Test on Linux/macOS → Deploy/Demo (All platforms packaged!)
6. Each story adds value without breaking previous stories

### Parallel Team Strategy

With multiple developers:

1. Team completes Setup + Foundational together
2. Once Foundational is done:
   - Developer A: User Story 1 (main.rs, icon propagation)
   - Developer B: User Story 2 (toolbar.rs cleanup)
   - Developer C: User Story 3 (export_panel.rs bottom bar)
   - Developer D: Release Packaging (release.yml workflow)
3. Stories complete and integrate independently

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Commit after each task or logical group per .specify/memory/constitution.md Principle VI
- Stop at any checkpoint to validate story independently
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence
- Icon files (`logo_mbo_256.png`, `favicon.ico`) already exist in assets/ directory
- `image` crate with `png` feature already included as dependency from Feature 011
- Windows build.rs only runs on `target_os = "windows"` (zero overhead on Linux/macOS)
- Bottom bar uses existing egui layout patterns (no new state required)
