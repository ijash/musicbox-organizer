# Bug Fix: Remove Unusable Eject Button and Related Code

- **Slug**: eject
- **Fixed**: 2026-12-01
- **Assessment**: ./assessment.md
- **Status**: applied

## Summary

Removed the `⏏ Eject` button from the Export panel UI, removed the CLI eject prompt, and removed `eject_selected`, `ExportService::eject`, `DeviceManager::eject_device`, and all platform/mock implementations and unit test assertions for ejecting devices. Added a GUI test assertion verifying the `⏏ Eject` button is not rendered.

## Changes

| File | Change | Notes |
|------|--------|-------|
| `src/ui/export_panel.rs` | modified | Removed `⏏ Eject` button and `eject_device` helper |
| `src/ui/export_dialog.rs` | modified | Removed `ExportDialog::eject_selected` |
| `src/main.rs` | modified | Removed post-export `"Eject device safely? [Y/n]: "` CLI prompt |
| `src/services/export_service.rs` | modified | Removed `ExportService::eject` |
| `src/services/device_manager.rs` | modified | Removed `DeviceManager::eject_device` trait method |
| `src/platform/linux.rs` | modified | Removed `LinuxDeviceManager::eject_device` |
| `src/platform/macos.rs` | modified | Removed `MacOSDeviceManager::eject_device` and eject check in unit test |
| `src/platform/windows.rs` | modified | Removed `WindowsDeviceManager::eject_device` and eject check in unit test |
| `tests/unit/device_tests.rs` | modified | Removed `eject_device` assertions; renamed tests to `test_windows_unsupported_format_error` and `test_macos_unsupported_format_error` |
| `tests/unit/export_service_tests.rs` | modified | Removed `MockDeviceManager::eject_device` |
| `tests/integration/export_integration_tests.rs` | modified | Removed `TestDeviceManager::eject_device` |
| `tests/gui/export_panel_tests.rs` | modified | Added `assert!(harness.query_by_label("⏏ Eject").is_none())` in `test_export_panel_devices_and_subpath` |

## Tests Added or Updated

- `tests/gui/export_panel_tests.rs::test_export_panel_devices_and_subpath` — asserts `⏏ Eject` button is absent from rendered Export panel
- `tests/unit/device_tests.rs::test_windows_unsupported_format_error` & `test_macos_unsupported_format_error` — pins `format_device` unsupported error without `eject_device`
- `src/platform/macos.rs::tests::test_macos_format_unsupported` & `src/platform/windows.rs::tests::test_windows_format_unsupported` — pins `format_device` unsupported error

## Local Verification

- Commands run:
  - `cargo test` → 26 lib + 26 gui + 9 integration + 44 unit passed (105/105, 0 failed)
  - `cargo clippy --all-targets -- -D warnings` → passed with 0 warnings
  - `cargo fmt -- --check` → passed
  - `cargo build --release` → passed (`target/release/musicbox`, 12M < 20 MB ceiling)

## Deviations from Assessment

- None. (`README.md` mentions `eject_device` / `eject` only in historical `v1.0.0` and `v1.0.1` changelog entries, which were left intact as historical release records.)

## Follow-ups

- Run `/speckit-bug-test slug=eject` to record formal verification, then commit on `fix/eject` (excluding uncommitted `.specify/memory/roadmap.md` unless requested).
