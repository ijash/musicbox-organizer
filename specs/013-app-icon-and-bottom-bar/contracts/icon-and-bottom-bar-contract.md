# Icon and Bottom Bar Contract

**Feature**: `specs/013-app-icon-and-bottom-bar/spec.md`  
**Date**: 2026-12-01  
**Status**: Completed

## Purpose

This contract defines the interface between application icon loading, viewport configuration, and bottom action bar UI components. It ensures cross-platform icon display and consistent export action placement.

---

## 1. Icon Loading Contract

### 1.1 Function: `load_app_icon()`

**Provider**: `src/ui/app.rs`

**Signature**:
```rust
pub fn load_app_icon() -> Arc<egui::IconData>
```

**Guarantees**:
- Returns valid RGBA pixel buffer with dimensions matching embedded PNG asset.
- Panics at compile time if `logo_mbo_256.png` missing (via `include_bytes!` macro).
- Returns `Arc` for zero-cost sharing across multiple viewports.
- Icon data remains valid for entire application lifetime.

**Consumers**:
- `src/main.rs`: Applies icon to main window `ViewportBuilder`.
- Any code creating secondary OS dialog viewports (file dialogs, export dialogs).

**Example Usage**:
```rust
let icon = musicbox_organizer::ui::app::load_app_icon();
let viewport = egui::ViewportBuilder::default()
    .with_inner_size([1024.0, 768.0])
    .with_icon(icon);
```

---

## 2. Viewport Configuration Contract

### 2.1 Main Window Viewport

**Provider**: `src/main.rs`

**Requirements**:
- Must call `load_app_icon()` before `eframe::run_native`.
- Must apply icon to `ViewportBuilder` via `.with_icon()`.
- Icon applies to window title bar (Linux/Windows) and dock (macOS).

**Guarantees**:
- Main window displays application icon in OS-native window decorations.
- Icon scales automatically for high-DPI displays.

---

### 2.2 Secondary Dialog Viewports

**Provider**: Code creating `rfd` file dialogs or custom egui viewports

**Requirements**:
- Reuse `Arc<egui::IconData>` from `load_app_icon()` (do not re-decode PNG).
- Apply icon via egui context or `ViewportBuilder` for new OS windows.

**Guarantees**:
- File dialogs and export dialogs show application icon in title bar.

---

## 3. Bottom Action Bar Contract

### 3.1 Panel Definition

**Provider**: `src/ui/app.rs`

**UI Structure**:
```rust
// Section 2: Bottom Status Panel (left-aligned status message + right-aligned credit)
egui::TopBottomPanel::bottom("bottom_status_panel").show(ctx, |ui| {
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add(egui::Label::new(&app.status_message).truncate());
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.hyperlink_to(
                egui::RichText::new("musicbox").italics(),
                "https://github.com/ijash/musicbox-organizer",
            );
            ui.label(egui::RichText::new("Made by ijash. Github: ").italics());
        });
    });
});

// Section 1: Bottom Action Bar (Export Files + Export Catalog buttons)
egui::TopBottomPanel::bottom("bottom_action_bar").show(ctx, |ui| {
    ui.horizontal(|ui| {
        if ui.button("📂 Export Files").clicked() { /* ... */ }
        if ui.button("📄 Export Catalog").clicked() { /* ... */ }
    });
});
```

**Guarantees**:
- Panel always docked to bottom of main window.
- Export Files button triggers file export dialog (`show_export_dialog = true`).
- Export Catalog button triggers catalog export dialog (`show_catalog_export_dialog = true`).
- Credit text right-aligned without interfering with buttons.
- No device count label displayed.

---

### 3.2 Button Click Handlers

**Provider**: Application state (`MusicBoxApp` or equivalent)

**Requirements**:
- Export Files button click sets `self.show_export_dialog = true`.
- Export Catalog button click sets `self.show_catalog_export_dialog = true`.
- Handlers must not block UI thread (dialogs are modal but non-blocking in egui).

**Guarantees**:
- Clicking Export Files opens native file chooser dialog with current playlist for export.
- Clicking Export Catalog opens catalog export configuration dialog.

---

## 4. Toolbar Cleanup Contract

### 4.1 Removed Component

**Provider**: `src/ui/toolbar.rs`

**Requirements**:
- Remove `"Export Catalog..."` button from toolbar second row.
- Preserve toolbar first row buttons (Add Files, Clear Playlist, etc.).

**Guarantees**:
- Toolbar no longer contains Export Catalog action.
- Export Catalog action only accessible via bottom action bar.

---

## 5. Build Script Contract (Windows)

### 5.1 Windows Resource Embedding

**Provider**: `build.rs` at repository root

**Requirements**:
- Conditional compilation: runs only when `target_os = "windows"`.
- Embeds `assets/img/logo/ico/favicon.ico` into `.exe` metadata.
- Build fails if ICO file missing or corrupted.

