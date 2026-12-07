use crate::models::{ExportJob, ExportTargetMode, ProjectTrack, Track};
use crate::services::{DeviceManager, naming};
use std::collections::HashSet;
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathValidationStatus {
    Valid,
    Invalid(String),
}

/// Resolution policy when existing `mbx_*.mp3` files are present in the export destination.
/// cite: data-model.md ExportConflictPolicy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportConflictPolicy {
    /// Fail before deleting or writing any file when existing `mbx_*.mp3` files are detected.
    FailIfConflicts,
    /// Remove existing `mbx_*.mp3` files in the destination (preserving other files) and copy all tracks.
    Overwrite,
    /// Keep all existing files untouched, skip copying exact existing destination filenames, and copy the rest.
    Skip,
}

/// Pre-computed export entry generated and validated before any filesystem write occurs.
/// cite: data-model.md ExportPlanEntry.index, ExportPlanEntry.source_path, ExportPlanEntry.destination_filename
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportPlanEntry {
    pub index: u32,
    pub source_path: PathBuf,
    pub destination_filename: String,
}

/// Preflight scan result describing existing `mbx_*.mp3` files in the destination directory.
/// cite: data-model.md ExportConflictScan.existing_mbx_files, ExportConflictScan.exact_collisions
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExportConflictScan {
    pub existing_mbx_files: Vec<PathBuf>,
    pub exact_collisions: Vec<String>,
}

impl ExportConflictScan {
    pub fn has_conflicts(&self) -> bool {
        !self.existing_mbx_files.is_empty()
    }

    pub fn existing_count(&self) -> usize {
        self.existing_mbx_files.len()
    }
}

/// Outcome metrics returned after executing an export plan.
/// cite: data-model.md ExportExecutionReport.files_written, ExportExecutionReport.files_skipped, ExportExecutionReport.total_bytes
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExportExecutionReport {
    pub files_written: usize,
    pub files_skipped: usize,
    pub total_bytes: u64,
}

/// Pre-computes and validates all destination filenames from the final playlist order
/// before any filesystem deletion or copy begins.
///
/// # Errors
/// Returns an error when the playlist is empty, exceeds `MAX_TRACKS` (`456_976`),
/// or produces an invalid filename.
pub fn build_export_plan(tracks: &[ProjectTrack]) -> Result<Vec<ExportPlanEntry>, String> {
    if tracks.is_empty() {
        return Err("Playlist is empty (0 tracks). Add tracks before exporting.".to_string());
    }
    if tracks.len() > naming::MAX_TRACKS as usize {
        return Err(format!(
            "Playlist has {} tracks, exceeding the maximum supported {}",
            tracks.len(),
            naming::MAX_TRACKS
        ));
    }

    let mut plan = Vec::with_capacity(tracks.len());
    for (idx, track) in tracks.iter().enumerate() {
        let index = idx as u32;
        let source_path = PathBuf::from(&track.file_path);
        let original_filename = source_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("track.mp3");
        let destination_filename =
            naming::format_export_filename_from_title(index, &track.title, original_filename)
                .map_err(|e| e.to_string())?;

        if !naming::is_valid_export_filename(&destination_filename)
            || destination_filename.len() > naming::MAX_FILENAME_BYTES
        {
            return Err(format!(
                "Generated filename '{}' violates export naming contract",
                destination_filename
            ));
        }

        plan.push(ExportPlanEntry {
            index,
            source_path,
            destination_filename,
        });
    }

    Ok(plan)
}

/// Scans `dest_dir` for existing `mbx_*.mp3` files (case-insensitive prefix and extension match)
/// and identifies planned filenames that already exist on disk.
///
/// # Errors
/// Returns an I/O error if `dest_dir` exists and cannot be read.
pub fn scan_export_conflicts(
    dest_dir: &Path,
    plan: &[ExportPlanEntry],
) -> Result<ExportConflictScan, Box<dyn Error>> {
    if !dest_dir.exists() {
        return Ok(ExportConflictScan::default());
    }
    if !dest_dir.is_dir() {
        return Err(format!("Destination '{}' is not a directory", dest_dir.display()).into());
    }

    let mut existing_mbx_files = Vec::new();
    let mut existing_lower_names: HashSet<String> = HashSet::new();

    for entry in fs::read_dir(dest_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file()
            && let Some(name_os) = path.file_name()
        {
            let name = name_os.to_string_lossy();
            existing_lower_names.insert(name.to_ascii_lowercase());
            if naming::is_existing_export_mp3(&name) {
                existing_mbx_files.push(path);
            }
        }
    }

    existing_mbx_files.sort();

    let exact_collisions = plan
        .iter()
        .filter(|entry| {
            existing_lower_names.contains(&entry.destination_filename.to_ascii_lowercase())
        })
        .map(|entry| entry.destination_filename.clone())
        .collect();

    Ok(ExportConflictScan {
        existing_mbx_files,
        exact_collisions,
    })
}

