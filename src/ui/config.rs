//! UI configuration module
//!
//! Loads and caches the embedded TOML configuration file at compile time
//! using `include_str!` and parses it at runtime using the `toml` crate.
//! This keeps the app as a single standalone binary with no external
//! configuration file dependencies.

use std::sync::LazyLock;

/// Complete UI configuration with all sizing, spacing, font, color, symbol, and logo settings
#[derive(Debug, Clone, serde::Deserialize)]
pub struct UiConfig {
    pub window: WindowConfig,
    pub dialog: DialogConfig,
    pub panel: PanelConfig,
    pub spacing: SpacingConfig,
    pub font: FontConfig,
    pub button: ButtonConfig,
    pub table: TableConfig,
    pub logo: LogoConfig,
    pub symbol: SymbolConfig,
    pub color: ColorConfig,
}

/// Window sizing and positioning parameters
#[derive(Debug, Clone, serde::Deserialize)]
pub struct WindowConfig {
    pub initial_width: f32,
    pub initial_height: f32,
    pub min_width: f32,
    pub min_height: f32,
}

/// Dialog sizing parameters
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DialogConfig {
    pub export_dialog_width: f32,
    pub export_dialog_height: f32,
    pub export_confirm_dialog_width: f32,
    pub export_confirm_dialog_height_normal: f32,
    pub export_confirm_dialog_height_reformat: f32,
    pub export_catalog_dialog_width: f32,
    pub export_catalog_dialog_height_pdf: f32,
    pub export_catalog_dialog_height_text: f32,
    pub dsp_dialog_width: f32,
    pub dsp_dialog_height_normal: f32,
    pub dsp_dialog_height_processing: f32,
}

/// Panel margin and padding parameters
#[derive(Debug, Clone, serde::Deserialize)]
pub struct PanelConfig {
    pub default_margin: f32,
    pub horizontal_margin: f32,
    pub vertical_margin: f32,
    pub bar_panel_horizontal_margin: f32,
    pub bar_panel_vertical_margin: f32,
    pub central_panel_horizontal_margin: f32,
    pub central_panel_vertical_margin: f32,
}

/// Global and group spacing parameters
#[derive(Debug, Clone, serde::Deserialize)]
pub struct SpacingConfig {
    pub item_spacing_x: f32,
    pub item_spacing_y: f32,
    pub padding_x: f32,
    pub padding_y: f32,
    pub group_spacing: f32,
    pub logo_spacing: f32,
    pub export_catalog_content_spacing: f32,
}

/// Text rendering parameters
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FontConfig {
    pub default_size: f32,
    pub family: String,
}

/// Button appearance parameters
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ButtonConfig {
    pub height: f32,
}

/// Table layout parameters
#[derive(Debug, Clone, serde::Deserialize)]
pub struct TableConfig {
    pub row_height: f32,
    pub track_column_width: f32,
    pub filename_column_width: f32,
    pub title_column_width: f32,
    pub artist_column_width: f32,
    pub source_file_column_min_width: f32,
    pub cell_spacing_x: f32,
    pub cell_spacing_y: f32,
}

/// Logo display parameters
#[derive(Debug, Clone, serde::Deserialize)]
pub struct LogoConfig {
    pub width: f32,
    pub height: f32,
    pub asset_path: String,
}

/// Unicode glyph definitions for UI elements
#[derive(Debug, Clone, serde::Deserialize)]
pub struct SymbolConfig {
    pub folder_open: String,
    pub add_track: String,
    pub remove_track: String,
    pub move_up: String,
    pub move_down: String,
    pub undo: String,
    pub redo: String,
    pub audio_tools: String,
    pub open_folder: String,
    pub save: String,
    pub play: String,
    pub pause: String,
    pub stop: String,
    pub warning: String,
    pub theme_light: String,
    pub theme_dark: String,
    pub header_placeholder: String,
}

/// Theme and UI color definitions (stored as hex strings, converted to Color32 at runtime)
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ColorConfig {
    pub dark_bg: String,
    pub dark_panel: String,
    pub light_bg: String,
    pub light_panel: String,
    pub warning_badge: String,
    pub warning_text: String,
    pub status_success: String,
    pub status_error: String,
    pub status_warning: String,
}

/// Loads the embedded UI configuration at first access and caches it
///
/// # Panics
/// Panics if the embedded `ui_config.toml` file fails to parse
pub fn load_config() -> &'static UiConfig {
    static UI_CONFIG: LazyLock<UiConfig> = LazyLock::new(|| {
        let content = include_str!("../config/ui_config.toml");
        toml::from_str(content).expect("Failed to parse ui_config.toml")
    });
    &UI_CONFIG
}

