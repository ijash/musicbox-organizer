use musicbox_organizer::models::{
    Device, ExportJob, ExportStatus, FileSystem, PlaylistMetadata, ProjectFile, ProjectTrack, Track,
};
use musicbox_organizer::services::{DeviceManager, ExportService};
use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use tempfile::tempdir;

struct TestDeviceManager {
    mock_mount: PathBuf,
}

impl DeviceManager for TestDeviceManager {
    fn enumerate_devices(&self) -> Result<Vec<Device>, Box<dyn Error>> {
        Ok(vec![Device::new(
            "test-sd".to_string(),
            "Test SD Card".to_string(),
            64_000_000,
            60_000_000,
            FileSystem::FAT32,
            Some(self.mock_mount.clone()),
            true,
            false,
        )?])
    }

    fn detect_write_protected(&self, _device_id: &str) -> Result<bool, Box<dyn Error>> {
        Ok(false)
    }

    fn validate_removable(&self, _device_id: &str) -> Result<bool, Box<dyn Error>> {
        Ok(true)
    }

    fn is_sufficient_space(&self, _required_bytes: u64) -> Result<bool, Box<dyn Error>> {
        Ok(true)
    }

    fn format_device(
        &self,
        _device_id: &str,
        _filesystem: FileSystem,
    ) -> Result<(), Box<dyn Error>> {
        if self.mock_mount.exists() {
            for entry in fs::read_dir(&self.mock_mount)? {
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    fs::remove_dir_all(entry.path())?;
                } else {
                    fs::remove_file(entry.path())?;
                }
            }
        }
        Ok(())
    }
}

#[test]
fn test_end_to_end_export_workflow() {
    let src_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();

    let song1 = src_dir.path().join("first.mp3");
    let song2 = src_dir.path().join("second.mp3");
    File::create(&song1)
        .unwrap()
        .write_all(b"mp3_data_1")
        .unwrap();
    File::create(&song2)
        .unwrap()
        .write_all(b"mp3_data_2")
        .unwrap();

    let tracks = vec![
        Track {
            index: 0,
            source_path: song1,
            filename: "first.mp3".to_string(),
            xxyy_name: "mbx_aaaa_first.mp3".to_string(),
            file_size_bytes: 10,
        },
        Track {
            index: 1,
            source_path: song2,
            filename: "second.mp3".to_string(),
            xxyy_name: "mbx_aaab_second.mp3".to_string(),
            file_size_bytes: 10,
        },
    ];

    let manager = Box::new(TestDeviceManager {
        mock_mount: dest_dir.path().to_path_buf(),
    });
    let service = ExportService::new(manager);

    let mut job = ExportJob::new("test-sd".to_string(), tracks, false).unwrap();
    service.export(&mut job, dest_dir.path()).unwrap();

    assert_eq!(job.status, ExportStatus::COMPLETED);
    assert_eq!(job.files_written, 2);

    assert!(dest_dir.path().join("mbx_aaaa_first.mp3").exists());
    assert!(dest_dir.path().join("mbx_aaab_second.mp3").exists());
}

#[test]
fn test_reformat_and_export_workflow() {
    let src_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();

    let orphan = dest_dir.path().join("old_junk.txt");
    File::create(&orphan).unwrap().write_all(b"junk").unwrap();
    let old_mbx = dest_dir.path().join("mbx_aaaa_old.mp3");
    File::create(&old_mbx).unwrap().write_all(b"old").unwrap();

    let song = src_dir.path().join("fresh.mp3");
    File::create(&song).unwrap().write_all(b"new_mp3").unwrap();

    let tracks = vec![Track {
        index: 0,
        source_path: song,
        filename: "fresh.mp3".to_string(),
        xxyy_name: "mbx_aaaa_fresh.mp3".to_string(),
        file_size_bytes: 7,
    }];

    let manager = Box::new(TestDeviceManager {
        mock_mount: dest_dir.path().to_path_buf(),
    });
    let service = ExportService::new(manager);

    let mut job = ExportJob::new("test-sd".to_string(), tracks, true).unwrap();
    job.reformat_confirmed = true;

    service.export(&mut job, dest_dir.path()).unwrap();

    assert_eq!(job.status, ExportStatus::COMPLETED);
    assert!(!orphan.exists());
    assert!(!old_mbx.exists());
    assert!(dest_dir.path().join("mbx_aaaa_fresh.mp3").exists());
}

