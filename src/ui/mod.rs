pub mod app;
pub mod audio_bar;
pub mod config;
pub mod dsp_dialog;
pub mod export_catalog_dialog;
pub mod export_dialog;
pub mod export_panel;
pub mod footer;
pub mod header;
pub mod playlist_table;
pub mod toolbar;
pub mod warnings;

pub use app::{MusicBoxApp, TableColumn, run_gui};
pub use config::load_config;
pub use dsp_dialog::{DspDialogState, render_dsp_dialog, render_dsp_dialog_contents};
pub use export_catalog_dialog::{
    ExportCatalogDialog, render_export_catalog_contents, render_export_catalog_dialog,
};
pub use export_dialog::{
    ExportDialog, apply_directory_browse_result, apply_removable_browse_result,
    refresh_path_validation, render_export_dialog_contents, render_export_dialog_window,
};
pub use export_panel::{
    ExportPanelState, prepare_export_or_prompt_conflict, render_export_confirm_contents,
    render_export_confirm_dialog, render_export_conflict_contents, render_export_conflict_dialog,
};
pub use warnings::ReformatWarningDialog;

#[derive(Debug, Clone)]
pub enum DspProgressMessage {
    Started {
        total_tracks: usize,
    },
    Step {
        current: usize,
        total: usize,
        filename: String,
    },
    Finished {
        succeeded: usize,
        failed: usize,
        errors: Vec<String>,
    },
    Failed(String),
}

#[derive(Debug, Clone)]
pub enum ExportProgressMessage {
    Started {
        total_tracks: usize,
    },
    Step {
        current: usize,
        total: usize,
        filename: String,
    },
    Finished {
        total_bytes: u64,
        files_written: usize,
        files_skipped: usize,
    },
    Failed(String),
}
