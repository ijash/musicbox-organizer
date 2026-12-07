use egui_kittest::Harness;
use musicbox_organizer::models::{Device, FileSystem, ProjectTrack};
use musicbox_organizer::ui::{ExportProgressMessage, MusicBoxApp};
use std::path::PathBuf;
use std::sync::mpsc;

#[test]
fn test_export_panel_devices_and_subpath() {
    use egui_kittest::kittest::Queryable;

    let mut app = MusicBoxApp::default();
    let dev = Device::new(
        "/dev/sdb1".to_string(),
        "USB DISK".to_string(),
        16_000_000_000,
        8_000_000_000,
        FileSystem::FAT32,
        Some(PathBuf::from("/media/usb")),
        true,
        false,
    )
    .unwrap();

    app.export_panel.available_devices.push(dev);
    app.export_panel.selected_device_id = Some("/dev/sdb1".to_string());
    app.export_panel.subpath = "my_music".to_string();

    let mut harness = Harness::new_ui_state(
        |ui, state| {
            state.render_central_content(ui);
        },
        app,
    );

    harness.run();

    assert_eq!(harness.state().export_panel.available_devices.len(), 1);
    assert_eq!(
        harness.state().export_panel.selected_device_id.as_deref(),
        Some("/dev/sdb1")
    );
    assert_eq!(harness.state().export_panel.subpath, "my_music");
    assert!(harness.query_by_label("⏏ Eject").is_none());
}

#[test]
fn test_export_panel_reformat_two_step_guard() {
    use egui_kittest::kittest::Queryable;
    use musicbox_organizer::ui::render_export_confirm_contents;

    let mut app = MusicBoxApp::default();
    let dev = Device::new(
        "/dev/sdb1".to_string(),
        "USB DRIVE".to_string(),
        8_000_000_000,
        4_000_000_000,
        FileSystem::FAT32,
        Some(PathBuf::from("/media/usb")),
        true,
        false,
    )
    .unwrap();

    app.export_panel.available_devices.push(dev);
    app.export_panel.selected_device_id = Some("/dev/sdb1".to_string());
    app.project.tracks.push(ProjectTrack {
        index: 0,
        title: "Track 1".to_string(),
        artist: "Artist 1".to_string(),
        file_path: "/music/track1.mp3".to_string(),
    });

    // 1. Normal Export (no reformat): clicking Export Playlist opens confirmation dialog
    assert!(!app.export_panel.show_export_confirm);

    let mut harness = Harness::builder().build_state(
        |ctx, state: &mut MusicBoxApp| {
            render_export_confirm_contents(state, ctx);
        },
        app,
    );

    harness.run();

    // Verify "Confirm Export" button is present and clickable
    let confirm_btn = harness.get_by_label("Confirm Export");
    assert!(!confirm_btn.is_disabled());

    let cancel_btn = harness.get_by_label("Cancel");
    assert!(!cancel_btn.is_disabled());

    // 2. Destructive Reformat Gate: requires checkbox acknowledgment
    harness.state_mut().export_panel.reformat_enabled = true;
    harness.state_mut().export_panel.reformat_ack_checkbox = false;
    harness.run();

    let erase_btn = harness.get_by_label("Erase, Format & Export");
    assert!(
        erase_btn.is_disabled(),
        "Erase button must be disabled before checkbox is checked"
    );

    // Check acknowledgment checkbox
    harness.state_mut().export_panel.reformat_ack_checkbox = true;
    harness.run();

    let erase_btn_active = harness.get_by_label("Erase, Format & Export");
    assert!(
        !erase_btn_active.is_disabled(),
        "Erase button must be enabled once acknowledgment checkbox is checked"
    );
}

