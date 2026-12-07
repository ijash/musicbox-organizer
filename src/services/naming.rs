//! Exported MP3 file naming contract: `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`
//! Uses fixed 4-letter lowercase base-26 order codes (`aaaa`..`zzzz`, 456,976 tracks)
//! and caps exported filenames at 128 bytes (maximum 115 bytes for the suffix).
//!
//! cite: Constitution v2.0.0 Principle IX, data-model.md Naming Contract Constants

use std::path::Path;

pub const EXPORT_PREFIX: &str = "mbx";
pub const CODE_WIDTH: usize = 4;
pub const MAX_TRACKS: u32 = 456_976; // 26^4
pub const MAX_FILENAME_BYTES: usize = 128;
pub const MAX_SUFFIX_BYTES: usize = 115; // 128 - ("mbx_".len() + 4 + "_".len() + ".mp3".len())

const ALPHABET: &[u8; 26] = b"abcdefghijklmnopqrstuvwxyz";
const BASE: u32 = 26;
const BASE_SQ: u32 = BASE * BASE;
const BASE_CUBE: u32 = BASE_SQ * BASE;

/// Encodes a 0-based track index into a fixed 4-letter lowercase base-26 order code (`aaaa`..`zzzz`).
///
/// # Errors
/// Returns an error when `index >= MAX_TRACKS` (`456_976`).
pub fn encode_order_code(index: u32) -> Result<String, String> {
    if index >= MAX_TRACKS {
        return Err(format!(
            "Track index {} exceeds max {}",
            index,
            MAX_TRACKS - 1
        ));
    }

    let c0 = (index / BASE_CUBE) as usize;
    let r0 = index % BASE_CUBE;
    let c1 = (r0 / BASE_SQ) as usize;
    let r1 = r0 % BASE_SQ;
    let c2 = (r1 / BASE) as usize;
    let c3 = (r1 % BASE) as usize;

    let mut code = String::with_capacity(CODE_WIDTH);
    code.push(ALPHABET[c0] as char);
    code.push(ALPHABET[c1] as char);
    code.push(ALPHABET[c2] as char);
    code.push(ALPHABET[c3] as char);
    Ok(code)
}

/// Decodes a fixed 4-letter lowercase base-26 order code (`aaaa`..`zzzz`) to a 0-based track index.
///
/// # Errors
/// Returns an error when `code` does not consist of exactly 4 lowercase ASCII letters.
pub fn decode_order_code(code: &str) -> Result<u32, String> {
    let bytes = code.as_bytes();
    if bytes.len() != CODE_WIDTH {
        return Err(format!(
            "Order code must be exactly {} lowercase ASCII letters, got '{}' ({} bytes)",
            CODE_WIDTH,
            code,
            bytes.len()
        ));
    }

    for &b in bytes {
        if !b.is_ascii_lowercase() {
            return Err(format!(
                "Invalid character '{}' in order code '{}'",
                b as char, code
            ));
        }
    }

    let c0 = (bytes[0] - b'a') as u32;
    let c1 = (bytes[1] - b'a') as u32;
    let c2 = (bytes[2] - b'a') as u32;
    let c3 = (bytes[3] - b'a') as u32;

    Ok(c0 * BASE_CUBE + c1 * BASE_SQ + c2 * BASE + c3)
}

/// Parses a filename against the complete export contract `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`.
/// Returns `Some((code, suffix))` only when the entire filename satisfies the contract.
/// cite: data-model.md ParsedExportFilename.code, ParsedExportFilename.suffix
pub fn parse_export_filename(filename: &str) -> Option<(&str, &str)> {
    let rest = filename.strip_prefix("mbx_")?;
    let body = rest.strip_suffix(".mp3")?;
    let bytes = body.as_bytes();

    // Must contain 4-letter code + '_' + at least 1 suffix character.
    if bytes.len() < CODE_WIDTH + 2 {
        return None;
    }

    if !bytes[..CODE_WIDTH].iter().all(u8::is_ascii_lowercase) {
        return None;
    }
    if bytes[CODE_WIDTH] != b'_' {
        return None;
    }

    let suffix_bytes = &bytes[CODE_WIDTH + 1..];
    if suffix_bytes.is_empty()
        || !suffix_bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
    {
        return None;
    }

    Some((&body[..CODE_WIDTH], &body[CODE_WIDTH + 1..]))
}