/// Validates destination, enforces conflict policy, and copies planned tracks to `dest_dir`.
///
/// # Errors
/// Returns an error if validation fails, unconfirmed conflicts exist under
/// `ExportConflictPolicy::FailIfConflicts`, or any file operation fails.
pub fn execute_export_plan<F>(
    plan: &[ExportPlanEntry],
    dest_dir: &Path,
    mode: ExportTargetMode,
    policy: ExportConflictPolicy,
    mut on_step: F,
) -> Result<ExportExecutionReport, Box<dyn Error>>
where
    F: FnMut(usize, usize, &str),
{
    if plan.is_empty() {
        return Err("Export plan must contain at least 1 track".into());
    }

    // Re-validate all destination filenames upfront before any filesystem mutation.
    for entry in plan {
        if !naming::is_valid_export_filename(&entry.destination_filename)
            || entry.destination_filename.len() > naming::MAX_FILENAME_BYTES
        {
            return Err(format!(
                "Invalid destination filename '{}'",
                entry.destination_filename
            )
            .into());
        }
    }

    let source_refs: Vec<&Path> = plan.iter().map(|e| e.source_path.as_path()).collect();
    if let PathValidationStatus::Invalid(msg) =
        validate_export_destination(dest_dir, &source_refs, mode)
    {
        return Err(msg.into());
    }

    let conflicts = scan_export_conflicts(dest_dir, plan)?;
    if conflicts.has_conflicts() {
        match policy {
            ExportConflictPolicy::FailIfConflicts => {
                return Err(format!(
                    "Destination '{}' already contains {} existing mbx_*.mp3 file(s); confirmation required",
                    dest_dir.display(),
                    conflicts.existing_count()
                )
                .into());
            }
            ExportConflictPolicy::Overwrite => {
                for existing_path in &conflicts.existing_mbx_files {
                    fs::remove_file(existing_path)?;
                }
            }
            ExportConflictPolicy::Skip => {}
        }
    }

    if !dest_dir.exists() {
        fs::create_dir_all(dest_dir)?;
    }

    let existing_collisions_lower: HashSet<String> = if policy == ExportConflictPolicy::Skip {
        conflicts
            .exact_collisions
            .iter()
            .map(|n| n.to_ascii_lowercase())
            .collect()
    } else {
        HashSet::new()
    };

    let total = plan.len();
    let mut report = ExportExecutionReport::default();

    for (idx, entry) in plan.iter().enumerate() {
        on_step(idx + 1, total, &entry.destination_filename);
        let dest_file = dest_dir.join(&entry.destination_filename);

        if policy == ExportConflictPolicy::Skip
            && (existing_collisions_lower
                .contains(&entry.destination_filename.to_ascii_lowercase())
                || dest_file.exists())
        {
            report.files_skipped += 1;
            continue;
        }

        let bytes = fs::copy(&entry.source_path, &dest_file).map_err(|e| {
            format!(
                "Failed to copy '{}' to '{}': {}",
                entry.source_path.display(),
                dest_file.display(),
                e
            )
        })?;
        report.files_written += 1;
        report.total_bytes += bytes;
    }

    Ok(report)
}

