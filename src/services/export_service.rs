use crate::models::{ExportJob, ExportTargetMode, Track};
use crate::services::DeviceManager;
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathValidationStatus {
    Valid,
    Invalid(String),
}

/// Validate a relative subpath for removable-drive export (blocks `..` traversal).
pub fn validate_removable_subpath(subpath: &str) -> Result<String, String> {
    let trimmed = subpath.trim().trim_start_matches(['/', '\\']);
    for comp in Path::new(trimmed).components() {
        match comp {
            Component::ParentDir => {
                return Err("Subpath cannot contain '..' path traversal".to_string());
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err("Subpath must be relative to the selected device".to_string());
            }
            _ => {}
        }
    }
    Ok(trimmed.to_string())
}

/// Resolve a removable-drive destination by stripping leading slashes and blocking `..`.
pub fn resolve_device_destination(mount_point: &Path, subpath: &str) -> Result<PathBuf, String> {
    let rel = validate_removable_subpath(subpath)?;
    if rel.is_empty() {
        Ok(mount_point.to_path_buf())
    } else {
        Ok(mount_point.join(rel))
    }
}

fn normalize_for_compare(path: &Path) -> PathBuf {
    if let Ok(canon) = fs::canonicalize(path) {
        return canon;
    }
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn is_system_root_path(path: &Path) -> bool {
    let norm = normalize_for_compare(path);

    #[cfg(windows)]
    {
        let mut components = norm.components();
        if matches!(components.next(), Some(Component::Prefix(_)))
            && matches!(components.next(), Some(Component::RootDir))
            && components.next().is_none()
        {
            return true;
        }
    }

    let raw = norm.to_string_lossy().replace('\\', "/");
    let lower = raw.trim_end_matches('/').to_lowercase();

    if lower.is_empty() || lower == "/" || (lower.len() == 2 && lower.ends_with(':')) {
        return true;
    }

    const FORBIDDEN_ROOTS: &[&str] = &[
        "/bin",
        "/boot",
        "/dev",
        "/etc",
        "/lib",
        "/lib64",
        "/proc",
        "/root",
        "/sbin",
        "/sys",
        "/usr",
        "/var",
        "/system",
        "/library",
        "/applications",
        "c:/windows",
        "c:/program files",
        "c:/program files (x86)",
        "c:/programdata",
    ];

    FORBIDDEN_ROOTS.contains(&lower.as_str())
}

/// Validate destination path accessibility, write permissions, system-root, and source-overlap guards.
pub fn validate_export_destination(
    dest_path: &Path,
    source_paths: &[&Path],
    _mode: ExportTargetMode,
) -> PathValidationStatus {
    let raw_str = dest_path.to_string_lossy();
    if raw_str.trim().is_empty() {
        return PathValidationStatus::Invalid("Destination path cannot be empty".to_string());
    }

    if is_system_root_path(dest_path) {
        return PathValidationStatus::Invalid(
            "Cannot export to a protected system root directory".to_string(),
        );
    }

    if dest_path.exists() && !dest_path.is_dir() {
        return PathValidationStatus::Invalid(
            "Destination path exists and is not a directory".to_string(),
        );
    }

    let dest_norm = normalize_for_compare(dest_path);
    for src in source_paths {
        if let Some(parent) = src.parent()
            && !parent.as_os_str().is_empty()
            && normalize_for_compare(parent) == dest_norm
        {
            return PathValidationStatus::Invalid(
                "Destination cannot overlap a source track directory".to_string(),
            );
        }
    }

    // Find nearest existing ancestor to verify write permissions without leaving temp files behind
    let mut probe_dir = dest_path;
    while !probe_dir.exists() {
        match probe_dir.parent() {
            Some(p) if !p.as_os_str().is_empty() => probe_dir = p,
            _ => {
                return PathValidationStatus::Invalid(
                    "Destination parent directory does not exist".to_string(),
                );
            }
        }
    }

    if !probe_dir.is_dir() {
        return PathValidationStatus::Invalid(
            "Destination ancestor is not a directory".to_string(),
        );
    }

    match fs::metadata(probe_dir) {
        Ok(meta) if meta.permissions().readonly() => {
            return PathValidationStatus::Invalid(format!(
                "Permission denied: '{}' is read-only",
                probe_dir.display()
            ));
        }
        Err(e) => {
            return PathValidationStatus::Invalid(format!(
                "Cannot access '{}': {}",
                probe_dir.display(),
                e
            ));
        }
        Ok(_) => {}
    }

    let probe_name = format!(".musicbox_write_probe_{}", std::process::id());
    let probe_file = probe_dir.join(probe_name);
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe_file)
    {
        Ok(_) => {
            let _ = fs::remove_file(&probe_file);
            PathValidationStatus::Valid
        }
        Err(e) => PathValidationStatus::Invalid(format!(
            "Destination '{}' is not writable: {}",
            probe_dir.display(),
            e
        )),
    }
}

