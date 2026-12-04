use crate::models::{
    Device, ExportJob, ExportTargetMode, FileSystem, Track, UserPreferences,
    default_export_device_subpath,
};
use crate::services::{
    DeviceManager, ExportService, PathValidationStatus, resolve_device_destination,
    validate_export_destination, validate_removable_subpath,
};
use crate::ui::app::MusicBoxApp;
use crate::ui::config;
use crate::ui::warnings::ReformatWarningDialog;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

/// Export Dialog Controller
/// cite: contracts/export-dialog-ui.md, spec.md FR-001, FR-002, FR-012, SC-001, SC-008
pub struct ExportDialog {
    pub devices: Vec<Device>,
    pub selected_device_id: Option<String>,
    pub is_loading: bool,
    pub reformat_enabled: bool,
    pub selected_filesystem: FileSystem,
    pub export_subpath: PathBuf,
    pub warning_dialog: Option<ReformatWarningDialog>,
    pub current_job: Option<ExportJob>,
    pub last_viewport_height: f32,
}

impl Default for ExportDialog {
    fn default() -> Self {
        Self::new()
    }
}

impl ExportDialog {
    pub fn new() -> Self {
        Self {
            devices: Vec::new(),
            selected_device_id: None,
            is_loading: false,
            reformat_enabled: false,
            selected_filesystem: FileSystem::FAT32,
            export_subpath: PathBuf::from("/"),
            warning_dialog: None,
            current_job: None,
            last_viewport_height: 0.0,
        }
    }

    /// Refresh connected removable devices list
    pub fn refresh_devices(&mut self, manager: &dyn DeviceManager) -> Result<(), Box<dyn Error>> {
        self.is_loading = true;
        let devices = manager.enumerate_devices()?;
        self.devices = devices;
        self.is_loading = false;

        // Reset selected device if no longer connected
        if let Some(id) = &self.selected_device_id
            && !self.devices.iter().any(|d| &d.id == id)
        {
            self.selected_device_id = None;
        }

        // Auto-select first device if available and none selected
        if self.selected_device_id.is_none() && !self.devices.is_empty() {
            self.selected_device_id = Some(self.devices[0].id.clone());
        }

        Ok(())
    }

    pub fn selected_device(&self) -> Option<&Device> {
        self.selected_device_id
            .as_ref()
            .and_then(|id| self.devices.iter().find(|d| &d.id == id))
    }

    /// Select device by ID
    pub fn select_device(&mut self, device_id: String) {
        if self.devices.iter().any(|d| d.id == device_id) {
            self.selected_device_id = Some(device_id);
        }
    }

    /// Set reformat checkbox state
    pub fn set_reformat(&mut self, enabled: bool) {
        self.reformat_enabled = enabled;
    }

    /// Empty state message when no removable devices detected
    pub fn empty_state_message(&self) -> &'static str {
        "No removable devices detected. Connect a USB drive or SD card to proceed."
    }

    /// Check if export button can be triggered
    pub fn can_export(&self) -> bool {
        self.selected_device().is_some()
    }

    /// Trigger export initiation (shows warning dialog if reformat checked)
    pub fn trigger_export(&mut self, tracks: Vec<Track>) -> Result<(), String> {
        let (device_id, device_name, capacity_bytes) = {
            let device = self.selected_device().ok_or("No device selected")?;
            (
                device.id.clone(),
                device.name.clone(),
                device.capacity_bytes,
            )
        };

        if self.reformat_enabled {
            self.warning_dialog = Some(ReformatWarningDialog::new(device_name, capacity_bytes));
            let job = ExportJob::new(device_id, tracks, true)?;
            self.current_job = Some(job);
            Ok(())
        } else {
            let job = ExportJob::new(device_id, tracks, false)?;
            self.current_job = Some(job);
            Ok(())
        }
    }

    /// User confirms reformat warning modal
    pub fn confirm_reformat_warning(&mut self) {
        if let Some(warning) = &mut self.warning_dialog {
            warning.confirm();
            if let Some(job) = &mut self.current_job {
                job.reformat_confirmed = true;
            }
        }
    }

    /// User cancels reformat warning modal
    pub fn cancel_reformat_warning(&mut self) {
        if let Some(warning) = &mut self.warning_dialog {
            warning.cancel();
            if let Some(job) = &mut self.current_job {
                job.reformat_confirmed = false;
                job.status = crate::models::ExportStatus::PENDING;
            }
        }
    }

    /// Execute export using service
    pub fn execute_export(&mut self, export_service: &ExportService) -> Result<(), Box<dyn Error>> {
        let device = self.selected_device().ok_or("No device selected")?;
        let mount_path = device
            .mount_point
            .clone()
            .unwrap_or_else(|| PathBuf::from("/"));
        let dest = if self.export_subpath == Path::new("/") {
            mount_path
        } else {
            mount_path.join(&self.export_subpath)
        };

        if let Some(job) = &mut self.current_job {
            export_service.export(job, &dest)?;
        }
        Ok(())
    }
}

