# UI Config API Contract

## ConfigLoader Module

Public interface for loading and accessing UI configuration.

### `load_config() -> &'static UiConfig`

Loads the embedded UI configuration at first access and caches it.

**Returns**: Reference to the loaded `UiConfig` struct

**Behavior**:
- First call parses TOML from `include_str!("../ui_config.toml")`
- Subsequent calls return cached reference
- Panics on TOML parse error with clear message

**Usage**:
```rust
use musicbox_organizer::ui::config::load_config;

let config = load_config();
let window_size = config.window.initial_width();
```

---

### `UiConfig` Struct

Complete UI configuration with typed accessors for all sections.

**Fields**:
- `window`: Window sizing configuration
- `dialog`: Dialog sizing configuration
- `panel`: Panel margin configuration
- `spacing`: Global spacing configuration
- `font`: Font rendering configuration
- `button`: Button appearance configuration
- `table`: Table layout configuration
- `logo`: Logo display configuration
- `symbol`: Unicode glyph definitions
- `color`: Theme color definitions

**Accessors** (generated from config fields):
- All fields accessible via public struct access (`config.window.initial_width`)
- No mutation allowed (config is immutable at runtime)

---

### Type Conversion Traits

#### `From<(f32, f32)> for egui::Vec2`

Converts TOML tuple to egui Vec2.

```rust
let vec2: egui::Vec2 = (630.0, 440.0).into();
```

#### `From<f32> for egui::Vec2`

Converts scalar to egui Vec2 (splat).

```rust
let vec2: egui::Vec2 = 6.0.into();
```

#### `From<(f32, f32, f32, f32)> for egui::Margin`

Converts TOML tuple to egui Margin.

```rust
let margin: egui::Margin = (6.0, 6.0, 6.0, 6.0).into();
```

#### `From<&str> for egui::Color32`

Parses hex color string to egui Color32.

```rust
let color: egui::Color32 = "#2b2b2b".into();
```

#### `From<&str> for egui::FontId`

Converts font family string with size to egui FontId.

```rust
let font_id: egui::FontId = FontId::new(12.5, egui::FontFamily::Proportional);
```

---

### Error Cases

| Error | Cause | Handling |
|-------|-------|----------|
| `Failed to parse ui_config.toml` | Invalid TOML syntax | Panic at startup with clear message |
| `Missing required key: <key>` | TOML missing required field | Panic at startup with key name |
| `Invalid color format: <color>` | Color string not valid hex | Panic at startup with color value |