/// Handles MP3 export to removable media or custom local directory with progress tracking
/// cite: data-model.md ExportJob state machine (PENDING→IN_PROGRESS→COMPLETED/FAILED/ABORTED)
pub struct ExportService {
    device_manager: Box<dyn DeviceManager>,
}

impl ExportService {
    pub fn new(device_manager: Box<dyn DeviceManager>) -> Self {
        ExportService { device_manager }
    }

    /// Start export job: validate destination (and device if RemovableDrive), then copy tracks
    pub fn export(&self, job: &mut ExportJob, dest_path: &Path) -> Result<(), Box<dyn Error>> {
        let source_refs: Vec<&Path> = job.tracks.iter().map(|t| t.source_path.as_path()).collect();

        if job.target_mode == ExportTargetMode::Directory {
            if job.reformat_enabled {
                let msg = "Reformat is forbidden in Directory export mode".to_string();
                job.fail(msg.clone()).ok();
                return Err(msg.into());
            }
            if let PathValidationStatus::Invalid(msg) =
                validate_export_destination(dest_path, &source_refs, ExportTargetMode::Directory)
            {
                job.fail(msg.clone()).ok();
                return Err(msg.into());
            }
            job.start().map_err(|e| -> Box<dyn Error> { e.into() })?;
        } else {
            // Validate device exists and has sufficient space
            let is_removable = self.device_manager.check_removable(&job.device_id)?;
            if !is_removable {
                let msg = "Device is internal (not removable). Select a USB or SD card instead."
                    .to_string();
                job.fail(msg.clone()).ok();
                return Err(msg.into());
            }
            if job.total_bytes > 0 && !self.device_manager.is_sufficient_space(job.total_bytes)? {
                let msg = format!(
                    "Insufficient space. Device does not have enough space for {} bytes.",
                    job.total_bytes
                );
                job.fail(msg.clone()).ok();
                return Err(msg.into());
            }
            if let PathValidationStatus::Invalid(msg) = validate_export_destination(
                dest_path,
                &source_refs,
                ExportTargetMode::RemovableDrive,
            ) {
                job.fail(msg.clone()).ok();
                return Err(msg.into());
            }

            // Handle reformat before export if enabled
            if job.reformat_enabled {
                if !job.reformat_confirmed {
                    let msg = "Reformat requested but not confirmed by user".to_string();
                    job.fail(msg.clone()).ok();
                    return Err(msg.into());
                }
                job.start_formatting()
                    .map_err(|e| -> Box<dyn Error> { e.into() })?;
                self.device_manager
                    .format_device(&job.device_id, crate::models::FileSystem::FAT32)
                    .map_err(|e| {
                        job.fail(format!("Format failed: {}", e)).ok();
                        e
                    })?;
                job.format_complete()
                    .map_err(|e| -> Box<dyn Error> { e.into() })?;
            } else {
                job.start().map_err(|e| -> Box<dyn Error> { e.into() })?;
            }
        }

        // Ensure dest_path directory exists
        if !dest_path.exists() {
            fs::create_dir_all(dest_path)?;
        }

        // Copy each track with XXYY-filename.mp3 naming convention
        let mut copy_err = None;
        for (idx, track) in job.tracks.iter_mut().enumerate() {
            // Check for device disconnection before copying next file in RemovableDrive mode
            if job.target_mode == ExportTargetMode::RemovableDrive
                && (!dest_path.exists()
                    || self.device_manager.check_removable(&job.device_id).is_err())
            {
                copy_err = Some(
                    "Device disconnected during export. Please reconnect and retry.".to_string(),
                );
                break;
            }

            let source = Path::new(&track.source_path);
            let formatted_filename = if track.xxyy_name.ends_with(".mp3") {
                track
                    .xxyy_name
                    .trim_matches(|c| c == '[' || c == ']')
                    .to_string()
            } else {
                format!(
                    "{}-{}",
                    track.xxyy_name.trim_matches(|c| c == '[' || c == ']'),
                    track.filename
                )
            };
            let dest_file = dest_path.join(&formatted_filename);

            // Copy file
            if let Err(e) = fs::copy(source, &dest_file) {
                copy_err = Some(format!("Failed to copy {}: {}", track.filename, e));
                break;
            }

            // Update progress
            match fs::metadata(&dest_file) {
                Ok(meta) => {
                    track.file_size_bytes = meta.len();
                    job.bytes_written += track.file_size_bytes;
                    job.files_written = idx + 1;
                }
                Err(e) => {
                    copy_err = Some(format!(
                        "Failed to read metadata for {}: {}",
                        track.filename, e
                    ));
                    break;
                }
            }
        }

        if let Some(msg) = copy_err {
            job.fail(msg.clone()).ok();
            return Err(msg.into());
        }

        job.complete().map_err(|e| -> Box<dyn Error> { e.into() })?;
        Ok(())
    }

