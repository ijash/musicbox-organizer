use crate::models::{
    Device, ExportTargetMode, default_export_device_subpath, default_export_directory_string,
};
use crate::services::{
    ExportConflictPolicy, ExportPlanEntry, PathValidationStatus, build_export_plan,
    create_device_manager, execute_export_plan, resolve_device_destination, scan_export_conflicts,
    validate_export_destination,
};
use crate::ui::ExportProgressMessage;
use crate::ui::app::MusicBoxApp;
use crate::ui::config;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

/// cite: data-model.md ExportPanelState.show_conflict_dialog, ExportPanelState.pending_conflict_target,
/// ExportPanelState.pending_conflict_mode, ExportPanelState.pending_conflict_files, ExportPanelState.pending_export_plan
#[derive(Debug, Clone)]
pub struct ExportPanelState {
    pub is_open: bool,
    pub focus_requested: bool,
    pub export_mode: ExportTargetMode,
    pub available_devices: Vec<Device>,
    pub selected_device_id: Option<String>,
    pub subpath: String,
    pub directory_path: String,
    pub path_validation_error: Option<String>,
    pub reformat_enabled: bool,
    pub show_export_confirm: bool,
    pub show_reformat_confirm: bool,
    pub reformat_ack_checkbox: bool,
    pub show_conflict_dialog: bool,
    pub pending_conflict_target: Option<PathBuf>,
    pub pending_conflict_mode: Option<ExportTargetMode>,
    pub pending_conflict_files: Vec<PathBuf>,
    pub pending_export_plan: Vec<ExportPlanEntry>,
    pub is_exporting: bool,
    pub export_progress: f32,
    pub export_status: String,
    pub last_viewport_height: f32,
}

impl Default for ExportPanelState {
    fn default() -> Self {
        Self {
            is_open: false,
            focus_requested: false,
            export_mode: ExportTargetMode::default(),
            available_devices: Vec::new(),
            selected_device_id: None,
            subpath: default_export_device_subpath(),
            directory_path: default_export_directory_string(),
            path_validation_error: None,
            reformat_enabled: false,
            show_export_confirm: false,
            show_reformat_confirm: false,
            reformat_ack_checkbox: false,
            show_conflict_dialog: false,
            pending_conflict_target: None,
            pending_conflict_mode: None,
            pending_conflict_files: Vec::new(),
            pending_export_plan: Vec::new(),
            is_exporting: false,
            export_progress: 0.0,
            export_status: String::new(),
            last_viewport_height: 0.0,
        }
    }
}

impl ExportPanelState {
    pub fn clear_pending_conflict(&mut self) {
        self.show_conflict_dialog = false;
        self.pending_conflict_target = None;
        self.pending_conflict_mode = None;
        self.pending_conflict_files.clear();
        self.pending_export_plan.clear();
    }
}

pub fn render_export_panel(app: &mut MusicBoxApp, ui: &mut egui::Ui) {
    if !app.export_panel.is_exporting {
        return;
    }

    ui.horizontal_wrapped(|ui| {
        ui.add(egui::ProgressBar::new(app.export_panel.export_progress).show_percentage());
        ui.label(&app.export_panel.export_status);
    });
}

