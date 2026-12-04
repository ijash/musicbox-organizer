use crate::models::catalog_config::CatalogExportConfig;
use crate::models::export_job::ExportTargetMode;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const CONFIG_FILE_NAME: &str = ".musicbox_config.json";

pub fn default_export_device_subpath() -> String {
    "/music".to_string()
}

pub fn default_export_directory_string() -> String {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let base = match home {
        Some(h) if !h.as_os_str().is_empty() => h.join("Downloads").join("musicbox_export"),
        _ => std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("musicbox_export"),
    };
    base.to_string_lossy().to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportFormatSelection {
    pub txt: bool,
    pub rtf: bool,
}

impl Default for ExportFormatSelection {
    fn default() -> Self {
        Self {
            txt: true,
            rtf: true,
        }
    }
}

impl ExportFormatSelection {
    pub fn is_valid(&self) -> bool {
        self.txt || self.rtf
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserPreferences {
    pub dark_mode: bool,
    pub formats: ExportFormatSelection,
    #[serde(default)]
    pub catalog_config: CatalogExportConfig,
    #[serde(default)]
    pub export_mode: ExportTargetMode,
    #[serde(default = "default_export_device_subpath")]
    pub export_device_subpath: String,
    #[serde(default = "default_export_directory_string")]
    pub export_directory_path: String,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            dark_mode: true, // Dark by default per FR-001
            formats: ExportFormatSelection::default(),
            catalog_config: CatalogExportConfig::default(),
            export_mode: ExportTargetMode::default(),
            export_device_subpath: default_export_device_subpath(),
            export_directory_path: default_export_directory_string(),
        }
    }
}

impl UserPreferences {
    pub fn normalize(&mut self) {
        if self.export_device_subpath.trim().is_empty() {
            self.export_device_subpath = default_export_device_subpath();
        }
        if self.export_directory_path.trim().is_empty() {
            self.export_directory_path = default_export_directory_string();
        }
    }

    pub fn load_from_dir<P: AsRef<Path>>(dir: P) -> Self {
        let path = dir.as_ref().join(CONFIG_FILE_NAME);
        if path.exists()
            && let Ok(content) = fs::read_to_string(&path)
            && let Ok(mut prefs) = serde_json::from_str::<Self>(&content)
        {
            prefs.normalize();
            return prefs;
        }
        Self::default()
    }

    pub fn save_to_dir<P: AsRef<Path>>(&self, dir: P) -> Result<(), String> {
        let mut normalized = self.clone();
        normalized.normalize();
        let path = dir.as_ref().join(CONFIG_FILE_NAME);
        let content = serde_json::to_string_pretty(&normalized).map_err(|e| e.to_string())?;
        fs::write(path, content).map_err(|e| e.to_string())
    }
}
