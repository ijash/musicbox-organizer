# Research: Custom Export Location & Dedicated Export Dialog

## 1. OS-Specific Downloads Fallback Resolution (Zero New Dependencies)

- **Decision**: Resolve `{$USER_HOME}/Downloads/musicbox_export` using standard library environment variables (`HOME` on Unix/macOS, `USERPROFILE` on Windows) with fallback to `std::env::current_dir()` if unset.
- **Rationale**: Preserves Constitution Principle I (< 20 MB binary ceiling, minimalist dependencies) and avoids adding `dirs`/`directories` crates for a single path lookup.
- **Alternatives Considered**: Adding `dirs` crate — rejected because `std::env::var_os` covers Linux, macOS, and Windows in 6 lines with zero binary overhead.

## 2. Live & Pre-Export Write Permission Validation

- **Decision**: Walk up from the target path to the nearest existing ancestor directory (`target` itself if it exists, otherwise its parent chain). Verify the ancestor is a directory, not marked `readonly()`, and passes a non-destructive write check (attempting to create and immediately remove a uniquely named probe file `.musicbox_write_probe_<pid>` inside `cfg(not(test))` or via `OpenOptions::create_new` + `remove_file`).
- **Rationale**: Default `{$USER_HOME}/Downloads/musicbox_export` may not exist yet before the first export. Checking the nearest existing ancestor avoids false-positive permission errors while catching read-only mounts, root-owned directories, and invalid paths before any export starts. Immediately removing the probe file satisfies Constitution Principle IV (zero temp files left behind).
- **Alternatives Considered**: Checking `Permissions::readonly()` alone — rejected because on Linux/macOS a directory with `0555` or ACL restrictions or a read-only FAT32 mount may not report `readonly()` accurately across all filesystems without a write probe.

## 3. Separate OS Window Architecture (`egui::ViewportId`)

- **Decision**: Render the Export dialog in a dedicated OS child window using `ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("export_dialog_viewport"), ...)` from `eframe::App::update`, matching the existing pattern in `src/ui/export_catalog_dialog.rs` and `src/ui/export_panel.rs`.
- **Rationale**: Satisfies the explicit requirement that the Export dialog spawns in a new OS window rather than inside the main app window, and works headlessly in `egui_kittest` by testing the dialog's inner content renderer directly as well as full-app click-to-open state.
- **Alternatives Considered**: In-app `egui::Window::new(...)` — rejected because the user explicitly requested a separate OS window outside the app window.

## 4. Decoupling `ExportService` for Dual-Mode Targets

- **Decision**: Add `ExportTargetMode` (`RemovableDrive`, `Directory`) to `ExportJob` (defaulting to `RemovableDrive` for backwards compatibility with existing tests and CLI). When `target_mode == ExportTargetMode::Directory`, `ExportService::export` skips `device_manager.check_removable`, `device_manager.is_sufficient_space`, and `format_device` (explicitly rejecting `reformat_enabled == true`), and instead runs shared path safety + permission validation before copying tracks.
- **Rationale**: Keeps `ExportService` as the single source of truth for `XXYY-<slug>.mp3` copy semantics and progress tracking while allowing `Directory` exports without a connected removable drive.
- **Alternatives Considered**: Creating a separate `DirectoryExportService` — rejected per Constitution Principle VIII (DRY & KISS) since file naming, copying, and progress reporting are identical.
