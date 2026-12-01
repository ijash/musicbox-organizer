# Feature Specification: Custom Export Location & Dedicated Export Dialog

**Feature Branch**: `feat/012-custom-export-location`

**Created**: 2026-12-01

**Status**: Draft

**Input**: User description: "Create spec 012-custom-export-location to support exporting to a custom local directory alongside optional removable drives, triggered from a dedicated Export dialog window. 1. Main Window UI: Collapse the bottom export controls into a single 'Export' button that opens a dedicated Export dialog window. 2. Export Dialog Modes: Include an 'Export to' selector with two modes: 'Removable Drive' and 'Directory'. 3. Persistence & Fallbacks: Persist mode and paths in preferences. Fallback to '/music' for removable drives and OS-specific user Downloads subfolder ('{$USER_HOME}/Downloads/musicbox_export') for Directory mode. 4. Copy Semantics: Export always copies/renders files into the destination, leaving source files untouched. 5. Safety & Permissions: Validate target path accessibility/write permissions live and before export; show a clear permission warning and prevent export if inaccessible. Require a strict secondary confirmation prompt before executing 'Reformat Media' (and forbid reformat operations in Directory mode). Preserve existing source-overlap and system-root path guards from spec 004. Make sure it spawns in new window, not inside the app window."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Export Playlist to a Custom Local Directory (Priority: P1)

A user organizes an MP3 playlist and wants to export the ordered, device-compatible files (`XXYY-title.mp3`) into a local folder on their computer (such as a staging folder, cloud-synced folder, or SD card folder mounted as a normal directory) without needing a detected removable USB drive. They click the single **Export** button in the main window, which opens a dedicated **Export** window, select **Directory** under **Export to**, review or browse for a destination folder, and click **Export** to copy the playlist files there while leaving all original source files untouched.

**Why this priority**: Many users prepare playlists offline before copying to an SD card or use SD readers/adapters that are not always detected as removable media. Supporting a custom directory unblocks the core export workflow for every user on every operating system.

**Independent Test**: Can be fully tested by loading a playlist, opening the dedicated Export window, choosing **Directory**, selecting a writable temporary folder via the path field or folder picker, running **Export**, and verifying ordered `XXYY-*.mp3` files exist in the destination while original files remain unchanged.

**Acceptance Scenarios**:

1. **Given** a loaded playlist with at least one track, **When** the user clicks **Export** in the main window, **Then** a dedicated separate Export dialog window opens outside the main application window.
2. **Given** the Export window is open and **Directory** mode is selected, **When** the user views the dialog, **Then** the **Device**, **Rescan Devices**, and **Reformat Media** controls are hidden, and only **Export to**, **path**, **Browse**, and **Export** are shown.
3. **Given** **Directory** mode is active, **When** the user clicks **Browse**, **Then** the native folder picker opens and updates the **path** field with the chosen folder.
4. **Given** a valid writable destination directory, **When** the user clicks **Export**, **Then** all playlist tracks are copied into that directory with sequential `XXYY-` prefixes and all original source files remain untouched.

---

### User Story 2 - Export Playlist to a Removable Drive from the Dedicated Dialog (Priority: P2)

A user plugs in a USB flash drive or SD card and wants to export their playlist directly to it, optionally reformatting the drive first. They open the dedicated Export window, choose **Removable Drive** under **Export to**, inspect the detected drive count (`Found N removable drive(s)`), pick or rescan their device, set or browse a relative subpath (defaulting to `/music`), optionally check **Reformat Media** with its two-step destructive confirmation, and click **Export**.

**Why this priority**: Preserves full parity with the existing removable media export and destructive safety gates while decluttering the main window into a single **Export** trigger.

**Independent Test**: Can be tested by opening the Export window in **Removable Drive** mode with a mock/connected removable drive, verifying the drive count message, device selector, **Rescan Devices**, **path** + **Browse**, **Reformat Media** warning text, and confirming **Reformat Media** triggers the secondary confirmation prompt before any destructive action.

**Acceptance Scenarios**:

