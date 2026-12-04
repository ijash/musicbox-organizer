# Bug Fix: Panel Theme Spacing

- **Slug**: panel-theme-spacing
- **Fixed**: 2026-12-01T20:34:31Z
- **Assessment**: ./assessment.md
- **Status**: applied

## Summary

Fixed panel backgrounds to respect Light/Dark theme `panel_fill` colors, restored horizontal divider lines between panels, and corrected vertical alignment of labels vs buttons in header and audio bar.

## Changes

| File | Change | Notes |
|------|--------|-------|
| `src/ui/app.rs:311-320` | Added `.fill(style.visuals.panel_fill)` and `.stroke(style.visuals.widgets.noninteractive.bg_stroke)` to `bar_frame` | Ensures panels use theme-aware background colors and renders horizontal dividers |
| `src/ui/header.rs:3` | Changed `ui.horizontal_wrapped` to `ui.horizontal` | Ensures vertical center alignment of labels vs buttons |
| `src/ui/audio_bar.rs:6` | Changed `ui.horizontal_wrapped` to `ui.horizontal` | Ensures vertical center alignment of labels vs buttons |

## Diff Highlights

```rust
// app.rs: bar_frame now includes stroke for divider lines
let style = ctx.style();
let bar_frame = egui::Frame::new()
    .fill(style.visuals.panel_fill)
    .stroke(style.visuals.widgets.noninteractive.bg_stroke)
    .inner_margin(egui::Margin::symmetric(8, 4));
```

```rust
// header.rs & audio_bar.rs: Changed from horizontal_wrapped to horizontal
// Before: ui.horizontal_wrapped(|ui| { ... })
// After:  ui.horizontal(|ui| { ... })
```

## Tests Added or Updated

- Build verified: `cargo build --release` compiles successfully
- Tests pass: `cargo test` → 46 passed, 0 failed
- Lint check: `cargo clippy --all-targets -- -D warnings` passes with no warnings
- Formatting: `cargo fmt` applied

## Deviations from Assessment

Assessment suggested adding `.fill()` for theme backgrounds. Added `.stroke()` additionally to restore horizontal divider lines that were removed by the original commit.

## Follow-ups

- Verify vertical alignment of labels vs buttons in header and audio bar renders correctly
- Run GUI tests with `egui_kittest` to ensure panel rendering in headless mode
