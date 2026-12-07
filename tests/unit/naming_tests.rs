use musicbox_organizer::models::{OrganizerTrack, SessionState, TrackMetadata};
use musicbox_organizer::services::naming::{
    MAX_FILENAME_BYTES, MAX_SUFFIX_BYTES, MAX_TRACKS, decode_order_code, encode_order_code,
    format_export_filename, format_export_filename_from_title, is_valid_export_filename,
    normalize_import_stem, sanitize_suffix, strip_export_prefix,
};
use std::path::PathBuf;

#[test]
fn test_base26_order_code_sequences() {
    assert_eq!(MAX_TRACKS, 456_976);
    assert_eq!(encode_order_code(0).unwrap(), "aaaa");
    assert_eq!(encode_order_code(1).unwrap(), "aaab");
    assert_eq!(encode_order_code(25).unwrap(), "aaaz");
    assert_eq!(encode_order_code(26).unwrap(), "aaba");
    assert_eq!(encode_order_code(675).unwrap(), "aazz");
    assert_eq!(encode_order_code(676).unwrap(), "abaa");
    assert_eq!(encode_order_code(17_575).unwrap(), "azzz");
    assert_eq!(encode_order_code(17_576).unwrap(), "baaa");
    assert_eq!(encode_order_code(456_975).unwrap(), "zzzz");
}

#[test]
fn test_order_code_round_trip_and_invalid_inputs() {
    for idx in [0, 1, 25, 26, 675, 676, 17_575, 17_576, 250_000, 456_975] {
        let code = encode_order_code(idx).unwrap();
        assert_eq!(decode_order_code(&code).unwrap(), idx);
    }

    assert!(encode_order_code(456_976).is_err());
    assert!(decode_order_code("AAAA").is_err());
    assert!(decode_order_code("aaa1").is_err());
    assert!(decode_order_code("aaa").is_err());
    assert!(decode_order_code("aaaaa").is_err());
}

#[test]
fn test_format_export_filename_and_duplicate_titles() {
    assert_eq!(
        format_export_filename(0, "song.mp3").unwrap(),
        "mbx_aaaa_song.mp3"
    );
    assert_eq!(
        format_export_filename(1, "Track-01 (Live)!.MP3").unwrap(),
        "mbx_aaab_track_01_live.mp3"
    );

    // Identical titles remain distinct via order code.
    let first = format_export_filename_from_title(0, "Intro", "a.mp3").unwrap();
    let second = format_export_filename_from_title(1, "Intro", "b.mp3").unwrap();
    assert_eq!(first, "mbx_aaaa_intro.mp3");
    assert_eq!(second, "mbx_aaab_intro.mp3");
    assert_ne!(first, second);
}

#[test]
fn test_sanitize_suffix_and_128_byte_cap() {
    assert_eq!(
        sanitize_suffix("My Song (Live) - 2026!"),
        "my_song_live_2026"
    );
    assert_eq!(sanitize_suffix("!!! ♪♪♪"), "track");
    assert_eq!(sanitize_suffix("   "), "track");

    // Truncating on a trailing underscore removes the trailing underscore cleanly.
    let boundary_title = format!("{}_extra", "a".repeat(MAX_SUFFIX_BYTES - 1));
    let name = format_export_filename_from_title(0, &boundary_title, "s.mp3").unwrap();
    assert!(is_valid_export_filename(&name));
    assert!(name.len() <= MAX_FILENAME_BYTES);
    assert!(!name.ends_with("_.mp3"));

    // Very long ASCII title caps exactly at 128 bytes.
    let long_name = format_export_filename_from_title(0, &"z".repeat(300), "s.mp3").unwrap();
    assert_eq!(long_name.len(), MAX_FILENAME_BYTES);
    assert!(is_valid_export_filename(&long_name));
}

#[test]
fn test_strict_import_prefix_stripping() {
    assert_eq!(strip_export_prefix("mbx_aaab_my_song.mp3"), "my_song.mp3");
    assert_eq!(normalize_import_stem("mbx_aaab_my_song.mp3"), "my_song");

    // Strips exactly one prefix on nested contract filenames.
    assert_eq!(
        strip_export_prefix("mbx_aaaa_mbx_aaab_my_song.mp3"),
        "mbx_aaab_my_song.mp3"
    );

    // Invalid mbx_ forms must not be stripped.
    for invalid in [
        "mbx_1234_song.mp3",
        "mbx_abc_song.mp3",
        "mbx_AAAA_song.mp3",
        "mbx_aaaa_MySong.mp3",
        "mbx_aaaa_my-song.mp3",
        "mbx_aaaa_.mp3",
        "mbx_song.mp3",
    ] {
        assert_eq!(strip_export_prefix(invalid), invalid);
    }
}

#[test]
fn test_reorder_and_sequence_update() {
    let mut state = SessionState::new(PathBuf::from("/tmp"));
    state.tracks = vec![
        OrganizerTrack::new(
            0,
            PathBuf::from("first.mp3"),
            TrackMetadata::default(),
            "aaaa".into(),
        ),
        OrganizerTrack::new(
            1,
            PathBuf::from("second.mp3"),
            TrackMetadata::default(),
            "aaab".into(),
        ),
    ];

    state.move_track(1, 0).unwrap();

    assert_eq!(state.tracks[0].original_filename, "second.mp3");
    assert_eq!(state.tracks[0].index, 0);
    assert_eq!(state.tracks[0].xxyy_prefix, "aaaa");
    assert_eq!(state.tracks[0].formatted_filename(), "mbx_aaaa_second.mp3");

    assert_eq!(state.tracks[1].original_filename, "first.mp3");
    assert_eq!(state.tracks[1].index, 1);
    assert_eq!(state.tracks[1].xxyy_prefix, "aaab");
    assert_eq!(state.tracks[1].formatted_filename(), "mbx_aaab_first.mp3");
}
