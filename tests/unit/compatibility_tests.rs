use musicbox_organizer::services::compatibility::CompatibilityService;
use musicbox_organizer::services::naming::{self, MAX_SUFFIX_BYTES};

#[test]
fn test_lexicographic_ascii_sort_integrity() {
    let service = CompatibilityService::new();

    let mut names = Vec::new();
    for i in 0..1000 {
        let name = naming::format_export_filename(i, "track.mp3").unwrap();
        names.push(name);
    }

    let original = names.clone();
    names.sort();
    assert_eq!(names, original);

    let report = service.validate_filenames(&names);
    assert!(report.is_sorted);
    assert!(report.ascii_violations.is_empty());
    assert!(report.length_violations.is_empty());
    assert!(report.format_violations.is_empty());
    assert!(report.overall_compatible);
}

#[test]
fn test_non_ascii_filename_detection_and_sanitization() {
    let service = CompatibilityService::new();

    let clean = "mbx_aaaa_song_title_1.mp3";
    let unicode_cyrillic = "песня.mp3";
    let unicode_emoji = "track_🔥.mp3";

    assert!(service.is_ascii_only(clean));
    assert!(!service.is_ascii_only(unicode_cyrillic));
    assert!(!service.is_ascii_only(unicode_emoji));

    let sanitized = service.sanitize_filename("my_🔥_песня.mp3");
    assert!(service.is_ascii_only(&sanitized));
    assert!(!sanitized.contains('🔥'));
}

#[test]
fn test_path_length_validation_128_byte_limit() {
    let service = CompatibilityService::new();

    let max_ok = format!("mbx_aaaa_{}.mp3", "a".repeat(MAX_SUFFIX_BYTES));
    assert_eq!(max_ok.len(), 128);
    let too_long = format!("mbx_aaab_{}.mp3", "a".repeat(MAX_SUFFIX_BYTES + 1));
    assert_eq!(too_long.len(), 129);

    let report = service.validate_filenames(&[max_ok, too_long]);
    assert_eq!(report.length_violations.len(), 1);
    assert!(!report.overall_compatible);
}

#[test]
fn test_rejects_legacy_xxyy_and_duplicate_codes() {
    let service = CompatibilityService::new();

    let legacy_report = service.validate_filenames(&["AAAA-song.mp3".to_string()]);
    assert_eq!(legacy_report.format_violations.len(), 1);
    assert!(!legacy_report.overall_compatible);

    let dup_code_report = service.validate_filenames(&[
        "mbx_aaaa_alpha.mp3".to_string(),
        "mbx_aaaa_beta.mp3".to_string(),
    ]);
    assert!(!dup_code_report.is_sorted);
    assert!(!dup_code_report.overall_compatible);
}
