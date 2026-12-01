# Phase 0 Research: Application Icon and Bottom Action Bar

**Feature**: `specs/013-app-icon-and-bottom-bar/spec.md`  
**Date**: 2026-12-01  
**Status**: Completed

## 1. Cross-Platform Application Icon Loading

### Decision
Use `include_bytes!("../../assets/img/logo/png/logo_mbo_256.png")` to embed PNG icon data into binary at compile time, decode RGBA pixels using `image` crate (existing dependency with `png` feature), convert to `Arc<egui::IconData>`, and apply to main window and all secondary OS dialog viewports via `ViewportBuilder::with_icon`.

### Rationale
- Zero runtime file I/O or disk dependencies for icon loading.
- `egui::IconData` requires RGBA pixel buffer with width and height. PNG format provides alpha channel for transparency on all platforms.
- `Arc<egui::IconData>` allows sharing icon data across multiple viewports (main window + native file dialogs from `rfd`) without duplication.
- 256×256 PNG icon (~128 KB embedded) provides sufficient resolution for high-DPI displays while remaining well under binary size ceiling.
- `image` crate already included as dependency for PDF catalog background image support in Feature 011.

### Alternatives Considered
- Load icon from filesystem at runtime: Rejected because it violates Constitution Principle IV (portable, no external file dependencies) and adds failure mode if icon file missing.
- SVG icon with runtime rasterization: Rejected because `resvg` adds ~1.5 MB to binary and requires C++ dependencies.
- Separate icons per platform: Unnecessary complexity when PNG works uniformly across Linux, Windows, and macOS in `egui`.

---

## 2. Windows Executable Icon Embedding

### Decision
Create `build.rs` build script that embeds `assets/img/logo/ico/favicon.ico` into Windows `.exe` file using `winresource` crate (Windows-only dependency, no-op on Linux/macOS).

### Rationale
- Windows Explorer, taskbar, and Start Menu read embedded `.ico` resource from executable metadata, not runtime API calls.
- `build.rs` runs only during compilation, before binary packaging.
- `winresource` crate provides clean abstraction over Windows resource compiler (`rc.exe`).
- Conditional compilation `#[cfg(target_os = "windows")]` ensures zero overhead on Linux and macOS builds.

### Implementation Pattern
```rust
// build.rs
#[cfg(target_os = "windows")]
fn main() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/img/logo/ico/favicon.ico");
    res.compile().unwrap();
}

#[cfg(not(target_os = "windows"))]
fn main() {
    // No-op on non-Windows platforms
}
```

### Alternatives Considered
- Embed ICO at runtime via Windows API: Rejected because icon must be baked into `.exe` metadata before distribution for proper OS integration.
- Use PNG for Windows icon: Rejected because Windows `.ico` format supports multiple resolutions (16×16, 32×32, 48×48, 256×256) in single file for different UI contexts.

---

## 3. Linux Desktop Entry Packaging

### Decision
Modify `.github/workflows/release.yml` to package `logo_mbo_256.png` alongside binary and create `.desktop` file in release tarball for Linux builds.

### Desktop Entry Structure
```desktop
[Desktop Entry]
Name=MusicBox Organizer
Exec=musicbox-organizer
Icon=musicbox-organizer
Type=Application
Categories=AudioVideo;Audio;
Comment=Organize MP3 files and export to removable media
```

### Rationale
- `.desktop` files are FreeDesktop.org standard for application launchers on Linux (GNOME, KDE, XFCE, etc.).
- Icon path in `.desktop` file references PNG file installed alongside binary in `/usr/local/bin/` or user-extracted directory.
- Release tarball structure: `musicbox-organizer-linux-x86_64/bin/musicbox-organizer`, `musicbox-organizer-linux-x86_64/share/icons/musicbox-organizer.png`, `musicbox-organizer-linux-x86_64/share/applications/musicbox-organizer.desktop`.

### Alternatives Considered
- Rely only on runtime `ViewportBuilder` icon: Rejected because desktop environments cannot display icon in application menus and launchers without `.desktop` entry.
- Install icon to system directories: Rejected because this application is portable and does not require system installation.

---