pub fn render_export_confirm_dialog(app: &mut MusicBoxApp, ctx: &egui::Context) {
    if !app.export_panel.show_export_confirm {
        return;
    }

    let is_reformat = app.export_panel.reformat_enabled;
    let title = if is_reformat {
        "⚠️ Warning: Destructive Action - Reformat Media"
    } else {
        "Confirm Export to Removable Media"
    };

    let parent_rect = ctx.input(|i| i.viewport().outer_rect).unwrap_or_else(|| {
        egui::Rect::from_min_size(egui::pos2(100.0, 100.0), egui::Vec2::new(960.0, 680.0))
    });
    let config = config::load_config();
    let dialog_size = if is_reformat {
        config.dialog.to_vec2_confirm_normal()
    } else {
        config.dialog.to_vec2()
    };
    let pos = parent_rect.center() - dialog_size / 2.0;

    let viewport_id = egui::ViewportId::from_hash_of("export_media_confirm_viewport");
    let icon = crate::ui::app::load_app_icon();
    ctx.show_viewport_immediate(
        viewport_id,
        egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size(dialog_size)
            .with_position(pos)
            .with_resizable(false)
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_icon(icon),
        |ctx, _class| {
            if ctx.input(|i| i.viewport().close_requested()) {
                app.export_panel.show_export_confirm = false;
                app.export_panel.show_reformat_confirm = false;
            }
            render_export_confirm_contents(app, ctx);
            if !app.export_panel.show_export_confirm {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        },
    );
}

pub fn render_export_confirm_contents(app: &mut MusicBoxApp, ctx: &egui::Context) {
    let config = config::load_config();
    let (dev_name, mount_path) = match app.export_panel.selected_device_id.as_ref().and_then(|id| {
        app.export_panel
            .available_devices
            .iter()
            .find(|d| &d.id == id)
    }) {
        Some(d) => (
            d.name.clone(),
            d.mount_point
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "-".to_string()),
        ),
        None => ("Unknown Device".to_string(), "-".to_string()),
    };
    let track_count = app.project.tracks.len();
    let subpath = app.export_panel.subpath.clone();
    let is_reformat = app.export_panel.reformat_enabled;

    egui::CentralPanel::default().show(ctx, |ui| {
        ui.vertical(|ui| {
            if is_reformat {
                ui.colored_label(
                    egui::Color32::RED,
                    egui::RichText::new("⚠️ DESTRUCTIVE ACTION WARNING").strong(),
                );
                ui.add_space(config.spacing.padding_y);
                ui.colored_label(
                    egui::Color32::RED,
                    egui::RichText::new(format!(
                        "ALL DATA ON {} ({}) WILL BE ERASED!",
                        dev_name, mount_path
                    ))
                    .small(),
                );
                ui.add_space(config.spacing.item_spacing_y);
            }

            ui.group(|ui| {
                ui.set_width(ui.available_width());
                ui.label(format!("Target Device: {}", dev_name));
                ui.label(format!("Mount Path: {}", mount_path));
                ui.label(format!(
                    "Tracks to Export: {}  |  Subpath: /{}",
                    track_count, subpath
                ));
            });

            ui.add_space(config.spacing.item_spacing_y);

            if is_reformat {
                ui.checkbox(
                    &mut app.export_panel.reformat_ack_checkbox,
                    egui::RichText::new("I understand all data on this drive will be erased")
                        .color(egui::Color32::RED)
                        .strong(),
                );
                ui.add_space(config.spacing.logo_spacing);
            }

            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    app.export_panel.show_export_confirm = false;
                    app.export_panel.show_reformat_confirm = false;
                }

                if is_reformat {
                    let can_reformat = app.export_panel.reformat_ack_checkbox;
                    let btn = ui.add_enabled(
                        can_reformat,
                        egui::Button::new(
                            egui::RichText::new("Erase, Format & Export")
                                .color(egui::Color32::WHITE),
                        )
                        .fill(if can_reformat {
                            config.color.status_error()
                        } else {
                            egui::Color32::DARK_GRAY
                        }),
                    );
                    if btn.clicked() {
                        app.export_panel.show_export_confirm = false;
                        app.export_panel.show_reformat_confirm = false;
                        app.export_panel.is_open = false;
                        start_export(app);
                    }
                } else if ui.button("Confirm Export").clicked() {
                    app.export_panel.show_export_confirm = false;
                    app.export_panel.is_open = false;
                    prepare_export_or_prompt_conflict(app);
                }
            });
        });
    });
}

/// Renders the single export-level conflict dialog when existing `mbx_*.mp3` files are detected.
pub fn render_export_conflict_dialog(app: &mut MusicBoxApp, ctx: &egui::Context) {
    if !app.export_panel.show_conflict_dialog {
        return;
    }

    let parent_rect = ctx.input(|i| i.viewport().outer_rect).unwrap_or_else(|| {
        egui::Rect::from_min_size(egui::pos2(100.0, 100.0), egui::Vec2::new(960.0, 680.0))
    });
    let config = config::load_config();
    let dialog_size = config.dialog.to_vec2_confirm_normal();
    let pos = parent_rect.center() - dialog_size / 2.0;

    let viewport_id = egui::ViewportId::from_hash_of("export_conflict_confirm_viewport");
    let icon = crate::ui::app::load_app_icon();
    ctx.show_viewport_immediate(
        viewport_id,
        egui::ViewportBuilder::default()
            .with_title("Existing Exported Files Found")
            .with_inner_size(dialog_size)
            .with_position(pos)
            .with_resizable(false)
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_icon(icon),
        |ctx, _class| {
            if ctx.input(|i| i.viewport().close_requested()) {
                app.export_panel.clear_pending_conflict();
                app.status_message = "Export cancelled".to_string();
            }
            render_export_conflict_contents(app, ctx);
            if !app.export_panel.show_conflict_dialog {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        },
    );
}

/// Panel contents for the single export-level conflict notice (testable headlessly with `egui_kittest`).
pub fn render_export_conflict_contents(app: &mut MusicBoxApp, ctx: &egui::Context) {
    let config = config::load_config();
    let existing_count = app.export_panel.pending_conflict_files.len();
    let target_display = app
        .export_panel
        .pending_conflict_target
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "-".to_string());

    egui::CentralPanel::default().show(ctx, |ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(format!(
                    "Found {} existing mbx_*.mp3 file(s) in destination.",
                    existing_count
                ))
                .strong(),
            );
            ui.add_space(config.spacing.padding_y);
            ui.label(format!("Destination: {}", target_display));
            ui.add_space(config.spacing.item_spacing_y);
            ui.group(|ui| {
                ui.set_width(ui.available_width());
                ui.label("Overwrite: remove existing mbx_*.mp3 files and write the new playlist. Other files stay untouched.");
                ui.label("Skip: keep existing files and skip tracks whose filename already exists.");
                ui.label("Cancel: stop export without changing any files.");
            });
            ui.add_space(config.spacing.group_spacing);

            ui.horizontal(|ui| {
                if ui.button("Overwrite").clicked() {
                    confirm_conflict_resolution(app, ExportConflictPolicy::Overwrite);
                }
                if ui.button("Skip").clicked() {
                    confirm_conflict_resolution(app, ExportConflictPolicy::Skip);
                }
                if ui.button("Cancel").clicked() {
                    app.export_panel.clear_pending_conflict();
                    app.status_message = "Export cancelled".to_string();
                }
            });
        });
    });
}