/// Returns `true` when `filename` matches the complete export contract `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`.
pub fn is_valid_export_filename(filename: &str) -> bool {
    parse_export_filename(filename).is_some()
}

/// Returns `true` when a destination filename matches `mbx_*.mp3` (case-insensitive for FAT32/Windows/macOS).
pub fn is_existing_export_mp3(filename: &str) -> bool {
    let lower = filename.to_ascii_lowercase();
    lower.starts_with("mbx_") && lower.ends_with(".mp3")
}

/// Removes one leading `mbx_<code>_` prefix when `filename` satisfies the complete contract.
/// Leaves non-contract filenames unchanged.
pub fn strip_export_prefix(filename: &str) -> String {
    if let Some((_code, suffix)) = parse_export_filename(filename) {
        format!("{}.mp3", suffix)
    } else {
        filename.to_string()
    }
}

/// Derives the logical track stem on import by stripping one valid `mbx_<code>_` prefix when present.
pub fn normalize_import_stem(filename: &str) -> String {
    let logical_name = strip_export_prefix(filename);
    Path::new(&logical_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.trim().is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| "track".to_string())
}

/// Sanitizes a string into a contract-compliant suffix matching `[a-z0-9_]+`.
/// Converts uppercase ASCII letters to lowercase, replaces spaces, hyphens, punctuation,
/// and non-ASCII characters with `_`, collapses repeated `_`, trims leading/trailing `_`,
/// truncates to `MAX_SUFFIX_BYTES` (115), re-trims trailing `_`, and falls back to `"track"`.
pub fn sanitize_suffix(input: &str) -> String {
    let mut slug = String::with_capacity(input.len().min(MAX_SUFFIX_BYTES));
    let mut prev_underscore = false;

    for c in input.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
            prev_underscore = false;
        } else if !prev_underscore {
            slug.push('_');
            prev_underscore = true;
        }
    }

    let trimmed = slug.trim_matches('_');
    let capped = if trimmed.len() > MAX_SUFFIX_BYTES {
        &trimmed[..MAX_SUFFIX_BYTES]
    } else {
        trimmed
    };
    let final_suffix = capped.trim_matches('_');

    if final_suffix.is_empty() {
        "track".to_string()
    } else {
        final_suffix.to_string()
    }
}

/// Formats an exported MP3 filename with an already-validated 4-letter order code.
///
/// # Errors
/// Returns an error if `code` is not a valid 4-letter lowercase order code.
pub fn format_export_filename_with_code(
    code: &str,
    id3_title: &str,
    original_filename: &str,
) -> Result<String, String> {
    decode_order_code(code)?;
    let source = if !id3_title.trim().is_empty() {
        id3_title.trim().to_string()
    } else {
        normalize_import_stem(original_filename)
    };

    let suffix = sanitize_suffix(&source);
    Ok(format!("{}_{}_{}.mp3", EXPORT_PREFIX, code, suffix))
}

/// Formats an exported MP3 filename from track index and source filename (`mbx_<code>_<suffix>.mp3`).
///
/// # Errors
/// Returns an error when `track_index >= MAX_TRACKS`.
pub fn format_export_filename(track_index: u32, original_filename: &str) -> Result<String, String> {
    let code = encode_order_code(track_index)?;
    format_export_filename_with_code(&code, "", original_filename)
}