#[test]
fn test_export_playlist_click_opens_confirmation_full_app() {
    use egui_kittest::kittest::Queryable;

    let mut app = MusicBoxApp::default();
    let dev = Device::new(
        "/dev/sdb1".to_string(),
        "USB FLASH".to_string(),
        8_000_000_000,
        4_000_000_000,
        FileSystem::FAT32,
        Some(PathBuf::from("/media/usb")),
        true,
        false,
    )
    .unwrap();

    app.export_panel.available_devices.push(dev);
    app.export_panel.selected_device_id = Some("/dev/sdb1".to_string());
    app.project.tracks.push(ProjectTrack {
        index: 0,
        title: "Track Alpha".to_string(),
        artist: "Artist Alpha".to_string(),
        file_path: "/music/track1.mp3".to_string(),
    });

    assert!(!app.export_panel.show_export_confirm);

    let mut harness = Harness::builder()
        .with_size(egui::vec2(960.0, 680.0))
        .build_eframe(|_cc| app);

    harness.run();

    // Click "Export Files" button in bottom action bar -> opens dedicated Export dialog
    let export_btn = harness.get_by_label("📂 Export Files");
    assert!(!export_btn.is_disabled());
    export_btn.click();
    harness.run();

    assert!(harness.state().export_panel.is_open);
}

#[test]
fn test_export_dialog_directory_mode_hides_device_and_reformat() {
    use egui_kittest::kittest::Queryable;
    use musicbox_organizer::models::ExportTargetMode;
    use musicbox_organizer::ui::render_export_dialog_contents;

    let dest_dir = tempfile::tempdir().unwrap();
    let mut app = MusicBoxApp::default();
    app.export_panel.is_open = true;
    app.export_panel.export_mode = ExportTargetMode::Directory;
    app.export_panel.directory_path = dest_dir.path().to_string_lossy().to_string();
    app.project.tracks.push(ProjectTrack {
        index: 0,
        title: "Track Alpha".to_string(),
        artist: "Artist Alpha".to_string(),
        file_path: "/nonexistent_src/track1.mp3".to_string(),
    });

    let mut harness = Harness::builder().build_state(
        |ctx, state: &mut MusicBoxApp| {
            render_export_dialog_contents(state, ctx, 340.0);
        },
        app,
    );
    harness.run();

    assert!(harness.query_by_label("Rescan Devices").is_none());
    assert!(harness.query_by_label("Reformat Media").is_none());
    assert!(harness.query_by_label("Browse").is_some());
    let export_btn = harness.get_by_label("Export");
    assert!(!export_btn.is_disabled());
}

#[test]
fn test_export_dialog_removable_mode_and_browse_mount_guard() {
    use egui_kittest::kittest::Queryable;
    use musicbox_organizer::models::ExportTargetMode;
    use musicbox_organizer::ui::{apply_removable_browse_result, render_export_dialog_contents};

    let mount_dir = tempfile::tempdir().unwrap();
    let in_mount_sub = mount_dir.path().join("playlists");
    std::fs::create_dir_all(&in_mount_sub).unwrap();
    let outside_dir = tempfile::tempdir().unwrap();

    let mut app = MusicBoxApp::default();
    let dev = Device::new(
        "/dev/sdb1".to_string(),
        "sda0".to_string(),
        8_000_000_000,
        4_000_000_000,
        FileSystem::FAT32,
        Some(mount_dir.path().to_path_buf()),
        true,
        false,
    )
    .unwrap();
    app.export_panel.available_devices.push(dev);
    app.export_panel.selected_device_id = Some("/dev/sdb1".to_string());
    app.export_panel.export_mode = ExportTargetMode::RemovableDrive;
    app.export_panel.is_open = true;
    app.project.tracks.push(ProjectTrack {
        index: 0,
        title: "Track Alpha".to_string(),
        artist: "Artist Alpha".to_string(),
        file_path: "/nonexistent_src/track1.mp3".to_string(),
    });

    // Valid in-mount browse updates subpath
    apply_removable_browse_result(&mut app, Some(in_mount_sub));
    assert_eq!(app.export_panel.subpath, "/playlists");
    assert!(app.export_panel.path_validation_error.is_none());

    // Out-of-mount browse sets error and keeps previous valid subpath
    apply_removable_browse_result(&mut app, Some(outside_dir.path().to_path_buf()));
    assert_eq!(app.export_panel.subpath, "/playlists");
    assert!(app.export_panel.path_validation_error.is_some());

    let mut harness = Harness::builder().build_state(
        |ctx, state: &mut MusicBoxApp| {
            render_export_dialog_contents(state, ctx, 340.0);
        },
        app,
    );
    harness.run();

    assert!(
        harness
            .query_by_label("Found 1 removable drive(s)")
            .is_some()
    );
    assert!(harness.query_by_label("Rescan Devices").is_some());
    assert!(harness.query_by_label("Reformat Media").is_some());
    // Out-of-mount validation error disables Export button
    assert!(harness.get_by_label("Export").is_disabled());
}

