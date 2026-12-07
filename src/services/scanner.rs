use crate::models::{OrganizerTrack, TrackMetadata};
use crate::services::naming;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

pub struct DirectoryScanner;

impl Default for DirectoryScanner {
    fn default() -> Self {
        Self::new()
    }
}

impl DirectoryScanner {
    pub fn new() -> Self {
        Self
    }

    /// Scans only the root level of `dir` for `.mp3` files (non-recursive).
    /// Strips one leading valid `mbx_<code>_` prefix for logical source name and fallback title
    /// without modifying source files on disk.
    pub fn scan_directory(&self, dir: &Path) -> Result<Vec<OrganizerTrack>, Box<dyn Error>> {
        let mut entries: Vec<PathBuf> = Vec::new();

        if !dir.is_dir() {
            return Err(format!("'{}' is not a directory", dir.display()).into());
        }

        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_file()
                && let Some(ext) = path.extension()
                && ext.to_string_lossy().eq_ignore_ascii_case("mp3")
            {
                entries.push(path);
            }
        }

        // Sort by filename for deterministic initial order.
        entries.sort_by(|a, b| {
            a.file_name()
                .unwrap_or_default()
                .cmp(b.file_name().unwrap_or_default())
        });

        let mut tracks = Vec::with_capacity(entries.len());
        for (idx, path) in entries.into_iter().enumerate() {
            let index = idx as u32;
            let code = naming::encode_order_code(index).unwrap_or_else(|_| "aaaa".to_string());
            let raw_name = path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| format!("track_{}.mp3", index));
            let title = naming::normalize_import_stem(&raw_name);

            let metadata = TrackMetadata {
                title,
                artist: String::new(),
                album: String::new(),
                track_number: Some(index + 1),
                year: None,
                duration_secs: 0,
            };

            tracks.push(OrganizerTrack::new(index, path, metadata, code));
        }

        Ok(tracks)
    }
}