#[test]
fn test_save_vs_export_workflow_independence() {
    let project_dir = tempdir().unwrap();
    let project_path = project_dir.path().join("playlist.txt");

    let mut project = ProjectFile::new(PlaylistMetadata {
        name: "My Indie List".to_string(),
        author: Some("Dev".to_string()),
        created_at: Some("2026-11-19".to_string()),
    });
    project.tracks.push(ProjectTrack {
        index: 0,
        title: "Song 1".to_string(),
        artist: "Artist 1".to_string(),
        file_path: "/music/song1.mp3".to_string(),
    });

    project.save(&project_path).unwrap();
    assert!(project_path.exists());

    let dest_dir = tempdir().unwrap();
    let song = project_dir.path().join("song1.mp3");
    File::create(&song).unwrap().write_all(b"audio").unwrap();

    let tracks = vec![Track {
        index: 0,
        source_path: song,
        filename: "song1.mp3".to_string(),
        xxyy_name: "mbx_aaaa_song1.mp3".to_string(),
        file_size_bytes: 5,
    }];

    let manager = Box::new(TestDeviceManager {
        mock_mount: dest_dir.path().to_path_buf(),
    });
    let service = ExportService::new(manager);
    let mut job = ExportJob::new("test-sd".to_string(), tracks, false).unwrap();
    service.export(&mut job, dest_dir.path()).unwrap();

    assert!(project_path.exists());
    assert!(!dest_dir.path().join("playlist.txt").exists());
    assert!(dest_dir.path().join("mbx_aaaa_song1.mp3").exists());
}

#[test]
fn test_directory_mode_export_copies_without_device() {
    let src_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();

    let song1 = src_dir.path().join("alpha.mp3");
    File::create(&song1)
        .unwrap()
        .write_all(b"alpha_bytes")
        .unwrap();

    let tracks = vec![Track {
        index: 0,
        source_path: song1.clone(),
        filename: "alpha.mp3".to_string(),
        xxyy_name: "mbx_aaaa_alpha.mp3".to_string(),
        file_size_bytes: 11,
    }];

    struct NoDeviceManager;
    impl DeviceManager for NoDeviceManager {
        fn enumerate_devices(&self) -> Result<Vec<Device>, Box<dyn Error>> {
            Ok(vec![])
        }
        fn detect_write_protected(&self, _device_id: &str) -> Result<bool, Box<dyn Error>> {
            Ok(false)
        }
        fn validate_removable(&self, _device_id: &str) -> Result<bool, Box<dyn Error>> {
            Ok(false)
        }
        fn is_sufficient_space(&self, _required_bytes: u64) -> Result<bool, Box<dyn Error>> {
            Ok(false)
        }
        fn format_device(
            &self,
            _device_id: &str,
            _filesystem: FileSystem,
        ) -> Result<(), Box<dyn Error>> {
            Err("format_device must not be called in Directory mode".into())
        }
    }

    let service = ExportService::new(Box::new(NoDeviceManager));
    let mut job = ExportJob::new_directory(tracks).unwrap();
    let target_subdir = dest_dir.path().join("custom_out");
    service.export(&mut job, &target_subdir).unwrap();

    assert_eq!(job.status, ExportStatus::COMPLETED);
    assert_eq!(job.files_written, 1);
    assert!(target_subdir.join("mbx_aaaa_alpha.mp3").exists());
    assert!(song1.exists());
    assert_eq!(fs::read(&song1).unwrap(), b"alpha_bytes");
}

