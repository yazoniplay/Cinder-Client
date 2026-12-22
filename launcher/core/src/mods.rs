//! Lightweight local Fabric mod-folder management.
use std::{fs, io, path::{Path, PathBuf}};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ModError {
    #[error("instance was not found")]
    InstanceNotFound,
    #[error("invalid mod file name")]
    InvalidFileName,
    #[error("mod file was not found")]
    NotFound,
    #[error("mod folder contains an unsafe symbolic link")]
    SymbolicLink,
    #[error("mod storage I/O failed: {0}")]
    Io(#[from] io::Error),
}

#[derive(Clone, Debug, Serialize)]
pub struct ModEntry {
    pub file_name: String,
    pub enabled: bool,
}

fn safe_file_name(value: &str) -> Result<(), ModError> {
    if value.is_empty()
        || value.len() > 180
        || !value.to_ascii_lowercase().ends_with(".jar")
        || !value.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(ModError::InvalidFileName);
    }
    Ok(())
}

fn instance_mod_dir(root: &Path, id: &str) -> Result<PathBuf, ModError> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err(ModError::InstanceNotFound);
    }
    let canonical_root = fs::canonicalize(root)?;
    let candidate = root.join(id);
    let canonical_instance = fs::canonicalize(&candidate).map_err(|_| ModError::InstanceNotFound)?;
    if canonical_instance.parent() != Some(canonical_root.as_path()) {
        return Err(ModError::InstanceNotFound);
    }
    let metadata = fs::symlink_metadata(&candidate)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(ModError::InstanceNotFound);
    }
    Ok(canonical_instance.join("mods"))
}

fn ensure_mod_dir(root: &Path, id: &str) -> Result<PathBuf, ModError> {
    let dir = instance_mod_dir(root, id)?;
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Lists enabled JARs and disabled JARs (stored with a .disabled suffix).
pub fn list_mods(root: &Path, instance_id: &str) -> Result<Vec<ModEntry>, ModError> {
    let dir = ensure_mod_dir(root, instance_id)?;
    let mut entries = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            return Err(ModError::SymbolicLink);
        }
        if !kind.is_file() { continue; }
        let raw = entry.file_name().to_string_lossy().into_owned();
        let (file_name, enabled) = match raw.strip_suffix(".disabled") {
            Some(name) => (name.to_owned(), false),
            None => (raw, true),
        };
        if safe_file_name(&file_name).is_ok() {
            entries.push(ModEntry { file_name, enabled });
        }
    }
    entries.sort_by(|a, b| a.file_name.to_lowercase().cmp(&b.file_name.to_lowercase()));
    Ok(entries)
}

/// Enables or disables a mod by atomically renaming its file in the same folder.
pub fn set_mod_enabled(root: &Path, instance_id: &str, file_name: &str, enabled: bool) -> Result<(), ModError> {
    safe_file_name(file_name)?;
    let dir = ensure_mod_dir(root, instance_id)?;
    let source = dir.join(if enabled { format!("{file_name}.disabled") } else { file_name.to_owned() });
    let destination = dir.join(if enabled { file_name.to_owned() } else { format!("{file_name}.disabled") });
    let metadata = fs::symlink_metadata(&source).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound { ModError::NotFound } else { ModError::Io(error) }
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(ModError::SymbolicLink);
    }
    if destination.exists() {
        return Err(ModError::InvalidFileName);
    }
    fs::rename(source, destination)?;
    Ok(())
}

/// Removes one mod JAR; no recursive or user-supplied path is accepted.
pub fn remove_mod(root: &Path, instance_id: &str, file_name: &str) -> Result<(), ModError> {
    safe_file_name(file_name)?;
    let dir = ensure_mod_dir(root, instance_id)?;
    let enabled_path = dir.join(file_name);
    let disabled_path = dir.join(format!("{file_name}.disabled"));
    let path = if enabled_path.exists() { enabled_path } else { disabled_path };
    let metadata = fs::symlink_metadata(&path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound { ModError::NotFound } else { ModError::Io(error) }
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(ModError::SymbolicLink);
    }
    fs::remove_file(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{list_mods, remove_mod, set_mod_enabled};
    use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("cinder-mods-{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
            fs::create_dir_all(path.join("instance-a")).unwrap();
            Self(path)
        }
    }
    impl Drop for Fixture { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

    #[test]
    fn mods_can_be_listed_disabled_and_removed() {
        let fixture = Fixture::new();
        let dir = fixture.0.join("instance-a/mods");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("example.jar"), b"mod").unwrap();
        assert_eq!(list_mods(&fixture.0, "instance-a").unwrap().len(), 1);
        set_mod_enabled(&fixture.0, "instance-a", "example.jar", false).unwrap();
        assert!(!list_mods(&fixture.0, "instance-a").unwrap()[0].enabled);
        set_mod_enabled(&fixture.0, "instance-a", "example.jar", true).unwrap();
        remove_mod(&fixture.0, "instance-a", "example.jar").unwrap();
        assert!(list_mods(&fixture.0, "instance-a").unwrap().is_empty());
    }
}