1. **Given** the Export window is open with **Removable Drive** selected, **When** removable drives are scanned, **Then** the dialog displays `Found N removable drive(s)` above the **Device** selector and **Rescan Devices** button.
2. **Given** **Removable Drive** mode is active and a device is selected, **When** the user clicks **Browse** next to the **path** field, **Then** the folder picker opens anchored at the selected drive's mount point and stores the relative subpath (defaulting to `/music`); if the user picks a directory outside that selected drive's mount path, an inline validation error is shown and the **path** field falls back to the previous valid relative subpath (defaulting to `/music`).
3. **Given** **Reformat Media** is checked in **Removable Drive** mode, **When** the user clicks **Export**, **Then** a strict secondary confirmation prompt displaying an explicit data-loss warning must be acknowledged before formatting and exporting begin.

---

### User Story 3 - Persist Export Mode, Paths & Enforce Path Safety (Priority: P3)

A user switches between **Directory** and **Removable Drive** modes, enters a custom path, closes the dialog or application, and reopens it later—finding their last-used mode and paths remembered (falling back to `/music` for removable drives and `{$USER_HOME}/Downloads/musicbox_export` for Directory mode when no prior path is saved). If a target path is inaccessible, read-only, a system root, or overlaps the source track directory, the dialog displays a clear warning live and blocks export until resolved.

**Why this priority**: Persistence eliminates repetitive folder selection across sessions, while live permission and safety validation prevents failed partial exports and accidental data loss.

**Independent Test**: Can be tested by changing mode and path, verifying saved preferences reload with proper defaults/fallbacks, and entering an unwritable path, a system root path, or a source-overlapping path to verify the warning appears and **Export** is disabled/blocked.

**Acceptance Scenarios**:

1. **Given** no saved Directory path in user preferences, **When** the user switches to **Directory** mode for the first time, **Then** the **path** field defaults to the user's Downloads subfolder (`{$USER_HOME}/Downloads/musicbox_export`).
2. **Given** the user selects **Directory** mode and sets a custom folder, **When** the application restarts, **Then** the Export dialog restores **Directory** mode and the saved folder path.
3. **Given** a target path that lacks write permissions, is a protected system root, or overlaps a source track directory, **When** the user views the Export dialog or attempts to export, **Then** a clear warning message is displayed and **Export** is prevented.

---

### Edge Cases

