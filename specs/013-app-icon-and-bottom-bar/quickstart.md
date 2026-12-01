# Phase 1 Quickstart: Application Icon and Bottom Action Bar

**Feature**: `specs/013-app-icon-and-bottom-bar/spec.md`  
**Date**: 2026-12-01  
**Status**: Completed

## Prerequisites

Before you start work on this feature:

1. **Confirm Icon Assets Exist**:
   ```bash
   ls -lh assets/img/logo/png/logo_mbo_256.png
   ls -lh assets/img/logo/ico/favicon.ico
   ```
   Both files must exist. If missing, create placeholder icons or source from design team.

2. **Verify Image Crate Dependency**:
   ```bash
   grep 'image = ' Cargo.toml
   ```
   Must show `image = { version = "0.25", default-features = false, features = ["png"] }` or similar. Already present from Feature 011 (PDF catalog exporter).

3. **Check Current Branch**:
   ```bash
   git branch --show-current
   ```
   Should show `feat/013-app-icon-and-bottom-bar`. If not:
   ```bash
   git checkout -b feat/013-app-icon-and-bottom-bar Development
   ```

---

## Development Workflow

### Step 1: Add Icon Loading Function

**File**: `src/ui/app.rs`

Add function to load embedded PNG icon:
```rust
use std::sync::Arc;

pub fn load_app_icon() -> Arc<egui::IconData> {
    let png_bytes = include_bytes!("../../assets/img/logo/png/logo_mbo_256.png");
    let image = image::load_from_memory(png_bytes)
        .expect("Failed to decode app icon PNG")
        .to_rgba8();
    let (width, height) = image.dimensions();
    Arc::new(egui::IconData {
        rgba: image.into_raw(),
        width: width as usize,
        height: height as usize,
    })
}
```

**Test Compilation**:
```bash
cargo check
```

---

### Step 2: Apply Icon to Main Window

**File**: `src/main.rs`

Modify `eframe::run_native` call to include icon:
```rust
let icon = musicbox_organizer::ui::app::load_app_icon();
let viewport = egui::ViewportBuilder::default()
    .with_inner_size([1024.0, 768.0])
    .with_icon(icon);

eframe::run_native(
    "MusicBox Organizer",
    eframe::NativeOptions {
        viewport,
        ..Default::default()
    },
    Box::new(|cc| Ok(Box::new(MusicBoxApp::new(cc)))),
)?;
```

**Test Window Icon**:
```bash
cargo run
```
Confirm icon appears in window title bar (Linux/Windows) or dock (macOS).

---

### Step 3: Apply Icon to Secondary Viewports

**File**: `src/ui/app.rs` (or wherever `rfd` dialogs are opened)

Ensure `ctx.send_viewport_cmd()` or similar mechanism applies icon to file dialogs. This may already be handled by egui context propagation; verify by opening Export Files dialog.

**Test File Dialog Icon**:
1. Run application: `cargo run`
2. Click Add Files button
3. Confirm native file dialog shows application icon in title bar

---

### Step 4: Create Windows Build Script

**File**: `build.rs` (create at repository root)

```rust
#[cfg(target_os = "windows")]
fn main() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/img/logo/ico/favicon.ico");
    res.compile().expect("Failed to compile Windows resource");
}

#[cfg(not(target_os = "windows"))]
fn main() {
    // No-op on Linux and macOS
}
```

**Add Dependency** (Windows only):

**File**: `Cargo.toml`
```toml
[build-dependencies]
winresource = "0.1"
```

**Test Windows Build** (on Windows or via cross-compilation):
```bash
cargo build --release --target x86_64-pc-windows-msvc
```
Verify `.exe` file has embedded icon using Resource Hacker or Windows Explorer properties.

---

### Step 5: Remove Export Catalog from Toolbar

**File**: `src/ui/toolbar.rs`

Locate second toolbar row containing `"Export Catalog..."` button and remove button definition. Keep Add Files and Clear Playlist buttons in first row.

**Example Change**:
```rust
// Before:
ui.horizontal(|ui| {
    if ui.button("Export Catalog...").clicked() { ... }
});

// After:
// (Remove entire second row or button definition)
```

**Test Toolbar**:
```bash
cargo run
```
Confirm Export Catalog button no longer appears in toolbar.

---

### Step 6: Add Unified Bottom Action Bar

**File**: `src/ui/export_panel.rs` (or `src/ui/app.rs` if bottom bar is global)

Add bottom panel with two export buttons and credit text:
```rust
egui::TopBottomPanel::bottom("bottom_action_bar").show(ctx, |ui| {
    ui.horizontal(|ui| {
        // Left section: export buttons
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            if ui.button("🗂 Export Files").clicked() {
                self.show_export_dialog = true;
            }
            if ui.button("📄 Export Catalog").clicked() {
                self.show_catalog_export_dialog = true;
            }
        });
        
        // Right section: credit text
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label("Made by ijash. Github: musicbox");
        });
    });
});
```