/// Text & RTF playlist summary export helper
pub fn export_text_and_rtf_summary(
    dest_folder: &Path,
    project: &crate::models::ProjectFile,
) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let service = crate::services::ExportConfigService::new();
    let selection = crate::models::ExportFormatSelection {
        txt: true,
        rtf: true,
    };
    service.export_playlist(dest_folder, &selection, project)
}

pub fn save_export_preferences(app: &MusicBoxApp) {
    if let Some(dir) = &app.preferences_dir {
        let mut prefs = UserPreferences::load_from_dir(dir);
        prefs.export_mode = app.export_panel.export_mode;
        prefs.export_device_subpath = app.export_panel.subpath.clone();
        prefs.export_directory_path = app.export_panel.directory_path.clone();
        let _ = prefs.save_to_dir(dir);
    }
}

pub fn refresh_path_validation(app: &mut MusicBoxApp) {
    let source_paths: Vec<PathBuf> = app
        .project
        .tracks
        .iter()
        .map(|t| PathBuf::from(&t.file_path))
        .collect();
    let source_refs: Vec<&Path> = source_paths.iter().map(|p| p.as_path()).collect();

    match app.export_panel.export_mode {
        ExportTargetMode::Directory => {
            let dest = PathBuf::from(app.export_panel.directory_path.trim());
            match validate_export_destination(&dest, &source_refs, ExportTargetMode::Directory) {
                PathValidationStatus::Valid => app.export_panel.path_validation_error = None,
                PathValidationStatus::Invalid(msg) => {
                    app.export_panel.path_validation_error = Some(msg);
                }
            }
        }
        ExportTargetMode::RemovableDrive => {
            if let Err(msg) = validate_removable_subpath(&app.export_panel.subpath) {
                app.export_panel.path_validation_error = Some(msg);
                return;
            }
            let mount_point = app
                .export_panel
                .selected_device_id
                .as_ref()
                .and_then(|id| {
                    app.export_panel
                        .available_devices
                        .iter()
                        .find(|d| &d.id == id)
                })
                .and_then(|d| d.mount_point.as_ref());

            if let Some(mount) = mount_point {
                match resolve_device_destination(mount, &app.export_panel.subpath) {
                    Ok(dest) => {
                        match validate_export_destination(
                            &dest,
                            &source_refs,
                            ExportTargetMode::RemovableDrive,
                        ) {
                            PathValidationStatus::Valid => {
                                app.export_panel.path_validation_error = None;
                            }
                            PathValidationStatus::Invalid(msg) => {
                                app.export_panel.path_validation_error = Some(msg);
                            }
                        }
                    }
                    Err(msg) => {
                        app.export_panel.path_validation_error = Some(msg);
                    }
                }
            } else {
                app.export_panel.path_validation_error = None;
            }
        }
    }
}

/// Apply result of native folder picker in Removable Drive mode.
/// Separated from `rfd` so headless `egui_kittest` tests can exercise both in-mount and out-of-mount paths.
pub fn apply_removable_browse_result(app: &mut MusicBoxApp, picked: Option<PathBuf>) {
    let Some(chosen) = picked else {
        return;
    };

    let mount_point = app
        .export_panel
        .selected_device_id
        .as_ref()
        .and_then(|id| {
            app.export_panel
                .available_devices
                .iter()
                .find(|d| &d.id == id)
        })
        .and_then(|d| d.mount_point.clone());

    let Some(mount) = mount_point else {
        return;
    };

    let mount_norm = fs::canonicalize(&mount).unwrap_or_else(|_| mount.clone());
    let chosen_norm = fs::canonicalize(&chosen).unwrap_or_else(|_| chosen.clone());

    if let Ok(rel) = chosen_norm.strip_prefix(&mount_norm) {
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        let trimmed = rel_str.trim_matches('/');
        app.export_panel.subpath = if trimmed.is_empty() {
            "/".to_string()
        } else {
            format!("/{}", trimmed)
        };
        app.export_panel.path_validation_error = None;
        refresh_path_validation(app);
        save_export_preferences(app);
    } else {
        if validate_removable_subpath(&app.export_panel.subpath).is_err()
            || app.export_panel.subpath.trim().is_empty()
        {
            app.export_panel.subpath = default_export_device_subpath();
        }
        app.export_panel.path_validation_error = Some(format!(
            "Selected folder '{}' is outside the selected drive's mount path ({})",
            chosen.display(),
            mount.display()
        ));
    }
}

