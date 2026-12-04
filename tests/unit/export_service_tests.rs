use musicbox_organizer::models::{Device, ExportJob, ExportStatus, FileSystem, Track};
use musicbox_organizer::services::{DeviceManager, ExportService, FormatService};
use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use tempfile::tempdir;

struct MockDeviceManager {
    is_removable: bool,
    has_space: bool,
    write_protected: bool,
}

impl DeviceManager for MockDeviceManager {
    fn enumerate_devices(&self) -> Result<Vec<Device>, Box<dyn Error>> {
        Ok(vec![Device::new(
            "mock-usb".to_string(),
            "Mock USB".to_string(),
            10_000_000,
            8_000_000,
            FileSystem::FAT32,
            Some(PathBuf::from("/mock/mount")),
            self.is_removable,
            self.write_protected,
        )?])
    }

    fn detect_write_protected(&self, _device_id: &str) -> Result<bool, Box<dyn Error>> {
        Ok(self.write_protected)
    }

    fn validate_removable(&self, _device_id: &str) -> Result<bool, Box<dyn Error>> {
        Ok(self.is_removable)
    }

    fn is_sufficient_space(&self, _required_bytes: u64) -> Result<bool, Box<dyn Error>> {
        Ok(self.has_space)
    }

    fn format_device(
        &self,
        _device_id: &str,
        _filesystem: FileSystem,
    ) -> Result<(), Box<dyn Error>> {
        Ok(())
    }
}

#[test]
fn test_export_successful_file_copy() {
    let temp_src = tempdir().unwrap();
    let temp_dest = tempdir().unwrap();

    let song1_path = temp_src.path().join("song1.mp3");
    let mut file = File::create(&song1_path).unwrap();
    file.write_all(b"audio dummy data 1").unwrap();

    let tracks = vec![Track {
        index: 0,
        source_path: song1_path,
        filename: "song1.mp3".to_string(),
        xxyy_name: "AAAA".to_string(),
        file_size_bytes: 18,
    }];

    let mut job = ExportJob::new("mock-usb".to_string(), tracks, false).unwrap();
    let manager = Box::new(MockDeviceManager {
        is_removable: true,
        has_space: true,
        write_protected: false,
    });
    let service = ExportService::new(manager);

    let res = service.export(&mut job, temp_dest.path());
    assert!(res.is_ok());
    assert_eq!(job.status, ExportStatus::COMPLETED);
    assert_eq!(job.files_written, 1);

    let expected_dest_file = temp_dest.path().join("AAAA-song1.mp3");
    assert!(expected_dest_file.exists());
}

#[test]
fn test_export_rejects_internal_device() {
    let temp_dest = tempdir().unwrap();
    let tracks = vec![Track {
        index: 0,
        source_path: PathBuf::from("/nonexistent.mp3"),
        filename: "song.mp3".to_string(),
        xxyy_name: "AAAA".to_string(),
        file_size_bytes: 100,
    }];
    let mut job = ExportJob::new("mock-internal".to_string(), tracks, false).unwrap();
    let manager = Box::new(MockDeviceManager {
        is_removable: false,
        has_space: true,
        write_protected: false,
    });
    let service = ExportService::new(manager);

    let res = service.export(&mut job, temp_dest.path());
    assert!(res.is_err());
    assert_eq!(job.status, ExportStatus::FAILED);
}

#[test]
fn test_reformat_requires_confirmed_flag() {
    let tracks = vec![Track {
        index: 0,
        source_path: PathBuf::from("/fake.mp3"),
        filename: "fake.mp3".to_string(),
        xxyy_name: "AAAA".to_string(),
        file_size_bytes: 10,
    }];
    let mut job = ExportJob::new("mock-usb".to_string(), tracks, true).unwrap();
    assert!(!job.reformat_confirmed);

    let manager = Box::new(MockDeviceManager {
        is_removable: true,
        has_space: true,
        write_protected: false,
    });
    let format_service = FormatService::new(manager);
    let res = format_service.format_device(&mut job, FileSystem::FAT32);
    assert!(res.is_err());
    assert_eq!(job.status, ExportStatus::PENDING);

    job.reformat_confirmed = true;
    let res2 = format_service.format_device(&mut job, FileSystem::FAT32);
    assert!(res2.is_ok());
    assert_eq!(job.status, ExportStatus::IN_PROGRESS);
}

#[test]
fn test_validate_export_destination_and_subpath_guards() {
    use musicbox_organizer::models::ExportTargetMode;
    use musicbox_organizer::services::{
        PathValidationStatus, resolve_device_destination, validate_export_destination,
        validate_removable_subpath,
    };

    let src_dir = tempdir().unwrap();
    let src_file = src_dir.path().join("track.mp3");
    File::create(&src_file).unwrap().write_all(b"mp3").unwrap();
    let dest_dir = tempdir().unwrap();

    // 1. Valid writable directory & non-existent child of writable parent
    assert_eq!(
        validate_export_destination(
            dest_dir.path(),
            &[src_file.as_path()],
            ExportTargetMode::Directory
        ),
        PathValidationStatus::Valid
    );
    let nested = dest_dir.path().join("musicbox_export");
    assert_eq!(
        validate_export_destination(&nested, &[src_file.as_path()], ExportTargetMode::Directory),
        PathValidationStatus::Valid
    );

    // 2. Source-directory overlap blocked
    assert!(matches!(
        validate_export_destination(
            src_dir.path(),
            &[src_file.as_path()],
            ExportTargetMode::Directory
        ),
        PathValidationStatus::Invalid(_)
    ));

    // 3. System root blocked
    let sys_root = if cfg!(windows) {
        PathBuf::from("C:\\")
    } else {
        PathBuf::from("/")
    };
    assert!(matches!(
        validate_export_destination(&sys_root, &[], ExportTargetMode::Directory),
        PathValidationStatus::Invalid(_)
    ));

    // 4. Read-only directory blocked
    let ro_dir = tempdir().unwrap();
    let mut perms = std::fs::metadata(ro_dir.path()).unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(ro_dir.path(), perms).unwrap();
    let ro_res = validate_export_destination(
        ro_dir.path(),
        &[src_file.as_path()],
        ExportTargetMode::Directory,
    );
    let mut perms_restore = std::fs::metadata(ro_dir.path()).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perms_restore.set_readonly(false);
    let _ = std::fs::set_permissions(ro_dir.path(), perms_restore);
    assert!(matches!(ro_res, PathValidationStatus::Invalid(_)));

    // 5. Removable subpath '..' traversal blocked and leading '/' stripped
    assert!(validate_removable_subpath("../escape").is_err());
    assert!(validate_removable_subpath("music/../etc").is_err());
    assert_eq!(
        resolve_device_destination(dest_dir.path(), "/music").unwrap(),
        dest_dir.path().join("music")
    );
}
