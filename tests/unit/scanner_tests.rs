use musicbox_organizer::services::scanner::DirectoryScanner;
use std::fs::{self, File};
use tempfile::tempdir;

#[test]
fn test_scanner_finds_only_mp3_files_in_root() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    File::create(root.join("b_song.mp3")).unwrap();
    File::create(root.join("a_song.mp3")).unwrap();

    File::create(root.join("notes.txt")).unwrap();
    File::create(root.join("cover.jpg")).unwrap();

    let sub = root.join("subdir");
    fs::create_dir(&sub).unwrap();
    File::create(sub.join("sub_song.mp3")).unwrap();

    let scanner = DirectoryScanner::new();
    let results = scanner.scan_directory(root).unwrap();

    assert_eq!(results.len(), 2);
    assert_eq!(results[0].original_filename, "a_song.mp3");
    assert_eq!(results[0].index, 0);
    assert_eq!(results[0].xxyy_prefix, "aaaa");

    assert_eq!(results[1].original_filename, "b_song.mp3");
    assert_eq!(results[1].index, 1);
    assert_eq!(results[1].xxyy_prefix, "aaab");
}

#[test]
fn test_scanner_strict_import_prefix_stripping() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let valid_path = root.join("mbx_aaab_my_song.mp3");
    let nested_path = root.join("mbx_aaaa_mbx_aaab_nested.mp3");
    let invalid_digits = root.join("mbx_1234_bad.mp3");
    let invalid_upper = root.join("mbx_AAAA_upper.mp3");
    let invalid_hyphen = root.join("mbx_aaaa_my-song.mp3");

    for p in [
        &valid_path,
        &nested_path,
        &invalid_digits,
        &invalid_upper,
        &invalid_hyphen,
    ] {
        File::create(p).unwrap();
    }

    let scanner = DirectoryScanner::new();
    let results = scanner.scan_directory(root).unwrap();
    assert_eq!(results.len(), 5);

    let by_path = |path: &std::path::Path| {
        results
            .iter()
            .find(|t| t.file_path == path)
            .expect("scanned track present")
    };

    // Valid contract strips one prefix without modifying file on disk.
    let valid_track = by_path(&valid_path);
    assert_eq!(valid_track.original_filename, "my_song.mp3");
    assert_eq!(valid_track.metadata.title, "my_song");
    assert!(valid_path.exists());

    // Nested contract strips exactly one prefix.
    let nested_track = by_path(&nested_path);
    assert_eq!(nested_track.original_filename, "mbx_aaab_nested.mp3");
    assert_eq!(nested_track.metadata.title, "mbx_aaab_nested");

    // Non-contract mbx_* names are NOT stripped.
    assert_eq!(
        by_path(&invalid_digits).original_filename,
        "mbx_1234_bad.mp3"
    );
    assert_eq!(
        by_path(&invalid_upper).original_filename,
        "mbx_AAAA_upper.mp3"
    );
    assert_eq!(
        by_path(&invalid_hyphen).original_filename,
        "mbx_aaaa_my-song.mp3"
    );
}

#[test]
fn test_scanner_empty_dir() {
    let dir = tempdir().unwrap();
    let scanner = DirectoryScanner::new();
    let results = scanner.scan_directory(dir.path()).unwrap();
    assert!(results.is_empty());
}
