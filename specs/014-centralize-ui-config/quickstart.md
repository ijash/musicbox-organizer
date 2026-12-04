# Quickstart - UI Config Centralization

## Prerequisites

- Rust toolchain (edition 2024)
- `cargo build` working for project
- `src/ui_config.toml` created with all required sections
- `toml` crate added to `Cargo.toml`

## Validation Scenarios

### Scenario 1: Build Produces Standalone Binary

**Goal**: Verify binary size < 20 MB and contains embedded config.

**Steps**:
1. Build release binary:
   ```bash
   cargo build --release
   ```
2. Check binary size:
   ```bash
   ls -lh target/release/musicbox-organizer
   # Expected: < 20 MB
   ```
3. Verify config embedded (no external file needed):
   ```bash
   # Run without ui_config.toml present
   ./target/release/musicbox-organizer
   # Expected: App launches with correct UI
   ```

---

### Scenario 2: Config Changes Reflect at Runtime

**Goal**: Verify UI updates when config values change.

**Steps**:
1. Edit `src/ui_config.toml`:
   ```toml
   [window]
   initial_width = 800.0
   initial_height = 600.0
   ```
2. Rebuild:
   ```bash
   cargo build --release
   ```
3. Launch app:
   ```bash
   ./target/release/musicbox-organizer
   # Expected: Window opens at 800x600
   ```

---

### Scenario 3: Invalid TOML Causes Build Error

**Goal**: Verify parse errors caught at build time.

**Steps**:
1. Add syntax error to `src/ui_config.toml`:
   ```toml
   [window]
   initial_width = 630.0
   initial_height =   # Missing value
   ```
2. Attempt build:
   ```bash
   cargo build --release
   # Expected: Compile error with "Failed to parse ui_config.toml"
   ```

---

### Scenario 4: Color Theme Updates

**Goal**: Verify theme color changes propagate to UI.

**Steps**:
1. Edit color values in `src/ui_config.toml`:
   ```toml
   [color]
   dark_bg = "#333333"
   light_bg = "#eeeeee"
   ```
2. Rebuild:
   ```bash
   cargo build --release
   ```
3. Launch and toggle themes:
   ```bash
   ./target/release/musicbox-organizer
   # Expected: Theme updates use new colors
   ```

---

### Scenario 5: GUI Interaction Tests Pass

**Goal**: Verify UI works correctly after config changes.

**Steps**:
1. Run GUI tests:
   ```bash
   cargo test --test egui_test
   # Expected: All tests pass
   ```
2. Verify no regressions in:
   - Window sizing
   - Dialog rendering
   - Button labels (symbols)
   - Table layout
   - Theme toggling

---

## Expected Outcomes

| Scenario | Pass Criteria |
|----------|---------------|
| 1. Standalone Binary | Binary < 20 MB; runs without external config |
| 2. Config Changes | UI reflects config changes after rebuild |
| 3. Invalid TOML | Build fails with clear parse error |
| 4. Theme Updates | Colors update across all UI elements |
| 5. GUI Tests | All tests pass; no regressions |
