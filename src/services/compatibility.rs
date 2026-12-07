use crate::models::{CompatibilityReport, DeviceProfile};
use crate::services::naming;
use std::collections::HashSet;
use std::error::Error;
use std::fs;
use std::path::Path;

/// Service for verifying primitive device compatibility and ASCII sort safety.
/// cite: Constitution v2.0.0 Principle IX, contracts/naming-and-export-contract.md
pub struct CompatibilityService {
    profile: DeviceProfile,
}

impl Default for CompatibilityService {
    fn default() -> Self {
        Self::new()
    }
}

impl CompatibilityService {
    pub fn new() -> Self {
        Self {
            profile: DeviceProfile::portable_player(),
        }
    }

    pub fn with_profile(profile: DeviceProfile) -> Self {
        Self { profile }
    }

    /// Checks whether a filename contains only ASCII characters.
    pub fn is_ascii_only(&self, text: &str) -> bool {
        text.is_ascii()
    }

    /// Replaces non-ASCII or control characters with `_`.
    pub fn sanitize_filename(&self, raw: &str) -> String {
        raw.chars()
            .map(|ch| {
                if ch.is_ascii() && !ch.is_control() {
                    ch
                } else {
                    '_'
                }
            })
            .collect()
    }

    /// Validates filenames against `^mbx_[a-z]{4}_[a-z0-9_]+\.mp3$`, unique order codes,
    /// raw ASCII sort order, ASCII-only bytes, and `profile.max_path` (128 bytes default).
    pub fn validate_filenames(&self, filenames: &[String]) -> CompatibilityReport {
        let total_files = filenames.len();
        let mut ascii_violations = Vec::new();
        let mut length_violations = Vec::new();
        let mut format_violations = Vec::new();

        let mut sorted_copy = filenames.to_vec();
        sorted_copy.sort();

        let mut seen_codes: HashSet<&str> = HashSet::new();
        let mut has_code_collision = false;

        for name in filenames {
            if !self.is_ascii_only(name) {
                ascii_violations.push(name.clone());
            }

            if name.len() > self.profile.max_path {
                length_violations.push(name.clone());
            }

            match naming::parse_export_filename(name) {
                Some((code, _suffix)) => {
                    if !seen_codes.insert(code) {
                        has_code_collision = true;
                    }
                }
                None => {
                    format_violations.push(name.clone());
                }
            }
        }

        let is_sorted = (filenames == sorted_copy.as_slice()) && !has_code_collision;

        let overall_compatible = is_sorted
            && ascii_violations.is_empty()
            && length_violations.is_empty()
            && format_violations.is_empty();

        CompatibilityReport {
            total_files,
            is_sorted,
            ascii_violations,
            length_violations,
            format_violations,
            overall_compatible,
        }
    }

    /// Audits all MP3 files in `dir` against the export naming contract.
    pub fn validate_directory(&self, dir: &Path) -> Result<CompatibilityReport, Box<dyn Error>> {
        let mut files = Vec::new();

        if !dir.is_dir() {
            return Err(format!("'{}' is not a directory", dir.display()).into());
        }

        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                let is_mp3 = path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("mp3"));
                if is_mp3 && let Some(name) = path.file_name() {
                    files.push(name.to_string_lossy().to_string());
                }
            }
        }

        files.sort();
        Ok(self.validate_filenames(&files))
    }
}
