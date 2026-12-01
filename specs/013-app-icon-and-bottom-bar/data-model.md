# Phase 1 Data Model: Application Icon and Bottom Action Bar

**Feature**: `specs/013-app-icon-and-bottom-bar/spec.md`  
**Date**: 2026-12-01  
**Status**: Completed

## 1. Domain Entities & Value Objects

This feature has minimal data model changes. Primary changes are UI layout and build-time asset embedding.

### 1.1 `egui::IconData` (External Type from `egui` crate)

Application icon representation for window decorations:
```rust
pub struct IconData {
    pub rgba: Vec<u8>,      // RGBA pixel buffer (4 bytes per pixel)
    pub width: usize,       // Icon width in pixels
    pub height: usize,      // Icon height in pixels
}
```

**Ownership**: Wrapped in `Arc<IconData>` to share across multiple viewports without duplication.

**Source**: Decoded from embedded PNG bytes at startup via `image::load_from_memory().to_rgba8()`.

**Lifetime**: Lives for entire application lifetime; created once during initialization.

---

## 2. Function Signatures

### 2.1 `load_app_icon() -> Arc<egui::IconData>`

Loads embedded PNG icon and converts to egui icon format.

**Location**: `src/ui/app.rs`

**Implementation**:
```rust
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

**Panic Behavior**: Panics if PNG is corrupted or missing (compile-time asset, should never fail in release builds).

**Returns**: Shared reference to icon data for use in multiple `ViewportBuilder` instances.

---

## 3. Build Script Model

### 3.1 `build.rs` Windows Resource Embedding

Build-time script that embeds ICO file into Windows executable metadata.

**Conditional Compilation**: Runs only on `target_os = "windows"`.

**Implementation**:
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

**Dependency**: `winresource = "0.1"` (Windows-only, zero overhead on other platforms).

**Failure Mode**: Build fails if `favicon.ico` missing or corrupted. This is intentional; icon must exist for Windows builds.

---

## 4. UI Layout State (No New State)

Bottom action bar uses existing application state:
- Export button click handlers trigger existing export dialog state.
- No new persistent state required.
- Layout uses `egui::Layout::left_to_right` and `egui::Layout::right_to_left` for button/label positioning.

---

## 5. Release Packaging Metadata

### 5.1 Linux `.desktop` File Structure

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

**File Location in Tarball**: `share/applications/musicbox-organizer.desktop`

**Icon Reference**: Points to `musicbox-organizer.png` in `share/icons/`.

---

### 5.2 macOS `Info.plist` Structure

```xml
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
    <key>CFBundleShortVersionString</key>
    <string>1.0.0</string>
    <key>CFBundleVersion</key>
    <string>1</string>
    <key>LSMinimumSystemVersion</key>
    <string>10.13</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
```

**File Location in Bundle**: `MusicBoxOrganizer.app/Contents/Info.plist`

**Icon Reference**: `AppIcon` resolves to `AppIcon.icns` in `Resources/` directory.

---

## 6. Validation & Boundary Invariants

- **Icon Dimensions**: PNG icon must be square (256×256 recommended). Non-square icons are accepted but may appear distorted in some OS contexts.
- **Icon Format**: PNG with RGBA color space (8-bit per channel). Paletted or grayscale PNGs are automatically converted to RGBA by `image` crate.
- **Icon Size**: Embedded PNG should remain under 500 KB to avoid binary bloat. Current `logo_mbo_256.png` is ~128 KB.
- **Windows ICO**: Must contain at least 16×16, 32×32, 48×48, and 256×256 resolutions for proper rendering in different Windows UI contexts.
- **macOS ICNS**: Must contain 16×16, 32×32, 128×128, 256×256, 512×512 resolutions (with @2x variants) for Retina display support.

---

## 7. No New Persistent State

This feature does not introduce new configuration files, user preferences, or database schema. All changes are:
- Build-time asset embedding (compile-time constants).
- Runtime UI layout changes (no state persistence required).
- Release packaging metadata (external to application binary).
