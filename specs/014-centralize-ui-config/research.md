# Phase 0: Research - TOML Config Embedding & Parsing

## Unknowns & Research Tasks

1. **TOML crate usage**: How to embed TOML at compile time and parse into serde structs? Best practice for `include_str!` + `toml` crate?

2. **egui type conversions**: What are the correct `serde` derives and `From` implementations to convert TOML values to `egui::Vec2`, `egui::Margin`, `egui::Color32`, `egui::FontId`?

3. **OnceLock caching**: Is `once_cell::sync::OnceLock` or `std::sync::LazyLock` preferred for caching parsed config? `OnceLock` allows runtime reload if needed.

4. **Error handling**: How to handle TOML parse errors at startup? Panic with message or graceful fallback?

5. **Config schema validation**: Should missing keys use defaults or panic? Optional fields vs required?

## Research Findings

### Decision: TOML Embedding & Parsing

**Approach**: Use `include_str!("../ui_config.toml")` at compile time with `toml` crate for deserialization.

**Rationale**: 
- `include_str!` embeds file content as `&'static str` in binary
- `toml` crate deserializes to serde structs
- Single binary, no runtime file I/O
- Standard pattern for embedded configs

**Alternatives considered**:
- `include_bytes!` + binary format: rejected (TOML human-readable)
- Runtime file read: rejected (violates offline-first principle)

### Decision: egui Type Conversions

**Approach**: Implement custom `From` traits for each `egui` type.

```rust
impl From<f32> for egui::Vec2 {
    fn from(v: f32) -> Self { egui::Vec2::splat(v) }
}

impl From<(f32, f32)> for egui::Vec2 {
    fn from((w, h): (f32, f32)) -> Self { egui::Vec2::new(w, h) }
}

// Similar for Margin, Color32, FontId
```

**Rationale**: 
- TOML maps naturally to tuples for 2D values
- `From` traits enable ergonomic conversion
- No external dependencies needed

**Alternatives considered**:
- Manual parsing: rejected (redundant with From)
- Custom serde deserializer: rejected (overkill for simple types)

### Decision: Lazy Loading with LazyLock

**Approach**: Use `std::sync::LazyLock` for single initialization at first access.

```rust
use std::sync::LazyLock;

static UI_CONFIG: LazyLock<UiConfig> = LazyLock::new(|| {
    let content = include_str!("../ui_config.toml");
    toml::from_str(content).expect("Failed to parse ui_config.toml")
});
```

**Rationale**:
- `LazyLock` initialized on first access
- Thread-safe single initialization
- Standard library only, no extra dependency

**Alternatives considered**:
- `OnceLock`: rejected (more complex API for no benefit)
- `static mut`: rejected (not thread-safe)

### Decision: Error Handling Strategy

**Approach**: Panic at startup with clear error message on parse failure.

```rust
.expect("Failed to parse ui_config.toml - check syntax and required keys")
```

**Rationale**:
- Config is critical; app cannot function without it
- Build-time embedding means errors caught at compile/link time
- Clear panic message guides debugging

**Alternatives considered**:
- Default values: rejected (mask config errors)
- Graceful fallback: rejected (undefined behavior risk)

### Decision: Required vs Optional Keys

**Approach**: All keys required; use `#[serde(default)]` with explicit defaults where sensible.

**Rationale**:
- Prevents accidental missing values
- Clear schema contract
- TOML defaults used where appropriate (e.g., `font_size = 12.5`)

**Alternatives considered**:
- Fully optional: rejected (too permissive)