/// Formats an exported MP3 filename prioritizing ID3 title (`mbx_<code>_<suffix>.mp3`).
/// Falls back to the logical source filename stem (stripping one valid `mbx_<code>_` prefix)
/// when `id3_title` is empty after trimming.
///
/// # Errors
/// Returns an error when `track_index >= MAX_TRACKS`.
pub fn format_export_filename_from_title(
    track_index: u32,
    id3_title: &str,
    original_filename: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let code = encode_order_code(track_index).map_err(Box::<dyn std::error::Error>::from)?;
    format_export_filename_with_code(&code, id3_title, original_filename)
        .map_err(Box::<dyn std::error::Error>::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base26_boundaries() {
        assert_eq!(encode_order_code(0).unwrap(), "aaaa");
        assert_eq!(encode_order_code(1).unwrap(), "aaab");
        assert_eq!(encode_order_code(25).unwrap(), "aaaz");
        assert_eq!(encode_order_code(26).unwrap(), "aaba");
        assert_eq!(encode_order_code(675).unwrap(), "aazz");
        assert_eq!(encode_order_code(676).unwrap(), "abaa");
        assert_eq!(encode_order_code(17_575).unwrap(), "azzz");
        assert_eq!(encode_order_code(17_576).unwrap(), "baaa");
        assert_eq!(encode_order_code(456_975).unwrap(), "zzzz");
        assert!(encode_order_code(456_976).is_err());
    }

    #[test]
    fn test_decode_order_code_round_trip() {
        for idx in [0, 1, 25, 26, 675, 676, 17_575, 17_576, 100_000, 456_975] {
            let code = encode_order_code(idx).unwrap();
            assert_eq!(decode_order_code(&code).unwrap(), idx);
        }
        assert!(decode_order_code("AAAA").is_err());
        assert!(decode_order_code("aaa1").is_err());
        assert!(decode_order_code("aaa").is_err());
        assert!(decode_order_code("aaaaa").is_err());
    }

    #[test]
    fn test_parse_and_strip_strict_contract() {
        assert_eq!(
            parse_export_filename("mbx_aaaa_my_song.mp3"),
            Some(("aaaa", "my_song"))
        );
        assert_eq!(strip_export_prefix("mbx_aaab_my_song.mp3"), "my_song.mp3");
        // Strips only one prefix on nested contract names.
        assert_eq!(
            strip_export_prefix("mbx_aaaa_mbx_aaab_song.mp3"),
            "mbx_aaab_song.mp3"
        );

        // Invalid contract variants must not match or strip.
        for invalid in [
            "mbx_1234_song.mp3",
            "mbx_abc_song.mp3",
            "mbx_abcde_song.mp3",
            "mbx_AAAA_song.mp3",
            "mbx_aaaa_MySong.mp3",
            "mbx_aaaa_my-song.mp3",
            "mbx_aaaa_.mp3",
            "mbx_song.mp3",
            "mbx_aaaa_song.MP3",
            "AAAA-song.mp3",
        ] {
            assert!(
                !is_valid_export_filename(invalid),
                "should reject {invalid}"
            );
            assert_eq!(strip_export_prefix(invalid), invalid);
        }
    }

    #[test]
    fn test_sanitize_suffix_rules_and_length_cap() {
        assert_eq!(
            sanitize_suffix("My Song (Live) - 2026!"),
            "my_song_live_2026"
        );
        assert_eq!(sanitize_suffix("___a___b___"), "a_b");
        assert_eq!(sanitize_suffix("Track-01 (Live)"), "track_01_live");
        assert_eq!(sanitize_suffix("!!! ♪♪♪"), "track");
        assert_eq!(sanitize_suffix(""), "track");

        let long_input = format!("{}_tail", "a".repeat(114));
        let capped = sanitize_suffix(&long_input);
        assert_eq!(capped, "a".repeat(114));
        assert!(capped.len() <= MAX_SUFFIX_BYTES);
    }

    #[test]
    fn test_format_export_filename_from_title_and_fallback() {
        let from_title = format_export_filename_from_title(26, "File Name", "song.mp3").unwrap();
        assert_eq!(from_title, "mbx_aaba_file_name.mp3");
        assert!(is_valid_export_filename(&from_title));
        assert!(from_title.len() <= MAX_FILENAME_BYTES);

        let fallback = format_export_filename_from_title(0, "   ", "My Song (Remix).MP3").unwrap();
        assert_eq!(fallback, "mbx_aaaa_my_song_remix.mp3");

        // Re-exporting a previously exported file with empty title strips one prefix.
        let reexport = format_export_filename_from_title(1, "", "mbx_zzzz_my_song.mp3").unwrap();
        assert_eq!(reexport, "mbx_aaab_my_song.mp3");

        // Total length never exceeds 128 bytes even for huge titles.
        let huge = format_export_filename_from_title(0, &"x".repeat(300), "a.mp3").unwrap();
        assert_eq!(huge.len(), MAX_FILENAME_BYTES);
        assert!(is_valid_export_filename(&huge));
    }

    #[test]
    fn test_is_existing_export_mp3() {
        assert!(is_existing_export_mp3("mbx_aaaa_song.mp3"));
        assert!(is_existing_export_mp3("MBX_AAAA_SONG.MP3"));
        assert!(is_existing_export_mp3("mbx_old.mp3"));
        assert!(!is_existing_export_mp3("song.mp3"));
        assert!(!is_existing_export_mp3("mbx_aaaa_song.txt"));
        assert!(!is_existing_export_mp3("notes.txt"));
    }
}