    /// Copy single track with overwrite check
    pub fn copy_track(
        &self,
        source: &Path,
        dest: &Path,
        allow_overwrite: bool,
    ) -> Result<(), Box<dyn Error>> {
        if dest.exists() && !allow_overwrite {
            return Err("Destination file already exists".into());
        }
        fs::copy(source, dest)?;
        Ok(())
    }

    /// Validate source tracks exist and are readable
    pub fn validate_source_files(&self, tracks: &[Track]) -> Result<(), Box<dyn Error>> {
        for track in tracks {
            let source = Path::new(&track.source_path);
            if !source.exists() {
                return Err(format!("Source file not found: {}", track.filename).into());
            }
            if !source.is_file() {
                return Err(format!("Source is not a file: {}", track.filename).into());
            }
            // Verify readable by attempting metadata
            fs::metadata(source)?;
        }
        Ok(())
    }

    /// Calculate total size of tracks for device space check
    pub fn calculate_total_size(&self, tracks: &[Track]) -> u64 {
        tracks.iter().map(|t| t.file_size_bytes).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_calculate_total_size() {
        let tracks = vec![
            Track {
                index: 0,
                filename: "song1.mp3".to_string(),
                source_path: PathBuf::from("/tmp/song1.mp3"),
                xxyy_name: "AAAA.mp3".to_string(),
                file_size_bytes: 1000,
            },
            Track {
                index: 1,
                filename: "song2.mp3".to_string(),
                source_path: PathBuf::from("/tmp/song2.mp3"),
                xxyy_name: "AAAB.mp3".to_string(),
                file_size_bytes: 2000,
            },
        ];

        // ponytail: placeholder; mock DeviceManager when service used in integration tests
        let manager = crate::services::create_device_manager();
        let service = ExportService::new(manager);

        assert_eq!(service.calculate_total_size(&tracks), 3000);
    }
}
