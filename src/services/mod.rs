pub mod audio_editing;
pub mod audio_player;
pub mod catalog_exporter;
pub mod catalog_layout;
pub mod catalog_theme;
pub mod compatibility;
pub mod device_manager;
pub mod export_config;
pub mod export_service;
pub mod format_service;
pub mod id3_service;
pub mod naming;
pub mod pdf_exporter;
pub mod rtf_exporter;
pub mod scanner;

pub use audio_editing::{
    AudioProcessor, DspBatchReport, DspJobConfig, DspProgress, NativeAudioProcessor,
    PlaceholderAudioProcessor,
};
pub use audio_player::AudioPreviewPlayer;
pub use catalog_exporter::CatalogExportService;
pub use catalog_layout::{
    CatalogLayoutSolver, measure_roboto_char_unit_width, measure_roboto_line_unit_width,
};
pub use catalog_theme::CatalogThemeRegistry;
pub use compatibility::CompatibilityService;
pub use device_manager::{DeviceManager, create_device_manager};
pub use export_config::ExportConfigService;
pub use export_service::{
    ExportConflictPolicy, ExportConflictScan, ExportExecutionReport, ExportPlanEntry,
    ExportService, PathValidationStatus, build_export_plan, execute_export_plan,
    resolve_device_destination, scan_export_conflicts, validate_export_destination,
    validate_removable_subpath,
};
pub use format_service::FormatService;
pub use id3_service::Id3Service;
pub use naming::{
    CODE_WIDTH, EXPORT_PREFIX, MAX_FILENAME_BYTES, MAX_SUFFIX_BYTES, MAX_TRACKS, decode_order_code,
    encode_order_code, format_export_filename, format_export_filename_from_title,
    format_export_filename_with_code, is_existing_export_mp3, is_valid_export_filename,
    normalize_import_stem, parse_export_filename, sanitize_suffix, strip_export_prefix,
};
pub use pdf_exporter::PdfCatalogExporter;
pub use rtf_exporter::RtfExporter;
pub use scanner::DirectoryScanner;
