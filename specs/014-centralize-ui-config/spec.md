# Feature Specification: Centralize UI Configuration

**Feature Branch**: `chore/centralize-ui-config`

**Created**: 2026-12-02

**Status**: Draft

**Input**: User description: "Create branch `chore/centralize-ui-config` off `Development` and specify centralizing all hardcoded UI configuration into `src/ui_config.toml`:

Requirements:
1. Extract every hardcoded UI value from `src/main.rs` and `src/ui/*.rs` into `src/ui_config.toml`:
   - Dimensions & sizing: main window launch/min sizes, modal/child dialog sizes, panel margins, global/group spacing, button padding, font sizes, table column/row heights, and logo sizes.
   - Symbols & assets: all Unicode button/status glyphs and embedded logo asset paths.
   - Colors: theme/UI colors (Dark/Light overrides, badges, warnings, status accents).
2. Group settings cleanly under logical TOML sections (`[window]`, `[dialog]`, `[panel]`, `[spacing]`, `[font]`, `[button]`, `[table]`, `[logo]`, `[symbol]`, `[color]`).
3. Use meaningful, human-readable snake_case keys (avoid cryptic abbreviations) and add a descriptive `#` comment above every single key explaining its purpose and effect.
4. Embed `src/ui_config.toml` at compile time so the app remains a single standalone offline binary with zero external config files."

## User Scenarios & Testing

### User Story 1 - View Consistent UI Dimensions (Priority: P1)

UI developers need to understand and adjust all spacing, sizing, and layout parameters in one place to maintain visual consistency across the application.

**Why this priority**: Without a centralized configuration, each UI component has hardcoded values scattered across multiple files. This makes it difficult to ensure consistency and requires finding and updating values in many places.

**Independent Test**: Can be fully tested by opening the app and verifying that all dialogs, panels, and controls have consistent sizing that matches the values in `ui_config.toml`.

**Acceptance Scenarios**:

1. **Given** the app launches, **When** checking the main window dimensions, **Then** they match `[window]` section values in `ui_config.toml`
2. **Given** a modal dialog opens, **When** checking its size, **Then** it matches `[dialog]` section values in `ui_config.toml`
3. **Given** any UI panel renders, **When** checking margins and spacing, **Then** they match `[panel]` and `[spacing]` section values

---

### User Story 2 - Update UI Visual Style (Priority: P2)

UI developers need to change colors, fonts, and symbols across the entire application by editing a single configuration file.

**Why this priority**: Currently, color values, font sizes, and Unicode glyphs are embedded in Rust code. Making style changes requires searching and replacing across multiple files, increasing the risk of missing values and introducing inconsistencies.

**Independent Test**: Can be fully tested by modifying `ui_config.toml` values and verifying that the UI updates to reflect the new colors, fonts, and symbols throughout all components.

**Acceptance Scenarios**:

1. **Given** the UI color scheme needs updating, **When** editing `[color]` section in `ui_config.toml`, **Then** all warning badges, status accents, and theme colors update accordingly
2. **Given** font sizing needs adjustment, **When** editing `[font]` section in `ui_config.toml`, **Then** all text renders with the new sizes
3. **Given** a new symbol set is desired, **When** editing `[symbol]` section in `ui_config.toml`, **Then** all button glyphs update

---

### User Story 3 - Maintain Standalone Binary Distribution (Priority: P1)

End users need the app to remain a single, self-contained executable without external configuration file dependencies.

**Why this priority**: The application's value proposition includes being an offline, portable tool that works without setup. Requiring users to manage external config files would defeat this goal.

**Independent Test**: Can be fully tested by building the app in release mode and verifying that a single binary is produced that contains all UI configuration and runs without needing `ui_config.toml` to exist on disk.

**Acceptance Scenarios**:

1. **Given** the app is built in release mode, **When** checking the binary output, **Then** it is a single standalone executable under 20 MB
2. **Given** the app runs without external config files, **When** checking for runtime file access, **Then** no `ui_config.toml` file is read from disk
3. **Given** UI configuration is embedded, **When** app starts, **Then** all UI parameters load from compiled-in data

---

### Edge Cases

- What happens when `ui_config.toml` is missing from the source tree at build time?
- How does the app handle invalid TOML syntax or missing required configuration keys?
- What happens when a config file exists but contains keys not defined in the schema?

## Requirements

### Functional Requirements

- **FR-001**: System MUST extract all hardcoded UI dimension values (window sizes, dialog sizes, panel margins, spacing, padding, font sizes, table heights, logo sizes) from `src/main.rs` and `src/ui/*.rs` into a single `src/ui_config.toml` file
- **FR-002**: System MUST group configuration values into logical TOML sections: `[window]`, `[dialog]`, `[panel]`, `[spacing]`, `[font]`, `[button]`, `[table]`, `[logo]`, `[symbol]`, `[color]`
- **FR-003**: Each configuration key MUST have a human-readable `snake_case` name and a descriptive `#` comment above it explaining its purpose and effect
- **FR-004**: System MUST embed `ui_config.toml` at compile time using Rust's `include_str!` macro so the configuration is compiled into the binary
- **FR-005**: System MUST load configuration values at runtime from the embedded string content
- **FR-006**: System MUST apply configuration values to all UI components including main window, dialogs, panels, tables, buttons, and logos
- **FR-007**: System MUST preserve all existing UI behavior while using configuration values instead of hardcoded literals
- **FR-008**: System MUST support dark and light theme color overrides from the `[color]` section
- **FR-009**: System MUST support Unicode glyphs for buttons and status indicators from the `[symbol]` section
- **FR-010**: System MUST support embedded logo asset paths from the `[logo]` section

### Key Entities

- **UiConfig**: The complete UI configuration containing all sizing, spacing, font, color, symbol, and logo settings extracted from source code
- **ConfigSection**: A TOML section grouping related configuration values (window, dialog, panel, spacing, font, button, table, logo, symbol, color)

## Success Criteria

### Measurable Outcomes

- **SC-001**: All hardcoded UI dimension values (approximately 30-40 values across 10-12 UI-related source files) are extracted to `ui_config.toml` with no remaining inline literals
- **SC-002**: UI configuration file is grouped into exactly 10 logical TOML sections with no overlapping or duplicate values
- **SC-003**: Each configuration key has a human-readable name and descriptive comment (minimum 10 words of documentation per key)
- **SC-004**: Release build produces a single standalone binary under 20 MB that contains all UI configuration
- **SC-005**: No external config files are required at runtime (binary is self-contained)
- **SC-006**: All existing UI behavior is preserved (visual appearance, sizing, and interactions unchanged from user perspective)
- **SC-007**: A UI developer can update any visual aspect by editing only `src/ui_config.toml` without touching Rust code

## Assumptions

- The app uses the `toml` crate for parsing TOML configuration at runtime
- All UI values are numeric or string-based (no complex objects or enums in config)
- The embedded configuration is loaded once at app startup and never reloaded
- TOML keys map 1:1 to Rust struct fields with no transformation needed
- Existing UI components will be refactored to read from the config struct instead of hardcoded values
- No runtime override of configuration values will be supported (all values are compile-time constants)