**Remove Device Count Label**: Delete any code displaying `"Found N removable device(s)"` label from bottom bar or status area.

**Test Bottom Bar**:
```bash
cargo run
```
Confirm:
- Export Files button opens file export dialog
- Export Catalog button opens catalog export dialog
- Credit text appears right-aligned
- Device count label no longer visible

---

### Step 7: Update GUI Tests

**File**: `tests/gui/export_panel_tests.rs` (or relevant test file)

Update test assertions to verify:
- Export Files button exists in bottom bar
- Export Catalog button exists in bottom bar
- Toolbar second row removed

**Example Test**:
```rust
#[test]
fn test_bottom_bar_export_buttons() {
    let mut harness = egui_kittest::Harness::new_ui(|ui| {
        // Render bottom bar component
    });
    
    harness.get_by_label("Export Files");
    harness.get_by_label("Export Catalog");
    // Assertions...
}
```

**Run Tests**:
```bash
cargo test
```

---

### Step 8: Update Release Workflow (Linux)

**File**: `.github/workflows/release.yml`

Add step to package PNG icon and `.desktop` file in Linux tarball:
```yaml
- name: Package Linux Release
  if: matrix.os == 'ubuntu-latest'
  run: |
    mkdir -p release/share/icons
    mkdir -p release/share/applications
    cp target/release/musicbox-organizer release/
    cp assets/img/logo/png/logo_mbo_256.png release/share/icons/musicbox-organizer.png
    cat > release/share/applications/musicbox-organizer.desktop << 'EOF'
    [Desktop Entry]
    Type=Application
    Name=MusicBox Organizer
    Exec=musicbox-organizer
    Icon=musicbox-organizer
    Categories=AudioVideo;Audio;
    Comment=Organize MP3 files and export to removable media
    Terminal=false
    EOF
    tar czf musicbox-organizer-linux-x86_64.tar.gz -C release .
```

---

### Step 9: Update Release Workflow (macOS)

**File**: `.github/workflows/release.yml`

Add step to create `.app` bundle with ICNS icon:
```yaml
- name: Create macOS App Bundle
  if: matrix.os == 'macos-latest'
  run: |
    mkdir -p MusicBoxOrganizer.app/Contents/MacOS
    mkdir -p MusicBoxOrganizer.app/Contents/Resources
    cp target/release/musicbox-organizer MusicBoxOrganizer.app/Contents/MacOS/
    # Convert PNG to ICNS (requires iconutil or png2icns)
    # cp AppIcon.icns MusicBoxOrganizer.app/Contents/Resources/
    cat > MusicBoxOrganizer.app/Contents/Info.plist << 'EOF'
    <?xml version="1.0" encoding="UTF-8"?>
    <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
    <plist version="1.0">
    <dict>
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
    </dict>
    </plist>
    EOF
    zip -r musicbox-organizer-macos-x86_64.zip MusicBoxOrganizer.app
```

**Note**: ICNS generation from PNG requires additional tooling in CI runner.

---

## Verification Checklist

After implementation, verify:

1. **Local Build**:
   ```bash
   cargo build --release
   ./target/release/musicbox-organizer
   ```
   - Main window shows icon in title bar
   - Bottom bar shows Export Files + Export Catalog buttons
   - Credit text right-aligned
   - Export Catalog not in toolbar

2. **Tests Pass**:
   ```bash
   cargo test
   ```
   All GUI tests pass with updated button locations.

3. **Windows Build** (if on Windows):
   ```bash
   cargo build --release --target x86_64-pc-windows-msvc
   ```
   - `.exe` file has embedded icon in Explorer

4. **Cross-Platform CI**:
   ```bash
   git push origin feat/013-app-icon-and-bottom-bar
   gh workflow run release.yml --ref feat/013-app-icon-and-bottom-bar
   ```
   - Linux tarball contains `.desktop` file and PNG icon
   - macOS `.app` bundle contains `Info.plist` and ICNS icon
   - Windows `.exe` has embedded ICO resource

---

## Common Issues

**Issue**: `cargo check` fails with "cannot find `load_app_icon` in module `ui::app`"

**Fix**: Ensure `load_app_icon` is marked `pub` and properly exported in `src/ui/mod.rs`:
```rust
pub mod app;
pub use app::load_app_icon;
```

---

**Issue**: Icon does not appear in file dialogs

**Fix**: Verify `rfd` dialogs inherit egui context. May require explicit `ctx.set_visuals()` or viewport command.

---

**Issue**: Windows build fails with "rc.exe not found"

**Fix**: Install Windows SDK or use `x86_64-pc-windows-msvc` toolchain with Visual Studio Build Tools.

---

**Issue**: macOS `.app` bundle not recognized by Finder

**Fix**: Verify `Info.plist` has correct XML structure and `CFBundlePackageType` set to `APPL`.