fn confirm_conflict_resolution(app: &mut MusicBoxApp, policy: ExportConflictPolicy) {
    let target_dir = app.export_panel.pending_conflict_target.take();
    let mode = app
        .export_panel
        .pending_conflict_mode
        .take()
        .unwrap_or(app.export_panel.export_mode);
    let plan = std::mem::take(&mut app.export_panel.pending_export_plan);
    app.export_panel.pending_conflict_files.clear();
    app.export_panel.show_conflict_dialog = false;

    if let Some(dir) = target_dir {
        spawn_plan_export_worker(app, plan, dir, mode, policy);
    }
}

/// Preflights the export plan, validates destination, scans for existing `mbx_*.mp3` files,
/// and either opens ONE conflict modal or launches export directly.
pub fn prepare_export_or_prompt_conflict(app: &mut MusicBoxApp) {
    let plan = match build_export_plan(&app.project.tracks) {
        Ok(p) => p,
        Err(msg) => {
            app.export_panel.path_validation_error = Some(msg.clone());
            app.status_message = msg;
            return;
        }
    };

    let mode = app.export_panel.export_mode;
    let target_dir = match mode {
        ExportTargetMode::Directory => PathBuf::from(app.export_panel.directory_path.trim()),
        ExportTargetMode::RemovableDrive => {
            let dev = match app.export_panel.selected_device_id.as_ref().and_then(|id| {
                app.export_panel
                    .available_devices
                    .iter()
                    .find(|d| &d.id == id)
            }) {
                Some(d) => d.clone(),
                None => return,
            };
            let mount_point = match &dev.mount_point {
                Some(m) => m.clone(),
                None => {
                    app.status_message = format!("Device {} has no mount point", dev.name);
                    return;
                }
            };
            match resolve_device_destination(&mount_point, &app.export_panel.subpath) {
                Ok(p) => p,
                Err(e) => {
                    app.export_panel.path_validation_error = Some(e.clone());
                    app.status_message = e;
                    return;
                }
            }
        }
    };

    let source_refs: Vec<&Path> = plan.iter().map(|e| e.source_path.as_path()).collect();
    if let PathValidationStatus::Invalid(msg) =
        validate_export_destination(&target_dir, &source_refs, mode)
    {
        app.export_panel.path_validation_error = Some(msg.clone());
        app.status_message = msg;
        return;
    }

    let conflicts = match scan_export_conflicts(&target_dir, &plan) {
        Ok(scan) => scan,
        Err(e) => {
            let msg = format!("Cannot scan destination: {}", e);
            app.export_panel.path_validation_error = Some(msg.clone());
            app.status_message = msg;
            return;
        }
    };

    app.export_panel.is_open = false;

    if conflicts.has_conflicts() {
        app.export_panel.pending_conflict_target = Some(target_dir);
        app.export_panel.pending_conflict_mode = Some(mode);
        app.export_panel.pending_conflict_files = conflicts.existing_mbx_files;
        app.export_panel.pending_export_plan = plan;
        app.export_panel.show_conflict_dialog = true;
        return;
    }

    spawn_plan_export_worker(app, plan, target_dir, mode, ExportConflictPolicy::Overwrite);
}

