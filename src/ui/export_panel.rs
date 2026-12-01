use crate::models::{
    Device, ExportTargetMode, default_export_device_subpath, default_export_directory_string,
};
use crate::services::{
    PathValidationStatus, create_device_manager, resolve_device_destination,
    validate_export_destination,
};
use crate::ui::ExportProgressMessage;
use crate::ui::app::MusicBoxApp;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

/// cite: data-model.md: ExportPanelState.selected_device_id, data-model.md: ExportPanelState.show_reformat_confirm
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
            is_exporting: false,
            export_progress: 0.0,
            export_status: String::new(),
            last_viewport_height: 0.0,
        }
    }
}

pub fn render_export_panel(app: &mut MusicBoxApp, ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        if ui.button("Export").clicked() {
            if app.export_panel.is_open {
                app.export_panel.focus_requested = true;
            } else {
                app.export_panel.is_open = true;
                crate::ui::export_dialog::refresh_path_validation(app);
            }
        }

        if app.export_panel.is_exporting {
            ui.add(egui::ProgressBar::new(app.export_panel.export_progress).show_percentage());
            ui.label(&app.export_panel.export_status);
        }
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
        egui::Rect::from_min_size(egui::pos2(100.0, 100.0), egui::vec2(960.0, 680.0))
    });
    let dialog_size = if is_reformat {
        egui::vec2(360.0, 210.0)
    } else {
        egui::vec2(340.0, 118.0)
    };
    let pos = parent_rect.center() - dialog_size / 2.0;

    let viewport_id = egui::ViewportId::from_hash_of("export_media_confirm_viewport");
    ctx.show_viewport_immediate(
        viewport_id,
        egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size(dialog_size)
            .with_position(pos)
            .with_resizable(false)
            .with_maximize_button(false)
            .with_minimize_button(false),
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
                ui.add_space(2.0);
                ui.colored_label(
                    egui::Color32::RED,
                    egui::RichText::new(format!(
                        "ALL DATA ON {} ({}) WILL BE ERASED!",
                        dev_name, mount_path
                    ))
                    .small(),
                );
                ui.add_space(4.0);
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

            ui.add_space(4.0);

            if is_reformat {
                ui.checkbox(
                    &mut app.export_panel.reformat_ack_checkbox,
                    egui::RichText::new("I understand all data on this drive will be erased")
                        .color(egui::Color32::RED)
                        .strong(),
                );
                ui.add_space(6.0);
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
                            egui::Color32::from_rgb(180, 40, 40)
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
                } else {
                    if ui.button("Confirm Export").clicked() {
                        app.export_panel.show_export_confirm = false;
                        app.export_panel.is_open = false;
                        start_export(app);
                    }
                }
            });
        });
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
            app.status_message = format!(
                "Found {} removable device(s)",
                app.export_panel.available_devices.len()
            );
        }
        Err(e) => {
            app.status_message = format!("Device scan failed: {}", e);
        }
    }
}

pub fn start_export(app: &mut MusicBoxApp) {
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

    let source_paths: Vec<PathBuf> = app
        .project
        .tracks
        .iter()
        .map(|t| PathBuf::from(&t.file_path))
        .collect();
    let source_refs: Vec<&Path> = source_paths.iter().map(|p| p.as_path()).collect();
    if let PathValidationStatus::Invalid(msg) =
        validate_export_destination(&target_dir, &source_refs, ExportTargetMode::RemovableDrive)
    {
        app.export_panel.path_validation_error = Some(msg.clone());
        app.status_message = msg;
        return;
    }

    let tracks = app.project.tracks.clone();
    let reformat = app.export_panel.reformat_enabled;
    let (tx, rx) = mpsc::channel();
    app.export_rx = Some(rx);
    app.export_panel.is_exporting = true;
    app.export_panel.export_progress = 0.0;
    app.export_panel.export_status = "Preparing export...".to_string();

    thread::spawn(move || {
        let total = tracks.len();
        let _ = tx.send(ExportProgressMessage::Started {
            total_tracks: total,
        });

        if reformat {
            let mgr = create_device_manager();
            if let Err(e) = mgr.format_device(&dev.id, dev.filesystem) {
                let _ = tx.send(ExportProgressMessage::Failed(format!(
                    "Reformat failed: {}",
                    e
                )));
                return;
            }
        }

        copy_tracks_to_dir(&tracks, &target_dir, &tx);
    });
}

pub fn start_directory_export(app: &mut MusicBoxApp) {
    let target_dir = PathBuf::from(app.export_panel.directory_path.trim());
    let source_paths: Vec<PathBuf> = app
        .project
        .tracks
        .iter()
        .map(|t| PathBuf::from(&t.file_path))
        .collect();
    let source_refs: Vec<&Path> = source_paths.iter().map(|p| p.as_path()).collect();
    if let PathValidationStatus::Invalid(msg) =
        validate_export_destination(&target_dir, &source_refs, ExportTargetMode::Directory)
    {
        app.export_panel.path_validation_error = Some(msg.clone());
        app.status_message = msg;
        return;
    }

    let tracks = app.project.tracks.clone();
    let (tx, rx) = mpsc::channel();
    app.export_rx = Some(rx);
    app.export_panel.is_exporting = true;
    app.export_panel.export_progress = 0.0;
    app.export_panel.export_status = "Preparing export...".to_string();

    thread::spawn(move || {
        let total = tracks.len();
        let _ = tx.send(ExportProgressMessage::Started {
            total_tracks: total,
        });
        copy_tracks_to_dir(&tracks, &target_dir, &tx);
    });
}

fn copy_tracks_to_dir(
    tracks: &[crate::models::ProjectTrack],
    target_dir: &Path,
    tx: &mpsc::Sender<ExportProgressMessage>,
) {
    let total = tracks.len();
    if !target_dir.exists()
        && let Err(e) = std::fs::create_dir_all(target_dir)
    {
        let _ = tx.send(ExportProgressMessage::Failed(format!(
            "Create dir error: {}",
            e
        )));
        return;
    }

    let mut total_bytes = 0u64;
    for (i, track) in tracks.iter().enumerate() {
        let export_name = crate::ui::playlist_table::get_export_filename(track);
        let _ = tx.send(ExportProgressMessage::Step {
            current: i + 1,
            total,
            filename: export_name.clone(),
        });

        let dest = target_dir.join(&export_name);
        match std::fs::copy(&track.file_path, &dest) {
            Ok(bytes) => total_bytes += bytes,
            Err(e) => {
                let _ = tx.send(ExportProgressMessage::Failed(format!(
                    "Export error on {}: {}",
                    track.file_path, e
                )));
                return;
            }
        }
    }

    let _ = tx.send(ExportProgressMessage::Finished { total_bytes });
}