- **No removable drives connected**: In **Removable Drive** mode, `Found 0 removable drive(s)` is shown, the **Device** selector indicates no drives are available, and **Export** is disabled; switching to **Directory** mode remains fully usable.
- **Uncreated default Directory path**: If `{$USER_HOME}/Downloads/musicbox_export` does not yet exist on disk, live permission validation checks the nearest existing parent directory (e.g., `{$USER_HOME}/Downloads`) for write access and creates the `musicbox_export` folder upon export rather than falsely flagging it as inaccessible.
- **User enters an empty or whitespace-only path**: In **Removable Drive** mode, falls back to `/music`; in **Directory** mode, shows a validation warning and disables **Export**.
- **Directory mode + Reformat state**: Switching from **Removable Drive** (with **Reformat Media** checked) to **Directory** hides and disables all reformat behavior; reformatting is strictly forbidden in **Directory** mode.
- **Source overlap**: If the chosen destination path equals or is inside/identical to a folder containing source MP3 tracks (or vice versa where overwrite could clobber source files), export is blocked with a clear overlap warning.
- **Browse cancelled**: If the user cancels the native OS folder picker, the existing **path** value remains unchanged.
- **Dialog already open**: Clicking **Export** in the main window while the Export window is already open focuses the existing Export window instead of spawning duplicates.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The main window bottom export area MUST be collapsed into a single **Export** button that opens a dedicated separate **Export** dialog window (spawned as its own OS window outside the main application window).
- **FR-002**: The Export dialog MUST provide an **Export to** mode selector with exactly two modes: **Removable Drive** and **Directory**.
- **FR-003**: When **Removable Drive** mode is selected, the Export dialog MUST display:
  - Status text `Found N removable drive(s)` reflecting the current scan count.
  - **Device** selector dropdown and **Rescan Devices** button.
  - **path** text field and **Browse** button (defaulting to `/music` relative to the selected device's mount root). Both manual text entry and **Browse** are supported with live path validation on edit. Manual subpath input MUST block `..` path traversal segments. Clicking **Browse** opens the native folder picker anchored at the selected drive's mount point; if the user picks a directory outside that mount path, the dialog MUST show an inline red validation error and revert **path** to the previous valid relative subpath (defaulting to `/music`).
  - **Reformat Media** checkbox accompanied by the warning text: `Warning: all existing contents will be erased during export.`
  - **Export** action button.
- **FR-004**: When **Directory** mode is selected, the Export dialog MUST hide **Device**, **Rescan Devices**, and **Reformat Media** controls, and display only **Export to**, **path** text field (supporting manual text entry with live path validation on edit), **Browse** button (opening the native OS folder picker), and **Export** action button.
- **FR-005**: The system MUST persist the selected export mode (`Removable Drive` vs `Directory`), the removable drive subpath, and the custom directory path in user preferences across sessions.
- **FR-006**: When no prior preference exists or a persisted value is empty, the system MUST fall back to `/music` for **Removable Drive** mode and `{$USER_HOME}/Downloads/musicbox_export` (resolved for the current OS user) for **Directory** mode.
- **FR-007**: Export operations in both modes MUST copy/render tracks into the destination using the mandatory `XXYY-<slug>.mp3` naming convention while leaving all original source files untouched.
- **FR-008**: The Export dialog MUST validate target path accessibility and write permissions both live (as the path or device changes) and immediately before starting an export; if the target is inaccessible or not writable, the dialog MUST display a clear permission warning and prevent export.
- **FR-009**: Reformatting MUST be strictly forbidden in **Directory** mode; in **Removable Drive** mode, enabling **Reformat Media** MUST require a strict secondary confirmation prompt before formatting or exporting executes.
- **FR-010**: The system MUST preserve existing source-overlap and system-root path guards (from Feature 004) in both **Removable Drive** and **Directory** modes, blocking export with a clear error/warning if triggered.
- **FR-011**: Export execution MUST run asynchronously without freezing the UI, reporting progress and completion/failure status back to the user.
- **FR-012**: The CLI `export` subcommand MUST support `--directory <PATH>` (and alias `--output-dir <PATH>`) to export tracks via copy-only mode to a custom directory, enforcing the same write-permission, system-root, and source-overlap validation and disallowing any reformat flags.

### Key Entities *(include if feature involves data)*

- **Export Target Mode**: Enumeration representing the destination kind (`Removable Drive` or `Directory`).
- **Export Preferences**: Persisted user settings storing the active Export Target Mode, last-used removable subpath, and last-used custom directory path.
- **Path Validation Result**: Live status indicating whether the resolved destination path is writable, safe (non-system-root, non-source-overlapping), and ready for export, or carrying a human-readable warning/error reason.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can open the dedicated Export window, select **Directory** mode, pick or accept the default folder, and start an export in under 15 seconds without any removable drive connected.
- **SC-002**: 100% of original source audio files remain intact and unmodified after any export in either mode.
- **SC-003**: 100% of inaccessible, read-only, system-root, or source-overlapping destination paths are caught and blocked before any file write or format operation begins.
- **SC-004**: Zero accidental drive reformats can occur: **Reformat Media** is unavailable in **Directory** mode and always requires explicit secondary confirmation in **Removable Drive** mode.
- **SC-005**: Selected export mode and paths survive application restarts with 100% fidelity, falling back to `/music` and `{$USER_HOME}/Downloads/musicbox_export` when unset.

## Assumptions

- The OS provides a standard user home/Downloads directory; if a platform environment lacks a configured Downloads folder, `{$USER_HOME}/Downloads/musicbox_export` resolves relative to the user's home directory.
- Existing CLI `export` subcommand behavior remains compatible and is not broken by collapsing the GUI bottom export controls.
- Existing `XXYY-<slug>.mp3` naming rules (Constitution Principle IX) apply identically to both **Removable Drive** and **Directory** exports.