fn spawn_plan_export_worker(
    app: &mut MusicBoxApp,
    plan: Vec<ExportPlanEntry>,
    target_dir: PathBuf,
    mode: ExportTargetMode,
    policy: ExportConflictPolicy,
) {
    let (tx, rx) = mpsc::channel();
    app.export_rx = Some(rx);
    app.export_panel.is_exporting = true;
    app.export_panel.export_progress = 0.0;
    app.export_panel.export_status = "Preparing export...".to_string();

    thread::spawn(move || {
        let total = plan.len();
        let _ = tx.send(ExportProgressMessage::Started {
            total_tracks: total,
        });

        match execute_export_plan(&plan, &target_dir, mode, policy, |current, total, name| {
            let _ = tx.send(ExportProgressMessage::Step {
                current,
                total,
                filename: name.to_string(),
            });
        }) {
            Ok(report) => {
                let _ = tx.send(ExportProgressMessage::Finished {
                    total_bytes: report.total_bytes,
                    files_written: report.files_written,
                    files_skipped: report.files_skipped,
                });
            }
            Err(e) => {
                let _ = tx.send(ExportProgressMessage::Failed(e.to_string()));
            }
        }
    });
}

pub fn scan_devices(app: &mut MusicBoxApp) {
    let mgr = create_device_manager();
    match mgr.enumerate_devices() {
        Ok(devices) => {
            app.export_panel.available_devices = devices;
            if let Some(first) = app.export_panel.available_devices.first() {
                app.export_panel.selected_device_id = Some(first.id.clone());
            } else {
                app.export_panel.selected_device_id = None;
            }
        }
        Err(e) => {
            app.status_message = format!("Device scan failed: {}", e);
        }
    }
}

pub fn start_export(app: &mut MusicBoxApp) {
    if !app.export_panel.reformat_enabled {
        prepare_export_or_prompt_conflict(app);
        return;
    }

    let plan = match build_export_plan(&app.project.tracks) {
        Ok(p) => p,
        Err(msg) => {
            app.export_panel.path_validation_error = Some(msg.clone());
            app.status_message = msg;
            return;
        }
    };

    let dev = match app.export_panel.selected_device_id.as_ref().and_then(|id| {
        app.export_panel
            .available_devices
            .iter()
            .find(|d| &d.id == id)
    }) {
        Some(d) => d.clone(),
        None => return,
    };

    let mount_point = match &dev.mount_point {
        Some(m) => m.clone(),
        None => {
            app.status_message = format!("Device {} has no mount point", dev.name);
            return;
        }
    };

    let target_dir = match resolve_device_destination(&mount_point, &app.export_panel.subpath) {
        Ok(p) => p,
        Err(e) => {
            app.export_panel.path_validation_error = Some(e.clone());
            app.status_message = e;
            return;
        }
    };

    let source_refs: Vec<&Path> = plan.iter().map(|e| e.source_path.as_path()).collect();
    if let PathValidationStatus::Invalid(msg) =
        validate_export_destination(&target_dir, &source_refs, ExportTargetMode::RemovableDrive)
    {
        app.export_panel.path_validation_error = Some(msg.clone());
        app.status_message = msg;
        return;
    }

    let (tx, rx) = mpsc::channel();
    app.export_rx = Some(rx);
    app.export_panel.is_exporting = true;
    app.export_panel.export_progress = 0.0;
    app.export_panel.export_status = "Preparing export...".to_string();

    thread::spawn(move || {
        let total = plan.len();
        let _ = tx.send(ExportProgressMessage::Started {
            total_tracks: total,
        });

        let mgr = create_device_manager();
        if let Err(e) = mgr.format_device(&dev.id, dev.filesystem) {
            let _ = tx.send(ExportProgressMessage::Failed(format!(
                "Reformat failed: {}",
                e
            )));
            return;
        }

        match execute_export_plan(
            &plan,
            &target_dir,
            ExportTargetMode::RemovableDrive,
            ExportConflictPolicy::Overwrite,
            |current, total, name| {
                let _ = tx.send(ExportProgressMessage::Step {
                    current,
                    total,
                    filename: name.to_string(),
                });
            },
        ) {
            Ok(report) => {
                let _ = tx.send(ExportProgressMessage::Finished {
                    total_bytes: report.total_bytes,
                    files_written: report.files_written,
                    files_skipped: report.files_skipped,
                });
            }
            Err(e) => {
                let _ = tx.send(ExportProgressMessage::Failed(e.to_string()));
            }
        }
    });
}

pub fn start_directory_export(app: &mut MusicBoxApp) {
    app.export_panel.export_mode = ExportTargetMode::Directory;
    prepare_export_or_prompt_conflict(app);
}