#[test]
fn test_export_dialog_live_validation_disables_export_on_invalid_path() {
    use egui_kittest::kittest::Queryable;
    use musicbox_organizer::models::ExportTargetMode;
    use musicbox_organizer::ui::{refresh_path_validation, render_export_dialog_contents};

    let mut app = MusicBoxApp::default();
    app.export_panel.is_open = true;
    app.export_panel.export_mode = ExportTargetMode::RemovableDrive;
    app.export_panel.subpath = "../escape".to_string();
    let dev = Device::new(
        "/dev/sdb1".to_string(),
        "USB".to_string(),
        8_000_000_000,
        4_000_000_000,
        FileSystem::FAT32,
        Some(PathBuf::from("/tmp")),
        true,
        false,
    )
    .unwrap();
    app.export_panel.available_devices.push(dev);
    app.export_panel.selected_device_id = Some("/dev/sdb1".to_string());
    app.project.tracks.push(ProjectTrack {
        index: 0,
        title: "Track".to_string(),
        artist: "Artist".to_string(),
        file_path: "/nonexistent_src/t.mp3".to_string(),
    });
    refresh_path_validation(&mut app);

    let mut harness = Harness::builder().build_state(
        |ctx, state: &mut MusicBoxApp| {
            render_export_dialog_contents(state, ctx, 340.0);
        },
        app,
    );
    harness.run();

    assert!(harness.state().export_panel.path_validation_error.is_some());
    assert!(harness.get_by_label("Export").is_disabled());
}

#[test]
fn test_export_progress_channel_messages() {
    let mut app = MusicBoxApp::default();
    let (tx, rx) = mpsc::channel();
    app.export_rx = Some(rx);

    let mut harness = Harness::new_ui_state(
        |ui, state| {
            state.render_central_content(ui);
        },
        app,
    );

    // Started message
    tx.send(ExportProgressMessage::Started { total_tracks: 10 })
        .unwrap();
    harness.state_mut().poll_export_channel();
    assert!(harness.state().export_panel.is_exporting);
    assert_eq!(
        harness.state().export_panel.export_status,
        "Exporting 0/10..."
    );

    // Step message
    tx.send(ExportProgressMessage::Step {
        current: 5,
        total: 10,
        filename: "mbx_aaaa_track.mp3".to_string(),
    })
    .unwrap();
    harness.state_mut().poll_export_channel();
    assert_eq!(harness.state().export_panel.export_progress, 0.5);

    // Finished message
    tx.send(ExportProgressMessage::Finished {
        total_bytes: 10485760,
        files_written: 10,
        files_skipped: 0,
    })
    .unwrap();
    harness.state_mut().poll_export_channel();
    assert!(!harness.state().export_panel.is_exporting);
    assert!(
        harness
            .state()
            .export_panel
            .export_status
            .contains("10.0 MB")
    );
}

