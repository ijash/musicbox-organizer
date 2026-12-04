# UI Contract: Dedicated Export Dialog (`012-custom-export-location`)

## 1. Main Window Bottom Export Area (`src/ui/export_panel.rs`)
- Replaces multi-row device dropdown, subpath input, and reformat checkbox with:
  - Single `"Export"` button that opens/focuses the dedicated Export OS window (`is_open = true`).
  - Inline progress bar + status label only while `is_exporting == true`.

## 2. Dedicated Export OS Window (`export_dialog_viewport`)
- Spawned via `ctx.show_viewport_immediate` as a separate non-resizable OS window outside the main app window.
- Clicking `"Export"` in the main window while already open focuses the existing viewport.

### Shared Top Control
- Label: `"Export to"`
- ComboBox: `"Removable Drive"` | `"Directory"`

### Mode A: `"Removable Drive"`
1. Italic status label: `"Found N removable drive(s)"` (where `N = available_devices.len()`).
2. Label: `"Device"`
3. Horizontal row: Device ComboBox + `"Rescan Devices"` button.
4. Label: `"path"`
5. Horizontal row: Single-line TextEdit (supports manual typing with live validation on edit; blocks `..` traversal; default `"/music"`) + `"Browse"` button (opens native folder picker anchored at selected device mount point; updates relative subpath if within mount point, or shows inline red validation error and reverts to the previous valid relative subpath, defaulting to `"/music"`, if a directory outside the mount path is picked).
6. Checkbox: `"Reformat Media"` followed by conditional warning label (theme-adaptive yellow, normal font size) only visible when `reformat_enabled` is `true`:
   - Warning: `"Warning: all existing contents will be erased during export."`
   - The warning label is hidden when unchecked, enabling dynamic viewport height to shrink on toggle.
   - Warning uses `ui.visuals().warn_fg_color` for strong contrast in both dark/light modes.
7. Validation warning label (red) if path is invalid/unwritable/system-root/source-overlapping or contains `..` traversal.
8. Full-width `"Export"` button (centered label alignment; disabled if `is_exporting`, `tracks.is_empty()`, no device selected, or validation error present).
   - If `Reformat Media` is checked: opens strict secondary confirmation viewport (`export_media_confirm_viewport`) requiring explicit acknowledgment checkbox before formatting + exporting.
   - If `Reformat Media` is unchecked: starts background export immediately.

### Mode B: `"Directory"`
1. `"Device"`, `"Rescan Devices"`, and `"Reformat Media"` are hidden.
2. Label: `"path"`
3. Single-line TextEdit (supports manual typing with live validation on edit; default `"{$USER_HOME}/Downloads/musicbox_export"`).
4. `"Browse"` button (opens native OS folder picker; updates `directory_path`).
5. Validation warning label (red) if path is invalid/unwritable/system-root/source-overlapping.
6. Full-width `"Export"` button (centered label alignment; disabled if `is_exporting`, `tracks.is_empty()`, or validation error present).
   - Starts background copy-only export immediately; reformat is strictly forbidden.

## 3. Viewport Dynamic Height Sizing
- `export_dialog_viewport` height is computed strictly from actual rendered content height:
  - Wrap dialog body in `ui.vertical(|ui| { ... })` to capture `content_res.response.rect.height()`.
  - Add exact panel vertical margin via `egui::Frame::central_panel(&ctx.style()).total_margin().sum().y`.
  - No hardcoded minimum height floor.
- Uses `egui::ViewportCommand::InnerSize` to set fixed width (340px) with content-plus-margin height.
- Delta threshold of 1px prevents resize oscillation on rapid UI updates.
- `ViewportBuilder::with_inner_size` uses `last_viewport_height` when `> 0.0` (first unmeasured frame uses mode baseline).
- Width fixed at 340px across both modes.
- `ctx.request_repaint()` called after height update to ensure immediate resize on mode switch or validation state change.