#[test]
fn test_directory_mode_rejects_overlap_permission_and_reformat() {
    let src_dir = tempdir().unwrap();
    let song = src_dir.path().join("song.mp3");
    File::create(&song).unwrap().write_all(b"data").unwrap();

    let tracks = vec![Track {
        index: 0,
        source_path: song.clone(),
        filename: "song.mp3".to_string(),
        xxyy_name: "mbx_aaaa_song.mp3".to_string(),
        file_size_bytes: 4,
    }];

    let manager = Box::new(TestDeviceManager {
        mock_mount: src_dir.path().to_path_buf(),
    });
    let service = ExportService::new(manager);

    let mut overlap_job = ExportJob::new_directory(tracks.clone()).unwrap();
    assert!(service.export(&mut overlap_job, src_dir.path()).is_err());
    assert_eq!(overlap_job.status, ExportStatus::FAILED);

    let dest_dir = tempdir().unwrap();
    let mut reformat_job = ExportJob::new_directory(tracks).unwrap();
    reformat_job.reformat_enabled = true;
    assert!(service.export(&mut reformat_job, dest_dir.path()).is_err());
    assert_eq!(reformat_job.status, ExportStatus::FAILED);
}

#[test]
fn test_cli_export_directory_conflict_flags_and_check_compat() {
    let work_dir = tempdir().unwrap();
    let src_dir = tempdir().unwrap();
    let out_dir_1 = tempdir().unwrap();
    let out_dir_2 = tempdir().unwrap();

    let mp3_path1 = src_dir.path().join("sample.mp3");
    let mp3_path2 = src_dir.path().join("second.mp3");
    File::create(&mp3_path1)
        .unwrap()
        .write_all(b"cli_mp3_data_1")
        .unwrap();
    File::create(&mp3_path2)
        .unwrap()
        .write_all(b"cli_mp3_data_2")
        .unwrap();

    let mut project = ProjectFile::new(PlaylistMetadata {
        name: "CLI Test".to_string(),
        author: None,
        created_at: None,
    });
    project.tracks.push(ProjectTrack {
        index: 0,
        title: "CLI Song - 1".to_string(),
        artist: "Tester".to_string(),
        file_path: mp3_path1.to_string_lossy().to_string(),
    });
    project.tracks.push(ProjectTrack {
        index: 1,
        title: "CLI Song 2".to_string(),
        artist: "Tester".to_string(),
        file_path: mp3_path2.to_string_lossy().to_string(),
    });
    project.save(work_dir.path().join("playlist.txt")).unwrap();

    let bin = env!("CARGO_BIN_EXE_musicbox");

    // 1. Clean export with --directory
    let out1 = std::process::Command::new(bin)
        .current_dir(work_dir.path())
        .args(["export", "--directory", &out_dir_1.path().to_string_lossy()])
        .output()
        .unwrap();
    assert!(
        out1.status.success(),
        "CLI --directory failed: {}",
        String::from_utf8_lossy(&out1.stderr)
    );
    assert!(out_dir_1.path().join("mbx_aaaa_cli_song_1.mp3").exists());
    assert!(out_dir_1.path().join("mbx_aaab_cli_song_2.mp3").exists());

    // 2. check-compat passes on exported directory
    let compat_ok = std::process::Command::new(bin)
        .current_dir(work_dir.path())
        .args(["check-compat", &out_dir_1.path().to_string_lossy()])
        .output()
        .unwrap();
    assert!(
        compat_ok.status.success(),
        "check-compat failed: {}",
        String::from_utf8_lossy(&compat_ok.stdout)
    );
    assert!(String::from_utf8_lossy(&compat_ok.stdout).contains("100% COMPATIBLE"));

    // 3. Re-exporting non-interactively without --overwrite/--skip aborts safely without modifying files
    let stale_file = out_dir_1.path().join("mbx_aaac_stale.mp3");
    let unrelated = out_dir_1.path().join("readme.txt");
    File::create(&stale_file)
        .unwrap()
        .write_all(b"stale")
        .unwrap();
    File::create(&unrelated)
        .unwrap()
        .write_all(b"keep")
        .unwrap();
    fs::write(out_dir_1.path().join("mbx_aaaa_cli_song_1.mp3"), b"old_1").unwrap();

    let unconfirmed = std::process::Command::new(bin)
        .current_dir(work_dir.path())
        .args(["export", "--directory", &out_dir_1.path().to_string_lossy()])
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert!(!unconfirmed.status.success());
    assert_eq!(
        fs::read(out_dir_1.path().join("mbx_aaaa_cli_song_1.mp3")).unwrap(),
        b"old_1"
    );
    assert!(stale_file.exists());

    // 4. --overwrite and --skip together are rejected
    let both_flags = std::process::Command::new(bin)
        .current_dir(work_dir.path())
        .args([
            "export",
            "--directory",
            &out_dir_1.path().to_string_lossy(),
            "--overwrite",
            "--skip",
        ])
        .output()
        .unwrap();
    assert!(!both_flags.status.success());

    // 5. --skip preserves existing colliding file and stale file, writes missing file
    fs::remove_file(out_dir_1.path().join("mbx_aaab_cli_song_2.mp3")).unwrap();
    let skip_run = std::process::Command::new(bin)
        .current_dir(work_dir.path())
        .args([
            "export",
            "--directory",
            &out_dir_1.path().to_string_lossy(),
            "--skip",
        ])
        .output()
        .unwrap();
    assert!(skip_run.status.success());
    assert_eq!(
        fs::read(out_dir_1.path().join("mbx_aaaa_cli_song_1.mp3")).unwrap(),
        b"old_1"
    );
    assert_eq!(
        fs::read(out_dir_1.path().join("mbx_aaab_cli_song_2.mp3")).unwrap(),
        b"cli_mp3_data_2"
    );
    assert!(stale_file.exists());

    // 6. --overwrite removes stale mbx_*.mp3, overwrites playlist, keeps unrelated readme.txt
    let overwrite_run = std::process::Command::new(bin)
        .current_dir(work_dir.path())
        .args([
            "export",
            "--directory",
            &out_dir_1.path().to_string_lossy(),
            "--overwrite",
        ])
        .output()
        .unwrap();
    assert!(overwrite_run.status.success());
    assert_eq!(
        fs::read(out_dir_1.path().join("mbx_aaaa_cli_song_1.mp3")).unwrap(),
        b"cli_mp3_data_1"
    );
    assert!(!stale_file.exists());
    assert_eq!(fs::read(&unrelated).unwrap(), b"keep");

    // 7. --output-dir parity
    let out2 = std::process::Command::new(bin)
        .current_dir(work_dir.path())
        .args([
            "export",
            "--output-dir",
            &out_dir_2.path().to_string_lossy(),
        ])
        .output()
        .unwrap();
    assert!(out2.status.success());
    assert!(out_dir_2.path().join("mbx_aaaa_cli_song_1.mp3").exists());

    // 8. Legacy XXYY filename fails check-compat
    let legacy_dir = tempdir().unwrap();
    File::create(legacy_dir.path().join("AAAA-song.mp3")).unwrap();
    let compat_fail = std::process::Command::new(bin)
        .current_dir(work_dir.path())
        .args(["check-compat", &legacy_dir.path().to_string_lossy()])
        .output()
        .unwrap();
    assert!(!compat_fail.status.success());
    assert!(String::from_utf8_lossy(&compat_fail.stdout).contains("INCOMPATIBLE"));

    // 9. Reformat flag disallowed with --directory
    let out_bad = std::process::Command::new(bin)
        .current_dir(work_dir.path())
        .args([
            "export",
            "--directory",
            &out_dir_1.path().to_string_lossy(),
            "--reformat",
        ])
        .output()
        .unwrap();
    assert!(!out_bad.status.success());
}
