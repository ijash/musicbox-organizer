use musicbox_organizer::models::UserPreferences;
use tempfile::tempdir;

#[test]
fn test_user_preferences_load_save() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // Default should be dark mode
    let default_prefs = UserPreferences::load_from_dir(root);
    assert!(default_prefs.dark_mode);
    assert!(default_prefs.formats.txt);
    assert!(default_prefs.formats.rtf);

    // Save modified
    let mut modified = default_prefs;
    modified.dark_mode = false;
    modified.formats.rtf = false;
    modified
        .save_to_dir(root)
        .expect("Failed to save preferences");

    // Reload and check
    let reloaded = UserPreferences::load_from_dir(root);
    assert!(!reloaded.dark_mode);
    assert!(reloaded.formats.txt);
    assert!(!reloaded.formats.rtf);
}

#[test]
fn test_user_preferences_export_mode_paths_and_fallbacks() {
    use musicbox_organizer::models::{ExportTargetMode, default_export_directory_string};

    let dir = tempdir().unwrap();
    let root = dir.path();

    let default_prefs = UserPreferences::load_from_dir(root);
    assert_eq!(default_prefs.export_mode, ExportTargetMode::RemovableDrive);
    assert_eq!(default_prefs.export_device_subpath, "/music");
    assert_eq!(
        default_prefs.export_directory_path,
        default_export_directory_string()
    );
    assert!(
        default_prefs
            .export_directory_path
            .ends_with("musicbox_export")
    );

    let mut modified = default_prefs;
    modified.export_mode = ExportTargetMode::Directory;
    modified.export_device_subpath = "/playlists".to_string();
    modified.export_directory_path = "/tmp/custom_musicbox".to_string();
    modified.save_to_dir(root).unwrap();

    let reloaded = UserPreferences::load_from_dir(root);
    assert_eq!(reloaded.export_mode, ExportTargetMode::Directory);
    assert_eq!(reloaded.export_device_subpath, "/playlists");
    assert_eq!(reloaded.export_directory_path, "/tmp/custom_musicbox");

    // Empty strings fall back to defaults
    let mut empty_paths = reloaded;
    empty_paths.export_device_subpath = "   ".to_string();
    empty_paths.export_directory_path = "".to_string();
    empty_paths.save_to_dir(root).unwrap();

    let normalized = UserPreferences::load_from_dir(root);
    assert_eq!(normalized.export_device_subpath, "/music");
    assert_eq!(
        normalized.export_directory_path,
        default_export_directory_string()
    );
}