## 4. macOS Application Bundle Packaging

### Decision
Modify `.github/workflows/release.yml` to create `.app` bundle with `Info.plist` and `.icns` icon for macOS builds.

### Bundle Structure
```
MusicBoxOrganizer.app/
├── Contents/
│   ├── Info.plist
│   ├── MacOS/
│   │   └── musicbox-organizer (binary)
│   └── Resources/
│       └── AppIcon.icns
```

### Info.plist Key Fields
```xml
<key>CFBundleIconFile</key>
<string>AppIcon</string>
<key>CFBundleName</key>
<string>MusicBox Organizer</string>
<key>CFBundleIdentifier</key>
<string>com.ijash.musicbox-organizer</string>
```

### Rationale
- macOS Finder and Dock read icon from `.icns` file referenced in `Info.plist`, not from runtime API.
- `.icns` format contains multiple resolutions (16×16 through 512×512 with @2x variants) for Retina displays.
- `.app` bundle is standard macOS application packaging format.

### ICNS Generation
Use `png2icns` tool (or `iconutil` on macOS) to convert `logo_mbo_256.png` to `AppIcon.icns` during CI workflow.

### Alternatives Considered
- Distribute raw binary without `.app` bundle: Rejected because macOS users expect `.app` bundles and Gatekeeper requires proper bundle structure for unsigned binaries.
- Rely only on runtime icon: Rejected because Finder and Dock cannot display icon without `.icns` in bundle.

---

## 5. Bottom Action Bar Layout Pattern

### Decision
Replace toolbar second row `"Export Catalog..."` button with dedicated bottom bar using `egui::TopBottomPanel::bottom`:
- Left section: `"Export Files"` button with export icon + `"Export Catalog"` button with catalog icon (no ellipsis).
- Right section: `"Made by ijash. Github: musicbox"` text aligned to right edge.
- Remove `"Found N removable device(s)"` label entirely.

### Rationale
- Bottom action bar is standard pattern for primary actions in desktop applications (consistent with IDE status bars and browser download bars).
- Separates persistent export actions from transient toolbar buttons (Add Files, Clear Playlist).
- Right-aligned credit text does not interfere with left-aligned action buttons.
- Removing device count label reduces visual clutter; device selector dropdown already shows available devices in export dialog.

### Layout Implementation Pattern
```rust
egui::TopBottomPanel::bottom("bottom_bar").show(ctx, |ui| {
    ui.horizontal(|ui| {
        // Left section: export buttons
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            if ui.button("🗂 Export Files").clicked() {
                // Open export dialog
            }
            if ui.button("📄 Export Catalog").clicked() {
                // Open catalog export dialog
            }
        });
        
        // Right section: credit text
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label("Made by ijash. Github: musicbox");
        });
    });
});
```

### Alternatives Considered
- Keep export actions in toolbar: Rejected because toolbar already contains file management buttons and two rows create visual imbalance.
- Use menu bar for export actions: Rejected because menu bars hide actions behind dropdowns, reducing discoverability for primary actions.
- Keep device count label: Rejected because label provides redundant information already shown in export dialog device selector.

---

## 6. ViewportBuilder Icon Propagation

### Decision
Create centralized `load_app_icon() -> Arc<egui::IconData>` function in `src/ui/app.rs`, call once during app initialization, and apply to:
1. Main window `ViewportBuilder` in `main.rs` before `eframe::run_native`.
2. All secondary OS dialog viewports created by `rfd` file dialogs (via `eframe::App::update` context).

### Rationale
- `Arc<egui::IconData>` allows sharing icon across all viewports without re-decoding PNG for each dialog.
- `ViewportBuilder::with_icon` applies icon to window decorations (title bar icon on Windows/Linux, dock icon on macOS).
- Native file dialogs from `rfd` create new OS windows that inherit default system icon unless explicitly set via egui context.

### Implementation Pattern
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

### Alternatives Considered
- Decode PNG for each viewport: Rejected because it wastes CPU cycles and memory decoding identical image multiple times.
- Store icon as global static: Rejected because `Arc` provides cleaner ownership semantics and avoids `unsafe` or `lazy_static` macros.
