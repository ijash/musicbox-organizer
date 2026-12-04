# Feature Specification: Application Icon and Bottom Action Bar

**Feature Branch**: `feat/013-app-icon-and-bottom-bar`

**Created**: 2026-12-01

**Status**: Draft

**Input**: User description: "Create feature 013-app-icon-and-bottom-bar on a new branch `feat/013-app-icon-and-bottom-bar` off `Development`. Requirements: 1. Cross-Platform Application Icon - Load the application icon from `assets/img/logo/png/logo_mbo_256.png` (or `logo_mbo_128.png`) as the runtime `eframe` window icon (`ViewportBuilder::with_icon`) on Linux, macOS, and Windows, including secondary OS dialog viewports. Embed `assets/img/logo/ico/favicon.ico` into the Windows executable binary during build (`build.rs`). Package the application icon in the Linux and macOS release builds in `.github/workflows/release.yml` (`.desktop` + PNG icon on Linux, `.app` bundle icon on macOS). 2. Top Toolbar Cleanup - Remove the `Export Catalog...` button from the second row of `src/ui/toolbar.rs`. 3. Unified Bottom Action & Credit Bar - Remove the device count status label from the bottom-left area of the main window. Place two buttons side-by-side on the left side of the bottom bar: a) Export button with an export icon (matching `src/ui/toolbar.rs` icon style) and label `Export Files`. b) Catalog button with a catalog icon and label `Export Catalog` (without an ellipsis). Align `Made by ijash. Github: musicbox` on the right side of the same bottom bar row."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Application Identity and Branding (Priority: P1)

The application shows its logo icon in the operating system window title bar and taskbar on all platforms. Users can identify the MusicBox Organizer application among other open windows by its icon.

**Why this priority**: Application identity is essential for professional appearance and user recognition. Without an icon, the application looks unfinished.

**Independent Test**: Launch the application on Linux, Windows, and macOS. The window title bar and taskbar entry show the MusicBox logo icon.

**Acceptance Scenarios**:

1. **Given** the application runs on Windows, **When** the user looks at the taskbar and window title bar, **Then** the MusicBox logo icon appears
2. **Given** the application runs on Linux, **When** the user looks at the window manager title bar and application switcher, **Then** the MusicBox logo icon appears
3. **Given** the application runs on macOS, **When** the user looks at the window title bar and dock, **Then** the MusicBox logo icon appears
4. **Given** the user opens the Export dialog (secondary viewport), **When** the dialog window appears, **Then** the dialog window also shows the MusicBox logo icon

---

### User Story 2 - Streamlined Toolbar (Priority: P2)

The toolbar contains only the most frequently used actions. The Export Catalog button is moved from the toolbar to the bottom bar.

**Why this priority**: Reduces toolbar clutter and groups export actions together in a dedicated area.

**Independent Test**: Open the application. The toolbar second row does not contain an Export Catalog button.

**Acceptance Scenarios**:

1. **Given** the application window is open, **When** the user looks at the toolbar, **Then** the Export Catalog button is not present in the second row

---

### User Story 3 - Unified Export Actions in Bottom Bar (Priority: P1)

Export actions are consolidated in a dedicated bottom action bar with two clearly labeled buttons: Export Files and Export Catalog. The device count status text is removed.

**Why this priority**: Makes export actions more discoverable and consistent. Users find both export options in one location.

**Independent Test**: Open the application. The bottom bar shows two export buttons on the left and the credit text on the right.

**Acceptance Scenarios**:

1. **Given** the application window is open, **When** the user looks at the bottom bar, **Then** two buttons appear on the left: Export Files (with icon) and Export Catalog (with icon)
2. **Given** the application window is open, **When** the user looks at the bottom bar, **Then** the device count status text does not appear
3. **Given** the application window is open, **When** the user looks at the bottom bar right side, **Then** the credit text "Made by ijash. Github: musicbox" appears
4. **Given** the user clicks the Export Files button, **When** the action completes, **Then** the Export dialog opens (same behavior as the previous toolbar Export button)
5. **Given** the user clicks the Export Catalog button, **When** the action completes, **Then** the catalog export dialog opens (same behavior as the previous toolbar Export Catalog button)

---

### Edge Cases

- What happens when the icon file is missing at runtime? System must use fallback or no icon (graceful degradation).
- What happens when build.rs cannot find favicon.ico during Windows build? Build must fail with clear error message.
- What happens when the bottom bar is very narrow (small window width)? Buttons must remain visible or wrap/scroll appropriately.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST load the application icon from `assets/img/logo/png/logo_mbo_256.png` at runtime and apply it to the main eframe window using `ViewportBuilder::with_icon`
- **FR-002**: System MUST apply the application icon to all secondary OS dialog viewports (such as the Export dialog window)
- **FR-003**: System MUST embed `assets/img/logo/ico/favicon.ico` into the Windows executable binary during build using `build.rs`
- **FR-004**: Linux release build MUST package a `.desktop` file and PNG icon in the release archive
- **FR-005**: macOS release build MUST package the icon inside the `.app` bundle in the release archive
- **FR-006**: System MUST remove the Export Catalog button from the second row of the toolbar (`src/ui/toolbar.rs`)
- **FR-007**: System MUST remove the device count status label from the bottom-left area of the main window
- **FR-008**: System MUST display two buttons on the left side of the bottom bar: Export Files (with folder icon) and Export Catalog (with catalog icon)
- **FR-009**: Button icons MUST match the visual style used in `src/ui/toolbar.rs` (Unicode glyphs inheriting text color)
- **FR-010**: Export Catalog button label MUST NOT include an ellipsis (use "Export Catalog" not "Export Catalog...")
- **FR-011**: System MUST display the credit text "Made by ijash. Github: musicbox" aligned to the right side of the bottom bar

### Key Entities

- **Application Window Icon**: The PNG logo image loaded at runtime and applied to window viewports
- **Windows Executable Icon**: The ICO file embedded in the Windows binary during build
- **Bottom Action Bar**: UI panel containing export action buttons and credit text

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can identify the MusicBox Organizer window by its icon in the taskbar/dock on all three platforms (Linux, Windows, macOS)
- **SC-002**: Users can locate both export actions (files and catalog) in a single dedicated bottom bar area
- **SC-003**: The toolbar contains fewer buttons and is less cluttered after removing the Export Catalog button
- **SC-004**: The bottom bar shows export actions on the left and credit information on the right with clear visual separation

## Assumptions

- The icon files (`logo_mbo_256.png`, `logo_mbo_128.png`, `favicon.ico`) already exist in the `assets/` directory and do not need to be created
- The eframe `ViewportBuilder::with_icon` API accepts PNG image data loaded from disk
- The Export Files button behavior is identical to the existing Export button in the toolbar
- The Export Catalog button behavior is identical to the existing Export Catalog button in the toolbar
- The bottom bar layout uses `egui::Layout` horizontal left-to-right with right-aligned credit text
- Icon loading failure is non-critical (application continues without icon)
- Build.rs script has access to the `assets/img/logo/ico/favicon.ico` path during Windows compilation