**Guarantees**:
- Windows executable displays embedded icon in Explorer, taskbar, Start Menu.
- Linux and macOS builds unaffected (no-op build script).

**Implementation**:
```rust
#[cfg(target_os = "windows")]
fn main() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/img/logo/ico/favicon.ico");
    res.compile().expect("Failed to compile Windows resource");
}

#[cfg(not(target_os = "windows"))]
fn main() {}
```

---

## 6. Release Packaging Contract

### 6.1 Linux Tarball Contents

**Provider**: `.github/workflows/release.yml`

**Requirements**:
- Include `musicbox-organizer` binary in `bin/` or root.
- Include `logo_mbo_256.png` in `share/icons/musicbox-organizer.png`.
- Include `.desktop` file in `share/applications/musicbox-organizer.desktop`.

**Desktop File Contract**:
```desktop
[Desktop Entry]
Type=Application
Name=MusicBox Organizer
Exec=musicbox-organizer
Icon=musicbox-organizer
Categories=AudioVideo;Audio;
Comment=Organize MP3 files and export to removable media
Terminal=false
```

**Guarantees**:
- Linux desktop environments can display application in launcher menus.
- Icon reference in `.desktop` file resolves to packaged PNG.

---

### 6.2 macOS App Bundle Structure

**Provider**: `.github/workflows/release.yml`

**Requirements**:
- Create `MusicBoxOrganizer.app/Contents/MacOS/musicbox-organizer` (executable).
- Create `MusicBoxOrganizer.app/Contents/Resources/AppIcon.icns` (icon).
- Create `MusicBoxOrganizer.app/Contents/Info.plist` (metadata).

**Info.plist Contract**:
```xml
<key>CFBundleExecutable</key>
<string>musicbox-organizer</string>
<key>CFBundleIconFile</key>
<string>AppIcon</string>
<key>CFBundleIdentifier</key>
<string>com.ijash.musicbox-organizer</string>
<key>CFBundleName</key>
<string>MusicBox Organizer</string>
<key>CFBundlePackageType</key>
<string>APPL</string>
```

**Guarantees**:
- macOS Finder recognizes bundle as launchable application.
- Dock and Finder display ICNS icon.
- Double-click opens application without terminal window.

---

## 7. Testing Contract

### 7.1 GUI Test Coverage

**Provider**: `tests/gui/export_panel_tests.rs`

**Requirements**:
- Test verifies Export Files button exists in bottom bar.
- Test verifies Export Catalog button exists in bottom bar.
- Test verifies toolbar no longer contains Export Catalog button.
- Test verifies credit text appears right-aligned.

**Guarantees**:
- Automated tests catch regressions in button placement.
- Tests run headlessly via `egui_kittest` without X11/Wayland.

---

## 8. Error Handling Contract

### 8.1 Icon Loading Failures

**Failure Mode**: PNG decoding fails (corrupted asset at compile time).

**Behavior**: Application panics during startup with descriptive error message.

**Rationale**: Icon is compile-time asset; corruption indicates build environment issue, not runtime failure. Early panic prevents shipping broken builds.

---

### 8.2 Windows Resource Compilation Failures

**Failure Mode**: ICO file missing or `rc.exe` not found during build.

**Behavior**: Build fails with error from `winresource` crate.

**Rationale**: Windows builds require embedded icon for proper OS integration. Missing icon should block release, not degrade silently.

---

### 8.3 Release Packaging Failures

**Failure Mode**: Icon files missing during CI workflow packaging step.

**Behavior**: CI workflow fails with file-not-found error.

**Rationale**: Release artifacts must include icons for proper desktop integration. Partial packages should not be published.

---

## 9. Cross-Module Dependencies

```
src/main.rs
  ↓ calls
src/ui/app::load_app_icon()
  ↓ depends on
assets/img/logo/png/logo_mbo_256.png (compile-time via include_bytes!)
  
src/ui/export_panel.rs (or src/ui/app.rs)
  ↓ renders
Bottom Action Bar (egui::TopBottomPanel)
  ↓ triggers
Export Dialog State (show_export_dialog, show_catalog_export_dialog)

build.rs
  ↓ embeds (Windows only)
assets/img/logo/ico/favicon.ico
  ↓ into
Windows .exe metadata

.github/workflows/release.yml
  ↓ packages
assets/img/logo/png/logo_mbo_256.png
  ↓ as
Linux: share/icons/musicbox-organizer.png
macOS: MusicBoxOrganizer.app/Contents/Resources/AppIcon.icns (after conversion)
```

---

## 10. Backward Compatibility

This feature modifies existing UI layout but maintains behavioral compatibility:

- Export Files action remains accessible (moved from toolbar to bottom bar).
- Export Catalog action remains accessible (moved from toolbar to bottom bar).
- Application icon visible in window decorations (new feature, no breaking changes).
- No configuration file format changes.
- No playlist file format changes.

**Migration**: None required. UI changes are transparent to users.
