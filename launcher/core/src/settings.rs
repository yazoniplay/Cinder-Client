//! Small persistent launcher settings stored as JSON.
use std::{fs, io, path::{Path, PathBuf}};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("settings I/O failed: {0}")]
    Io(#[from] io::Error),
    #[error("settings file is invalid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("memory must be between 512 MB and 4096 MB")]
    InvalidMemory,
    #[error("Java path is invalid")]
    InvalidJavaPath,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct LauncherSettings {
    pub memory_mb: u32,
    pub java_path: Option<String>,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self { memory_mb: 1024, java_path: None }
    }
}

impl LauncherSettings {
    pub fn validate(&self) -> Result<(), SettingsError> {
        if !(512..=4096).contains(&self.memory_mb) {
            return Err(SettingsError::InvalidMemory);
        }
        if self.java_path.as_ref().is_some_and(|path| {
            path.trim().is_empty() || path.len() > 1024 || path.contains('\0')
        }) {
            return Err(SettingsError::InvalidJavaPath);
        }
        Ok(())
    }
}

pub fn load_settings(path: &Path) -> Result<LauncherSettings, SettingsError> {
    let settings = match fs::read(path) {
        Ok(bytes) => serde_json::from_slice::<LauncherSettings>(&bytes)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(LauncherSettings::default()),
        Err(error) => return Err(error.into()),
    };
    settings.validate()?;
    Ok(settings)
}

pub fn save_settings(path: &Path, settings: &LauncherSettings) -> Result<(), SettingsError> {
    settings.validate()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut temporary = PathBuf::from(path);
    temporary.set_extension(format!("tmp-{}", std::process::id()));
    fs::write(&temporary, serde_json::to_vec_pretty(settings)?)?;
    if path.exists() {
        fs::remove_file(path)?;
    }
    fs::rename(temporary, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{load_settings, save_settings, LauncherSettings, SettingsError};
    use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

    #[test]
    fn settings_round_trip_and_default() {
        let path = std::env::temp_dir().join(format!("cinder-settings-{}.json", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        assert_eq!(load_settings(&path).unwrap(), LauncherSettings::default());
        let value = LauncherSettings { memory_mb: 1536, java_path: Some("C:/Java/bin/javaw.exe".into()) };
        save_settings(&path, &value).unwrap();
        assert_eq!(load_settings(&path).unwrap(), value);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_unsafe_memory_values() {
        let value = LauncherSettings { memory_mb: 8192, java_path: None };
        assert!(matches!(value.validate(), Err(SettingsError::InvalidMemory)));
    }
}
