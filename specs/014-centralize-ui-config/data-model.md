# Data Model - UI Configuration

## Core Struct: `UiConfig`

Complete UI configuration containing all sizing, spacing, font, color, symbol, and logo settings.

```rust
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
```

## Configuration Sections

### WindowConfig

Main window sizing and positioning parameters.

| Field | Type | Description |
|-------|------|-------------|
| `initial_width` | `f32` | Window width at launch |
| `initial_height` | `f32` | Window height at launch |
| `min_width` | `f32` | Minimum allowed window width |
| `min_height` | `f32` | Minimum allowed window height |

**egui types**: `egui::Vec2` for initial size, `egui::Vec2` for min size

---

### DialogConfig

Modal and child dialog sizing parameters.

| Field | Type | Description |
|-------|------|-------------|
| `export_dialog_width` | `f32` | Export dialog width |
| `export_dialog_height` | `f32` | Export dialog height |
| `export_catalog_dialog_width` | `f32` | Export catalog dialog width |
| `export_catalog_dialog_height` | `f32` | Export catalog dialog height |
| `export_options_dialog_width` | `f32` | Export options dialog width |
| `export_options_dialog_height` | `f32` | Export options dialog height |

**egui types**: `egui::Vec2` for each dialog size

---

### PanelConfig

UI panel margin and padding parameters.

| Field | Type | Description |
|-------|------|-------------|
| `default_margin` | `f32` | Default panel margin on all sides |
| `horizontal_margin` | `f32` | Horizontal margin value |
| `vertical_margin` | `f32` | Vertical margin value |

**egui types**: `egui::Margin` for each margin configuration

---

### SpacingConfig

Global and group spacing parameters.

| Field | Type | Description |
|-------|------|-------------|
| `item_spacing_x` | `f32` | Horizontal spacing between UI items |
| `item_spacing_y` | `f32` | Vertical spacing between UI items |
| `padding_x` | `f32` | Horizontal padding |
| `padding_y` | `f32` | Vertical padding |
| `button_padding_x` | `f32` | Horizontal button padding |
| `button_padding_y` | `f32` | Vertical button padding |
| `group_spacing` | `f32` | Spacing between UI groups |
| `logo_spacing` | `f32` | Spacing around logo area |

**egui types**: `egui::Vec2` for 2D spacing, `f32` for single dimension

---

### FontConfig

Text rendering parameters.

| Field | Type | Description |
|-------|------|-------------|
| `default_size` | `f32` | Default font size in points |
| `family` | `String` | Font family name (egui font family) |

**egui types**: `egui::FontId` (size in points, family string)

---

### ButtonConfig

Button appearance parameters.

| Field | Type | Description |
|-------|------|-------------|
| `height` | `f32` | Fixed button height |

**egui types**: `f32` (button height)

---

### TableConfig

Table layout parameters.

| Field | Type | Description |
|-------|------|-------------|
| `row_height` | `f32` | Fixed row height in pixels |
| `track_column_width` | `f32` | Track name column width |
| `artist_column_width` | `f32` | Artist column width |
| `album_column_width` | `f32` | Album column width |
| `duration_column_width` | `f32` | Duration column width |
| `cell_spacing_x` | `f32` | Horizontal cell spacing |
| `cell_spacing_y` | `f32` | Vertical cell spacing |

**egui types**: `f32` for widths/heights, `egui::Vec2` for cell spacing

---

### LogoConfig

Logo display parameters.

| Field | Type | Description |
|-------|------|-------------|
| `width` | `f32` | Logo display width |
| `height` | `f32` | Logo display height |
| `asset_path` | `String` | Embedded asset path (compile-time constant) |

**egui types**: `egui::Vec2` for dimensions, `String` for path reference

---

### SymbolConfig

Unicode glyph definitions for UI elements.

| Field | Type | Description |
|-------|------|-------------|
| `folder_open` | `String` | Open folder button glyph |
| `add_track` | `String` | Add track button glyph |
| `remove_track` | `String` | Remove track button glyph |
| `move_up` | `String` | Move up button glyph |
| `move_down` | `String` | Move down button glyph |
| `settings` | `String` | Settings button glyph |
| `folder` | `String` | Folder button glyph |
| `save` | `String` | Save button glyph |
| `previous` | `String` | Previous track glyph |
| `next` | `String` | Next track glyph |
| `sun` | `String` | Light theme toggle glyph |
| `moon` | `String` | Dark theme toggle glyph |
| `play` | `String` | Play button glyph |
| `pause` | `String` | Pause button glyph |
| `stop` | `String` | Stop button glyph |
| `warning` | `String` | Warning indicator glyph |

**egui types**: `String` (Unicode text)

---

### ColorConfig

Theme and UI color definitions.

| Field | Type | Description |
|-------|------|-------------|
| `dark_bg` | `String` | Dark theme background color (hex) |
| `dark_panel` | `String` | Dark theme panel color (hex) |
| `light_bg` | `String` | Light theme background color (hex) |
| `light_panel` | `String` | Light theme panel color (hex) |
| `warning_badge` | `String` | Warning badge color (hex) |
| `warning_text` | `String` | Warning text color (hex) |
| `status_success` | `String` | Success status color (hex) |
| `status_error` | `String` | Error status color (hex) |
| `status_warning` | `String` | Warning status color (hex) |

**egui types**: `egui::Color32` (parsed from hex string `#RRGGBBAA` or `#RRGGBB`)