// ============================================================================
// Helper methods for egui type conversions (orphan rule workaround)
// ============================================================================

impl WindowConfig {
    /// Convert window config to egui::Vec2 for initial size
    pub fn to_vec2(&self) -> egui::Vec2 {
        egui::Vec2::new(self.initial_width, self.initial_height)
    }

    /// Convert window config to egui::Vec2 for min size
    pub fn to_min_vec2(&self) -> egui::Vec2 {
        egui::Vec2::new(self.min_width, self.min_height)
    }
}

impl DialogConfig {
    /// Convert export dialog config to egui::Vec2
    pub fn to_vec2(&self) -> egui::Vec2 {
        egui::Vec2::new(self.export_dialog_width, self.export_dialog_height)
    }

    /// Convert export confirm dialog config to egui::Vec2 (normal mode)
    pub fn to_vec2_confirm_normal(&self) -> egui::Vec2 {
        egui::Vec2::new(
            self.export_confirm_dialog_width,
            self.export_confirm_dialog_height_normal,
        )
    }

    /// Convert export confirm dialog config to egui::Vec2 (reformat mode)
    pub fn to_vec2_confirm_reformat(&self) -> egui::Vec2 {
        egui::Vec2::new(
            self.export_confirm_dialog_width,
            self.export_confirm_dialog_height_reformat,
        )
    }

    /// Convert export catalog dialog config to egui::Vec2 (PDF)
    pub fn to_vec2_catalog_pdf(&self) -> egui::Vec2 {
        egui::Vec2::new(
            self.export_catalog_dialog_width,
            self.export_catalog_dialog_height_pdf,
        )
    }

    /// Convert export catalog dialog config to egui::Vec2 (text)
    pub fn to_vec2_catalog_text(&self) -> egui::Vec2 {
        egui::Vec2::new(
            self.export_catalog_dialog_width,
            self.export_catalog_dialog_height_text,
        )
    }

    /// Convert DSP dialog config to egui::Vec2 (normal)
    pub fn to_vec2_dsp_normal(&self) -> egui::Vec2 {
        egui::Vec2::new(self.dsp_dialog_width, self.dsp_dialog_height_normal)
    }

    /// Convert DSP dialog config to egui::Vec2 (processing)
    pub fn to_vec2_dsp_processing(&self) -> egui::Vec2 {
        egui::Vec2::new(self.dsp_dialog_width, self.dsp_dialog_height_processing)
    }
}

impl PanelConfig {
    /// Convert panel config to egui::Margin (egui 0.31 uses i8)
    pub fn to_margin(&self) -> egui::Margin {
        // symmetric(h, v) sets left+right=h, top+bottom=v
        // Convert f32 to i8 by rounding
        let h = self.default_margin as i8;
        let v = self.default_margin as i8;
        egui::Margin::symmetric(h, v)
    }

    /// Convert panel config to egui::Margin with separate horizontal/vertical (egui 0.31 uses i8)
    pub fn to_margin_hv(&self) -> egui::Margin {
        // symmetric(h, v) sets left+right=h, top+bottom=v
        // Convert f32 to i8 by rounding
        let h = self.horizontal_margin as i8;
        let v = self.vertical_margin as i8;
        egui::Margin::symmetric(h, v)
    }

    /// Convert panel config to egui::Margin for bar panels (egui 0.31 uses i8)
    pub fn to_margin_bar(&self) -> egui::Margin {
        // symmetric(h, v) sets left+right=h, top+bottom=v
        // Convert f32 to i8 by rounding
        let h = self.bar_panel_horizontal_margin as i8;
        let v = self.bar_panel_vertical_margin as i8;
        egui::Margin::symmetric(h, v)
    }

    /// Convert panel config to egui::Margin for central panels (egui 0.31 uses i8)
    pub fn to_margin_central(&self) -> egui::Margin {
        // symmetric(h, v) sets left+right=h, top+bottom=v
        // Convert f32 to i8 by rounding
        let h = self.central_panel_horizontal_margin as i8;
        let v = self.central_panel_vertical_margin as i8;
        egui::Margin::symmetric(h, v)
    }
}

impl SpacingConfig {
    /// Convert spacing config to egui::Vec2 for item_spacing
    pub fn to_vec2_item_spacing(&self) -> egui::Vec2 {
        egui::Vec2::new(self.item_spacing_x, self.item_spacing_y)
    }

