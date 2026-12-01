# Bug Assessment: Remove Unusable Eject Button and Related Code

- **Slug**: eject
- **Created**: 2026-12-01
- **Source**: pasted text + `.specify/memory/roadmap.md`
- **Verdict**: valid
- **Severity**: medium

## Report (verbatim or summarized)

> remove eject button. check roadmap.md. and follow constitution. create new branch for this. slug=eject

From `.specify/memory/roadmap.md`:
> - remove eject button and all codes related to it. because it unusable.

## Symptom

The `⏏ Eject` button in the Export panel and its underlying eject/unmount code paths across UI, CLI, services, and platform implementations are non-functional across all supported platforms:
- On Windows and macOS, `eject_device` always returns an unsupported error (`"Safe eject is not yet supported on Windows"` / `"Safe eject is not yet supported on macOS"`).
- On Linux, `LinuxDeviceManager::eject_device` invokes a non-existent `udisks2` CLI binary and in its fallback constructs `Command::new("eject").arg(device_id)` without calling `.output()` or `.spawn()`, silently doing nothing while returning `Ok(())`.

Expected behavior per `roadmap.md`: remove the `⏏ Eject` button and all eject-related code from the application.

## Reproduction

1. Open the app and select a removable device in the Export to Removable Media panel.
2. Click `⏏ Eject` in `src/ui/export_panel.rs`.
3. On Windows/macOS, status bar shows `"Ejection failed: Safe eject is not yet supported on <OS>"`. On Linux, no device unmount/eject actually occurs (`udisks2` binary missing; `eject` `Command` never spawned).

## Suspected Code Paths

- `src/ui/export_panel.rs:95-101` — renders `⏏ Eject` button and calls `eject_device(app)`
- `src/ui/export_panel.rs:365-377` — `eject_device(app)` helper calling `mgr.eject_device(id)`
- `src/ui/export_dialog.rs:150-156` — `ExportDialog::eject_selected(&self, export_service)`
- `src/main.rs:418-426` — interactive CLI prompt `"Eject device safely? [Y/n]: "` calling `dialog.eject_selected(&service)`
- `src/services/export_service.rs:124-127` — `ExportService::eject(&self, device_id)`
- `src/services/device_manager.rs:28-29` — `DeviceManager::eject_device(&self, device_id)` trait method
- `src/platform/linux.rs:206-221` — `LinuxDeviceManager::eject_device`
- `src/platform/macos.rs:51-53` & `61-75` — `MacOSDeviceManager::eject_device` and `test_macos_format_and_eject_unsupported`
- `src/platform/windows.rs:129-131` & `139-153` — `WindowsDeviceManager::eject_device` and `test_windows_unsupported_format_and_eject_errors`
- `tests/unit/device_tests.rs:72-114` — `test_windows_unsupported_format_and_eject_errors` and `test_macos_unsupported_format_and_eject_errors` (format assertions remain; eject assertions to be removed/renamed)
- `tests/unit/export_service_tests.rs` & `tests/integration/export_integration_tests.rs` — mock `DeviceManager::eject_device` implementations

## Root Cause Hypothesis

Eject support was stubbed on Windows/macOS and brokenly implemented on Linux (`udisks2` instead of `udisksctl`, unspawned `Command::new("eject")`), leaving an unusable UI control and dead/misleading code across the trait, service, CLI, and platform layers. Confidence: high.

## Proposed Remediation

**Preferred**: Remove the `⏏ Eject` button from `src/ui/export_panel.rs` (and `eject_device`), remove the CLI eject prompt in `src/main.rs`, remove `ExportDialog::eject_selected` and `ExportService::eject`, remove `DeviceManager::eject_device` from the trait and all platform/test mock implementations (`linux.rs`, `macos.rs`, `windows.rs`, `tests/unit/export_service_tests.rs`, `tests/integration/export_integration_tests.rs`), and update the unit tests in `macos.rs`, `windows.rs`, and `tests/unit/device_tests.rs` to test only `format_device` unsupported errors. Add/update an `egui_kittest` assertion in `tests/gui/export_panel_tests.rs` verifying `⏏ Eject` is not rendered.

**Alternatives**:
- Hide only the UI button while keeping `DeviceManager::eject_device` — rejected because `roadmap.md` explicitly requests removing the eject button and all code related to it, and keeping dead trait/service methods violates Constitution VIII (DRY & KISS).

**Files likely to change**:
- `src/ui/export_panel.rs`
- `src/ui/export_dialog.rs`
- `src/main.rs`
- `src/services/export_service.rs`
- `src/services/device_manager.rs`
- `src/platform/linux.rs`
- `src/platform/macos.rs`
- `src/platform/windows.rs`
- `tests/unit/device_tests.rs`
- `tests/unit/export_service_tests.rs`
- `tests/integration/export_integration_tests.rs`
- `tests/gui/export_panel_tests.rs`

**Tests to add or update**:
- Update `test_windows_unsupported_format_and_eject_errors` / `test_macos_unsupported_format_and_eject_errors` in `tests/unit/device_tests.rs` and `src/platform/{windows,macos}.rs` to remove `eject_device` checks (keep `format_device` checks).
- Remove `fn eject_device` from `MockDeviceManager` (`tests/unit/export_service_tests.rs`) and `TestDeviceManager` (`tests/integration/export_integration_tests.rs`).
- Add `egui_kittest` check in `tests/gui/export_panel_tests.rs` confirming no `⏏ Eject` button appears in the Export panel.

## Risks & Considerations

- Low risk: `eject_device` was non-functional on all 3 platforms; no working user workflow depends on it.
- Ensure `cargo test` (including `egui_kittest`) and `cargo build --release` succeed after removal per Constitution V & VII.
- Note: `.specify/memory/roadmap.md` has pre-existing uncommitted user changes in the working tree; do not revert or alter them unless instructed.

## Open Questions

- None.