/// Apply result of native folder picker in Directory mode.
pub fn apply_directory_browse_result(app: &mut MusicBoxApp, picked: Option<PathBuf>) {
    let Some(chosen) = picked else {
        return;
    };
    app.export_panel.directory_path = chosen.to_string_lossy().to_string();
    refresh_path_validation(app);
    save_export_preferences(app);
}

pub fn render_export_dialog_window(app: &mut MusicBoxApp, ctx: &egui::Context) {
    if !app.export_panel.is_open {
        return;
    }

    let config = config::load_config();
    let width = config.dialog.export_dialog_width;
    let initial_height = if app.export_panel.last_viewport_height > 0.0 {
        app.export_panel.last_viewport_height
    } else if app.export_panel.export_mode == ExportTargetMode::RemovableDrive {
        300.0
    } else {
        config.dialog.export_confirm_dialog_height_normal
    };
    let dialog_size = egui::Vec2::new(width, initial_height);

    let parent_rect = ctx.input(|i| i.viewport().outer_rect).unwrap_or_else(|| {
        egui::Rect::from_min_size(egui::pos2(100.0, 100.0), egui::vec2(960.0, 680.0))
    });
    let pos = parent_rect.center() - dialog_size / 2.0;

    let viewport_id = egui::ViewportId::from_hash_of("export_dialog_viewport");
    let icon = crate::ui::app::load_app_icon();
    ctx.show_viewport_immediate(
        viewport_id,
        egui::ViewportBuilder::default()
            .with_title("Export")
            .with_inner_size(dialog_size)
            .with_position(pos)
            .with_resizable(false)
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_icon(icon),
        |ctx, _class| {
            if ctx.input(|i| i.viewport().close_requested()) {
                app.export_panel.is_open = false;
                app.export_panel.focus_requested = false;
            }
            if app.export_panel.focus_requested {
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                app.export_panel.focus_requested = false;
            }
            render_export_dialog_contents(app, ctx, width);
            if !app.export_panel.is_open {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        },
    );
}

pub fn render_export_dialog_contents(app: &mut MusicBoxApp, ctx: &egui::Context, width: f32) {
    let config = config::load_config();
    let frame = egui::Frame::central_panel(&ctx.style());
    egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
        let content_res = ui.vertical(|ui| {
            ui.label("Export to");
            let prev_mode = app.export_panel.export_mode;
            let mode_label = match prev_mode {
                ExportTargetMode::RemovableDrive => "Removable Drive",
                ExportTargetMode::Directory => "Directory",
            };
            egui::ComboBox::from_id_salt("export_to_mode_combo")
                .width(180.0)
                .selected_text(mode_label)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut app.export_panel.export_mode,
                        ExportTargetMode::RemovableDrive,
                        "Removable Drive",
                    );
                    ui.selectable_value(
                        &mut app.export_panel.export_mode,
                        ExportTargetMode::Directory,
                        "Directory",
                    );
                });

            if app.export_panel.export_mode != prev_mode {
                app.export_panel.path_validation_error = None;
                refresh_path_validation(app);
                save_export_preferences(app);
            }

            ui.add_space(config.spacing.logo_spacing);

            match app.export_panel.export_mode {
                ExportTargetMode::RemovableDrive => {
                    ui.label(
                        egui::RichText::new(format!(
                            "Found {} removable drive(s)",
                            app.export_panel.available_devices.len()
                        ))
                        .italics(),
                    );
                    ui.add_space(config.spacing.item_spacing_y);

                    ui.label("Device");
                    let prev_dev = app.export_panel.selected_device_id.clone();
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("export_dialog_device_combo")
                            .width(170.0)
                            .selected_text(
                                app.export_panel
                                    .selected_device_id
                                    .as_ref()
                                    .and_then(|id| {
                                        app.export_panel
                                            .available_devices
                                            .iter()
                                            .find(|d| &d.id == id)
                                    })
                                    .map(|d| d.name.as_str())
                                    .unwrap_or("No device selected"),
                            )
                            .show_ui(ui, |ui| {
                                if app.export_panel.available_devices.is_empty() {
                                    ui.label("No removable devices found");
                                }
                                for dev in &app.export_panel.available_devices {
                                    ui.selectable_value(
                                        &mut app.export_panel.selected_device_id,
                                        Some(dev.id.clone()),
                                        &dev.name,
                                    );
                                }
                            });

                        if ui.button("Rescan Devices").clicked() {
                            crate::ui::export_panel::scan_devices(app);
                            refresh_path_validation(app);
                        }
                    });
                    if app.export_panel.selected_device_id != prev_dev {
                        refresh_path_validation(app);
                    }

                    ui.add_space(config.spacing.item_spacing_y);
                    ui.label("path");
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut app.export_panel.subpath)
                                .desired_width(190.0),
                        );
                        if resp.changed() {
                            refresh_path_validation(app);
                            save_export_preferences(app);
                        }

                        let has_mount = app
                            .export_panel
                            .selected_device_id
                            .as_ref()
                            .and_then(|id| {
                                app.export_panel
                                    .available_devices
                                    .iter()
                                    .find(|d| &d.id == id)
                            })
                            .and_then(|d| d.mount_point.as_ref())
                            .cloned();

                        if ui
                            .add_enabled(has_mount.is_some(), egui::Button::new("Browse"))
                            .clicked()
                            && let Some(mount) = has_mount
                        {
                            let picked = rfd::FileDialog::new().set_directory(mount).pick_folder();
                            apply_removable_browse_result(app, picked);
                        }
                    });

                    ui.add_space(config.spacing.logo_spacing);
                    ui.checkbox(&mut app.export_panel.reformat_enabled, "Reformat Media");

                    if app.export_panel.reformat_enabled {
                        ui.add_space(config.spacing.item_spacing_y);
                        ui.colored_label(
                            ui.visuals().warn_fg_color,
                            "Warning: all existing contents will be erased during export.",
                        );
                    }
                }
                ExportTargetMode::Directory => {
                    ui.label("path");
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut app.export_panel.directory_path)
                            .desired_width(ui.available_width()),
                    );
                    if resp.changed() {
                        refresh_path_validation(app);
                        save_export_preferences(app);
                    }

                    ui.add_space(config.spacing.item_spacing_y);
                    if ui.button("Browse").clicked() {
                        let start = PathBuf::from(app.export_panel.directory_path.trim());
                        let mut dialog = rfd::FileDialog::new();
                        if start.exists() {
                            dialog = dialog.set_directory(start);
                        } else if let Some(parent) = start.parent()
                            && parent.exists()
                        {
                            dialog = dialog.set_directory(parent);
                        }
                        let picked = dialog.pick_folder();
                        apply_directory_browse_result(app, picked);
                    }
                }
            }

            if let Some(err) = &app.export_panel.path_validation_error {
                ui.add_space(config.spacing.item_spacing_y);
                ui.colored_label(egui::Color32::RED, egui::RichText::new(err).small());
            }

            ui.add_space(config.spacing.group_spacing);

            let can_export = !app.export_panel.is_exporting
                && !app.project.tracks.is_empty()
                && app.export_panel.path_validation_error.is_none()
                && match app.export_panel.export_mode {
                    ExportTargetMode::RemovableDrive => {
                        app.export_panel.selected_device_id.is_some()
                    }
                    ExportTargetMode::Directory => true,
                };

            let export_btn = ui
                .vertical_centered_justified(|ui| {
                    ui.add_enabled(
                        can_export,
                        egui::Button::new("Export").min_size(egui::vec2(0.0, config.button.height)),
                    )
                })
                .inner;
            if export_btn.clicked() {
                match app.export_panel.export_mode {
                    ExportTargetMode::Directory => {
                        app.export_panel.is_open = false;
                        crate::ui::export_panel::start_directory_export(app);
                    }
                    ExportTargetMode::RemovableDrive => {
                        if app.export_panel.reformat_enabled {
                            app.export_panel.show_export_confirm = true;
                            app.export_panel.show_reformat_confirm = true;
                            app.export_panel.reformat_ack_checkbox = false;
                        } else {
                            app.export_panel.is_open = false;
                            crate::ui::export_panel::start_export(app);
                        }
                    }
                }
            }
        });

        let content_h = content_res.response.rect.height();
        let margin_y = frame.total_margin().sum().y;
        let target_h = (content_h + margin_y).ceil();
        if (app.export_panel.last_viewport_height - target_h).abs() > 1.0 {
            app.export_panel.last_viewport_height = target_h;
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                width, target_h,
            )));
            ctx.request_repaint();
        }
    });
}
