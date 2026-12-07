use musicbox_organizer::services::id3_service::Id3Service;
use std::fs::{self, File};
use std::path::Path;
use tempfile::tempdir;

#[test]
fn test_read_and_write_id3_tags() {
    let dir = tempdir().unwrap();
    let sample_src = Path::new("assets/mp3-sample/sample-3s.mp3");
    let test_file = dir.path().join("test.mp3");

    fs::copy(sample_src, &test_file).expect("Failed to copy sample mp3");

    let service = Id3Service::new();

    let mut meta = service.read_tags(&test_file).expect("Failed to read tags");
    assert!(!meta.title.is_empty() || meta.title == "test");

    meta.title = "New Song Title".to_string();
    meta.artist = "New Artist Name".to_string();
    meta.album = "New Album Name".to_string();
    meta.track_number = Some(42);

    service
        .write_tags(&test_file, &meta)
        .expect("Failed to write tags");

    let updated = service
        .read_tags(&test_file)
        .expect("Failed to read updated tags");
    assert_eq!(updated.title, "New Song Title");
    assert_eq!(updated.artist, "New Artist Name");
    assert_eq!(updated.album, "New Album Name");
    assert_eq!(updated.track_number, Some(42));
}

#[test]
fn test_read_tags_fallback_strips_only_valid_mbx_contract() {
    let dir = tempdir().unwrap();
    let valid_empty = dir.path().join("mbx_aaab_my_song.mp3");
    let invalid_empty = dir.path().join("mbx_1234_my_song.mp3");
    File::create(&valid_empty).unwrap();
    File::create(&invalid_empty).unwrap();

    let service = Id3Service::new();
    let valid_meta = service.read_tags(&valid_empty).unwrap();
    assert_eq!(valid_meta.title, "my_song");

    let invalid_meta = service.read_tags(&invalid_empty).unwrap();
    assert_eq!(invalid_meta.title, "mbx_1234_my_song");
}

#[test]
fn test_rename_with_mbx_contract_prefix() {
    let dir = tempdir().unwrap();
    let sample_src = Path::new("assets/mp3-sample/sample-3s.mp3");
    let test_file = dir.path().join("Song (Live).mp3");
    fs::copy(sample_src, &test_file).unwrap();

    let service = Id3Service::new();
    let renamed = service
        .apply_xxyy_rename(&test_file, 0)
        .expect("Failed to rename");

    assert_eq!(
        renamed.file_name().unwrap().to_string_lossy(),
        "mbx_aaaa_song_live.mp3"
    );
    assert!(renamed.exists());
    assert!(!test_file.exists());

    // Renaming a valid contract file strips one prefix instead of stacking.
    let renamed2 = service
        .apply_xxyy_rename(&renamed, 1)
        .expect("Failed to rename second time");
    assert_eq!(
        renamed2.file_name().unwrap().to_string_lossy(),
        "mbx_aaab_song_live.mp3"
    );

    // Invalid mbx_ prefix is NOT stripped before formatting.
    let invalid_file = dir.path().join("mbx_1234_keep.mp3");
    fs::copy(sample_src, &invalid_file).unwrap();
    let renamed_invalid = service
        .apply_xxyy_rename(&invalid_file, 2)
        .expect("Failed to rename invalid prefix file");
    assert_eq!(
        renamed_invalid.file_name().unwrap().to_string_lossy(),
        "mbx_aaac_mbx_1234_keep.mp3"
    );
}