fn resolve_track_export_filename(track: &Track) -> Result<String, String> {
    if naming::is_valid_export_filename(&track.xxyy_name)
        && track.xxyy_name.len() <= naming::MAX_FILENAME_BYTES
    {
        return Ok(track.xxyy_name.clone());
    }

    let trimmed = track.xxyy_name.trim_matches(|c| c == '[' || c == ']');
    if naming::decode_order_code(trimmed).is_ok() {
        return naming::format_export_filename_with_code(trimmed, "", &track.filename);
    }

    naming::format_export_filename(track.index, &track.filename)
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

    // Find nearest existing ancestor to verify write permissions without leaving temp files behind.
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

/// Handles MP3 export to removable media or custom local directory with progress tracking.
/// cite: data-model.md ExportJob state machine (PENDING→IN_PROGRESS→COMPLETED/FAILED/ABORTED)
pub struct ExportService {
    device_manager: Box<dyn DeviceManager>,
}

impl ExportService {
    pub fn new(device_manager: Box<dyn DeviceManager>) -> Self {
        ExportService { device_manager }
    }

    /// Starts an export job with safe default conflict handling (`FailIfConflicts` when not reformatting).
    pub fn export(&self, job: &mut ExportJob, dest_path: &Path) -> Result<(), Box<dyn Error>> {
        let policy = if job.reformat_enabled {
            ExportConflictPolicy::Overwrite
        } else {
            ExportConflictPolicy::FailIfConflicts
        };
        self.export_with_policy(job, dest_path, policy).map(|_| ())
    }

    /// Starts an export job using an explicit `ExportConflictPolicy`.
    pub fn export_with_policy(
        &self,
        job: &mut ExportJob,
        dest_path: &Path,
        policy: ExportConflictPolicy,
    ) -> Result<ExportExecutionReport, Box<dyn Error>> {
        // Pre-compute and validate all destination filenames before any reformat, deletion, or copy.
        let mut plan = Vec::with_capacity(job.tracks.len());
        for track in &job.tracks {
            let destination_filename = match resolve_track_export_filename(track) {
                Ok(name) => name,
                Err(msg) => {
                    job.fail(msg.clone()).ok();
                    return Err(msg.into());
                }
            };
            plan.push(ExportPlanEntry {
                index: track.index,
                source_path: track.source_path.clone(),
                destination_filename,
            });
        }

        let source_refs: Vec<&Path> = plan.iter().map(|e| e.source_path.as_path()).collect();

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

        // Check existing mbx_*.mp3 conflicts unless media was just reformatted.
        let conflicts = if job.reformat_enabled {
            ExportConflictScan::default()
        } else {
            match scan_export_conflicts(dest_path, &plan) {
                Ok(scan) => scan,
                Err(e) => {
                    let msg = format!("Failed to scan destination: {}", e);
                    job.fail(msg.clone()).ok();
                    return Err(msg.into());
                }
            }
        };

        if conflicts.has_conflicts() {
            match policy {
                ExportConflictPolicy::FailIfConflicts => {
                    let msg = format!(
                        "Destination '{}' already contains {} existing mbx_*.mp3 file(s); confirmation required",
                        dest_path.display(),
                        conflicts.existing_count()
                    );
                    job.fail(msg.clone()).ok();
                    return Err(msg.into());
                }
                ExportConflictPolicy::Overwrite => {
                    for existing_path in &conflicts.existing_mbx_files {
                        if let Err(e) = fs::remove_file(existing_path) {
                            let msg = format!(
                                "Failed to remove existing file '{}': {}",
                                existing_path.display(),
                                e
                            );
                            job.fail(msg.clone()).ok();
                            return Err(msg.into());
                        }
                    }
                }
                ExportConflictPolicy::Skip => {}
            }
        }

        if !dest_path.exists() {
            fs::create_dir_all(dest_path)?;
        }

        let skip_lower: HashSet<String> = if policy == ExportConflictPolicy::Skip {
            conflicts
                .exact_collisions
                .iter()
                .map(|n| n.to_ascii_lowercase())
                .collect()
        } else {
            HashSet::new()
        };

        let mut copy_err = None;
        let mut report = ExportExecutionReport::default();

        for (track, entry) in job.tracks.iter_mut().zip(plan.iter()) {
            if job.target_mode == ExportTargetMode::RemovableDrive
                && (!dest_path.exists()
                    || self.device_manager.check_removable(&job.device_id).is_err())
            {
                copy_err = Some(
                    "Device disconnected during export. Please reconnect and retry.".to_string(),
                );
                break;
            }

            let dest_file = dest_path.join(&entry.destination_filename);
            if policy == ExportConflictPolicy::Skip
                && (skip_lower.contains(&entry.destination_filename.to_ascii_lowercase())
                    || dest_file.exists())
            {
                report.files_skipped += 1;
                continue;
            }

            if let Err(e) = fs::copy(&entry.source_path, &dest_file) {
                copy_err = Some(format!("Failed to copy {}: {}", track.filename, e));
                break;
            }

            match fs::metadata(&dest_file) {
                Ok(meta) => {
                    track.file_size_bytes = meta.len();
                    job.bytes_written += track.file_size_bytes;
                    job.files_written += 1;
                    report.files_written += 1;
                    report.total_bytes += track.file_size_bytes;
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
        Ok(report)
    }

    /// Copy single track with overwrite check.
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

    /// Validate source tracks exist and are readable.
    pub fn validate_source_files(&self, tracks: &[Track]) -> Result<(), Box<dyn Error>> {
        for track in tracks {
            let source = Path::new(&track.source_path);
            if !source.exists() {
                return Err(format!("Source file not found: {}", track.filename).into());
            }
            if !source.is_file() {
                return Err(format!("Source is not a file: {}", track.filename).into());
            }
            fs::metadata(source)?;
        }
        Ok(())
    }

    /// Calculate total size of tracks for device space check.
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
                xxyy_name: "mbx_aaaa_song1.mp3".to_string(),
                file_size_bytes: 1000,
            },
            Track {
                index: 1,
                filename: "song2.mp3".to_string(),
                source_path: PathBuf::from("/tmp/song2.mp3"),
                xxyy_name: "mbx_aaab_song2.mp3".to_string(),
                file_size_bytes: 2000,
            },
        ];

        let manager = crate::services::create_device_manager();
        let service = ExportService::new(manager);

        assert_eq!(service.calculate_total_size(&tracks), 3000);
    }
}
