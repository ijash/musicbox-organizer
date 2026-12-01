use crate::ui::app::MusicBoxApp;
use crate::ui::config;

/// cite: data-model.md: MusicBoxApp.dark_mode
pub fn render_header(app: &mut MusicBoxApp, ui: &mut egui::Ui) {
    let config = config::load_config();
    ui.horizontal(|ui| {
        if let Some(texture) = app.get_logo_texture(ui.ctx()) {
            ui.image((texture.id(), config.logo.to_vec2()));
        }
        ui.heading("MusicBox Organizer");
        ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));

        ui.add_space(config.spacing.logo_spacing);
        let track_count = app.project.tracks.len();
        ui.label(format!(
            "{} track{}",
            track_count,
            if track_count == 1 { "" } else { "s" }
        ));

        ui.add_space(config.spacing.group_spacing);

        // Undo button
        let can_undo = app.session.can_undo();
        if ui
            .add_enabled(
                can_undo,
                egui::Button::new(format!("{} Undo", config.symbol.move_up)),
            )
            .clicked()
            && let Some(state) = app.session.undo_project(app.project.clone())
        {
            app.project = state;
            app.selected_track_indices.clear();
            app.editing_cell = None;
            app.status_message = "Undo applied".to_string();
        }

        // Redo button
        let can_redo = app.session.can_redo();
        if ui
            .add_enabled(
                can_redo,
                egui::Button::new(format!("{} Redo", config.symbol.move_down)),
            )
            .clicked()
            && let Some(state) = app.session.redo_project(app.project.clone())
        {
            app.project = state;
            app.selected_track_indices.clear();
            app.editing_cell = None;
            app.status_message = "Redo applied".to_string();
        }

        ui.add_space(config.spacing.group_spacing);

        // Theme toggle
        let theme_label = if app.dark_mode {
            format!("{} Light", config.symbol.theme_light)
        } else {
            format!("{} Dark", config.symbol.theme_dark)
        };
        if ui.button(theme_label).clicked() {
            app.dark_mode = !app.dark_mode;
        }
    });
}