#[test]
fn test_reformat_warning_visibility() {
    use egui_kittest::kittest::Queryable;

    let mut app = MusicBoxApp::default();
    let dev = Device::new(
        "/dev/sdb1".to_string(),
        "USB DISK".to_string(),
        16_000_000_000,
        8_000_000_000,
        FileSystem::FAT32,
        Some(PathBuf::from("/media/usb")),
        true,
        false,
    )
    .unwrap();

    app.export_panel.available_devices.push(dev);
    app.export_panel.selected_device_id = Some("/dev/sdb1".to_string());
    app.export_panel.reformat_enabled = false;

    let mut harness = Harness::builder().build_state(
        |ctx, state| {
            musicbox_organizer::ui::render_export_dialog_contents(state, ctx, 340.0);
        },
        app,
    );

    harness.run();

    // Warning should be HIDDEN when reformat_enabled is false
    assert!(
        harness
            .query_by_label("Warning: all existing contents will be erased during export.")
            .is_none(),
        "Warning label must be hidden when Reformat Media is unchecked"
    );

    // Now enable reformat and verify warning appears
    harness.state_mut().export_panel.reformat_enabled = true;
    harness.run();

    // Warning should be VISIBLE when reformat_enabled is true
    let warning_label =
        harness.query_by_label("Warning: all existing contents will be erased during export.");
    assert!(
        warning_label.is_some(),
        "Warning label must be visible when Reformat Media is checked"
    );
}

#[test]
fn test_bottom_bar_export_buttons() {
    use egui_kittest::kittest::Queryable;

    let mut app = MusicBoxApp::default();
    app.project.tracks.push(ProjectTrack {
        index: 0,
        title: "Track 1".to_string(),
        artist: "Artist 1".to_string(),
        file_path: "/music/track1.mp3".to_string(),
    });

    let mut harness = Harness::builder()
        .with_size(egui::vec2(960.0, 680.0))
        .build_eframe(|_cc| app);

    harness.run();

    // Verify Export Files button exists in bottom bar
    let export_files_btn = harness.get_by_label("📂 Export Files");
    assert!(!export_files_btn.is_disabled());

    // Verify Export Catalog button exists in bottom bar
    let export_catalog_btn = harness.get_by_label("📄 Export Catalog");
    assert!(!export_catalog_btn.is_disabled());

    // Click Export Files button -> opens export dialog
    export_files_btn.click();
    harness.run();
    assert!(harness.state().export_panel.is_open);

    // Close export dialog
    harness.state_mut().export_panel.is_open = false;
    harness.run();

    // Click Export Catalog button -> opens catalog dialog
    harness.get_by_label("📄 Export Catalog").click();
    harness.run();
    assert!(harness.state().export_catalog_dialog.is_open);

    // Verify toolbar no longer contains Export Catalog button
    assert!(harness.query_by_label("📄 Export Catalog...").is_none());
}