    /// Convert spacing config to egui::Vec2 for button_padding
    pub fn to_vec2_button_padding(&self) -> egui::Vec2 {
        egui::Vec2::new(self.padding_x, self.padding_y)
    }

    /// Convert spacing config to egui::Margin for group (egui 0.31 uses i8)
    pub fn to_margin_group(&self) -> egui::Margin {
        let h = (self.group_spacing * 2.0) as i8;
        let v = (self.group_spacing * 2.0) as i8;
        egui::Margin::symmetric(h, v)
    }

    /// Convert spacing config to egui::Margin for logo (egui 0.31 uses i8)
    pub fn to_margin_logo(&self) -> egui::Margin {
        // Convert f32 to i8 by rounding
        let v = self.logo_spacing as i8;
        egui::Margin::symmetric(0, v)
    }

    /// Convert spacing config to egui::Margin for export catalog (egui 0.31 uses i8)
    pub fn to_margin_catalog(&self) -> egui::Margin {
        // Convert f32 to i8 by rounding
        let v = self.export_catalog_content_spacing as i8;
        egui::Margin::symmetric(0, v)
    }
}

impl ColorConfig {
    /// Parse hex color string to egui::Color32
    pub fn from_hex(hex: &str) -> egui::Color32 {
        let hex = hex.trim_start_matches('#');
        if hex.len() == 6 {
            let color = u32::from_str_radix(hex, 16).expect("Invalid hex color");
            let r = ((color >> 16) & 0xFF) as u8;
            let g = ((color >> 8) & 0xFF) as u8;
            let b = (color & 0xFF) as u8;
            egui::Color32::from_rgb(r, g, b)
        } else if hex.len() == 8 {
            let color = u32::from_str_radix(hex, 16).expect("Invalid hex color");
            let r = ((color >> 24) & 0xFF) as u8;
            let g = ((color >> 16) & 0xFF) as u8;
            let b = ((color >> 8) & 0xFF) as u8;
            let a = (color & 0xFF) as u8;
            egui::Color32::from_rgba_unmultiplied(r, g, b, a)
        } else {
            panic!(
                "Invalid hex color format: expected 6 or 8 hex digits, got {}",
                hex.len()
            );
        }
    }

    /// Get dark theme background color
    pub fn dark_bg(&self) -> egui::Color32 {
        Self::from_hex(&self.dark_bg)
    }

    /// Get dark theme panel color
    pub fn dark_panel(&self) -> egui::Color32 {
        Self::from_hex(&self.dark_panel)
    }

    /// Get light theme background color
    pub fn light_bg(&self) -> egui::Color32 {
        Self::from_hex(&self.light_bg)
    }

    /// Get light theme panel color
    pub fn light_panel(&self) -> egui::Color32 {
        Self::from_hex(&self.light_panel)
    }

    /// Get warning badge color
    pub fn warning_badge(&self) -> egui::Color32 {
        Self::from_hex(&self.warning_badge)
    }

    /// Get warning text color
    pub fn warning_text(&self) -> egui::Color32 {
        Self::from_hex(&self.warning_text)
    }

    /// Get success status color
    pub fn status_success(&self) -> egui::Color32 {
        Self::from_hex(&self.status_success)
    }

    /// Get error status color
    pub fn status_error(&self) -> egui::Color32 {
        Self::from_hex(&self.status_error)
    }

    /// Get warning status color
    pub fn status_warning(&self) -> egui::Color32 {
        Self::from_hex(&self.status_warning)
    }
}

impl FontConfig {
    /// Convert font config to egui::FontId
    pub fn to_font_id(&self) -> egui::FontId {
        let family = match self.family.trim() {
            "Proportional" => egui::FontFamily::Proportional,
            "Monospace" => egui::FontFamily::Monospace,
            _ => egui::FontFamily::Proportional,
        };
        egui::FontId::new(self.default_size, family)
    }
}

impl TableConfig {
    /// Convert table config to row height
    pub fn row_height(&self) -> f32 {
        self.row_height
    }
}

impl LogoConfig {
    /// Convert logo config to egui::Vec2
    pub fn to_vec2(&self) -> egui::Vec2 {
        egui::Vec2::new(self.width, self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_config_includes_undo_redo_symbols() {
        let cfg = load_config();
        assert!(!cfg.symbol.undo.is_empty());
        assert!(!cfg.symbol.redo.is_empty());
        assert_ne!(cfg.symbol.undo, cfg.symbol.move_up);
        assert_ne!(cfg.symbol.redo, cfg.symbol.move_down);
    }
}
