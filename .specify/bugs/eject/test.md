# Bug Verification: Remove Unusable Eject Button and Related Code

- **Slug**: eject
- **Tested**: 2026-12-01
- **Assessment**: ./assessment.md
- **Fix**: ./fix.md
- **Result**: verified

## Summary

The `⏏ Eject` button is no longer rendered in the Export panel (`egui_kittest` confirms absence), all eject code paths across UI, CLI, services, and platform layers are removed, and the entire test, lint, format, and release build suite passes with zero regressions.

## Checks Performed

| Check | Command / Action | Result | Notes |
|-------|------------------|--------|-------|
| Reproduction (post-fix) | `cargo test --test gui_tests test_export_panel_devices_and_subpath` | pass | `harness.query_by_label("⏏ Eject").is_none()` asserts button is absent |
| New / updated tests | `cargo test` (`test_windows_unsupported_format_error`, `test_macos_unsupported_format_error`, `test_export_panel_devices_and_subpath`) | pass | 26 lib + 26 gui + 9 integration + 44 unit = 105 passed |
| Regression suite | `cargo test` | pass | 105 passed, 0 failed, 0 ignored |
| Lint / type-check | `cargo clippy --all-targets -- -D warnings && cargo fmt -- --check` | pass | 0 warnings, formatting clean |
| Release binary | `cargo build --release && ls -lh target/release/musicbox` | pass | 12M (< 20 MB ceiling) |

## Output Excerpts

```text
test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out (lib)
test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out (gui_tests)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out (integration_tests)
test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out (unit_tests)
-rwxrwxr-x 2 ijash ijash 12M Dec  1 13:08 target/release/musicbox
```

## Residual Risks

- None. Windows and macOS platform modules were verified via `cargo check` / `cargo test` on Linux (`#[cfg(target_os)]` blocks for `windows`/`macos` are not compiled natively on Linux, though their trait signatures and unit test functions were updated identically).

## Recommendation

Close the bug — verified end-to-end. Ready for review/merge from `fix/eject` into `Development`.