fn wait_for_export_done(harness: &mut Harness<'_, MusicBoxApp>) {
    let start = std::time::Instant::now();
    while harness.state().export_panel.is_exporting && start.elapsed().as_secs() < 5 {
        harness.state_mut().poll_export_channel();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    harness.state_mut().poll_export_channel();
}

#[test]
fn test_export_conflict_dialog_cancel_skip_and_overwrite() {
    use egui_kittest::kittest::Queryable;
    use musicbox_organizer::models::ExportTargetMode;
    use musicbox_organizer::ui::{
        prepare_export_or_prompt_conflict, render_export_conflict_contents,
    };
    use std::fs;
    use std::io::Write;

    let src_dir = tempfile::tempdir().unwrap();
    let dest_dir = tempfile::tempdir().unwrap();

    let src1 = src_dir.path().join("one.mp3");
    let src2 = src_dir.path().join("two.mp3");
    fs::File::create(&src1)
        .unwrap()
        .write_all(b"NEW_ONE")
        .unwrap();
    fs::File::create(&src2)
        .unwrap()
        .write_all(b"NEW_TWO")
        .unwrap();

    let existing_one = dest_dir.path().join("mbx_aaaa_track_one.mp3");
    let stale_old = dest_dir.path().join("mbx_aaaz_stale.mp3");
    let unrelated = dest_dir.path().join("notes.txt");
    fs::File::create(&existing_one)
        .unwrap()
        .write_all(b"OLD_ONE")
        .unwrap();
    fs::File::create(&stale_old)
        .unwrap()
        .write_all(b"STALE")
        .unwrap();
    fs::File::create(&unrelated)
        .unwrap()
        .write_all(b"KEEP")
        .unwrap();

    let make_app = || {
        let mut app = MusicBoxApp::default();
        app.export_panel.export_mode = ExportTargetMode::Directory;
        app.export_panel.directory_path = dest_dir.path().to_string_lossy().to_string();
        app.project.tracks.push(ProjectTrack {
            index: 0,
            title: "Track One".to_string(),
            artist: "Artist".to_string(),
            file_path: src1.to_string_lossy().to_string(),
        });
        app.project.tracks.push(ProjectTrack {
            index: 1,
            title: "Track Two".to_string(),
            artist: "Artist".to_string(),
            file_path: src2.to_string_lossy().to_string(),
        });
        app
    };

    // 1. Preflight detects existing mbx_*.mp3 and opens single conflict modal with zero writes beforehand
    let mut app_cancel = make_app();
    prepare_export_or_prompt_conflict(&mut app_cancel);
    assert!(app_cancel.export_panel.show_conflict_dialog);
    assert!(!app_cancel.export_panel.is_exporting);
    assert_eq!(fs::read(&existing_one).unwrap(), b"OLD_ONE");
    assert!(!dest_dir.path().join("mbx_aaab_track_two.mp3").exists());

    let mut cancel_harness = Harness::builder().build_state(
        |ctx, state: &mut MusicBoxApp| {
            render_export_conflict_contents(state, ctx);
        },
        app_cancel,
    );
    cancel_harness.run();
    assert!(cancel_harness.query_by_label("Overwrite").is_some());
    assert!(cancel_harness.query_by_label("Skip").is_some());
    cancel_harness.get_by_label("Cancel").click();
    cancel_harness.run();

    assert!(!cancel_harness.state().export_panel.show_conflict_dialog);
    assert!(!cancel_harness.state().export_panel.is_exporting);
    assert_eq!(fs::read(&existing_one).unwrap(), b"OLD_ONE");
    assert!(stale_old.exists());
    assert!(!dest_dir.path().join("mbx_aaab_track_two.mp3").exists());

    // 2. Skip preserves existing files, skips colliding filename, copies non-colliding track
    let mut app_skip = make_app();
    prepare_export_or_prompt_conflict(&mut app_skip);
    assert!(app_skip.export_panel.show_conflict_dialog);

    let mut skip_harness = Harness::builder().build_state(
        |ctx, state: &mut MusicBoxApp| {
            render_export_conflict_contents(state, ctx);
        },
        app_skip,
    );
    skip_harness.run();
    skip_harness.get_by_label("Skip").click();
    skip_harness.run();
    wait_for_export_done(&mut skip_harness);

    assert_eq!(fs::read(&existing_one).unwrap(), b"OLD_ONE");
    assert!(stale_old.exists());
    assert_eq!(
        fs::read(dest_dir.path().join("mbx_aaab_track_two.mp3")).unwrap(),
        b"NEW_TWO"
    );
    assert_eq!(fs::read(&unrelated).unwrap(), b"KEEP");

    // 3. Overwrite removes all existing mbx_*.mp3 files, writes new playlist, keeps notes.txt
    let mut app_overwrite = make_app();
    prepare_export_or_prompt_conflict(&mut app_overwrite);
    assert!(app_overwrite.export_panel.show_conflict_dialog);

    let mut overwrite_harness = Harness::builder().build_state(
        |ctx, state: &mut MusicBoxApp| {
            render_export_conflict_contents(state, ctx);
        },
        app_overwrite,
    );
    overwrite_harness.run();
    overwrite_harness.get_by_label("Overwrite").click();
    overwrite_harness.run();
    wait_for_export_done(&mut overwrite_harness);

    assert_eq!(fs::read(&existing_one).unwrap(), b"NEW_ONE");
    assert_eq!(
        fs::read(dest_dir.path().join("mbx_aaab_track_two.mp3")).unwrap(),
        b"NEW_TWO"
    );
    assert!(!stale_old.exists());
    assert_eq!(fs::read(&unrelated).unwrap(), b"KEEP");
}
