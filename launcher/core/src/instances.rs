//! Persistent, isolated Minecraft installations.
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;

const INSTANCES_FILE: &str = "instances.json";
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Error)]
pub enum InstanceError {
    #[error("Instance storage I/O failed: {0}")]
    Io(#[from] io::Error),
    #[error("Instance metadata is invalid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Instance ID is invalid")]
    InvalidId,
    #[error("Instance was not found")]
    NotFound,
    #[error("Instance name is empty or contains no usable characters")]
    InvalidName,
    #[error("An instance with that name already exists")]
    DuplicateName,
    #[error("Instance data contains a symbolic link; refusing to copy or delete it")]
    SymbolicLink,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", content = "version", rename_all = "snake_case")]
pub enum Loader {
    #[default]
    Vanilla,
    Fabric { version: String },
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub mc_version: String,
    #[serde(default)]
    pub loader: Loader,
    pub dir: PathBuf,
}

#[derive(Clone, Debug)]
pub struct InstanceStore {
    root: PathBuf,
}

impl InstanceStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn create(&self, name: &str, mc_version: &str) -> Result<Instance, InstanceError> {
        self.create_with_loader(name, mc_version, Loader::Vanilla)
    }

    pub fn create_with_loader(
        &self,
        name: &str,
        mc_version: &str,
        loader: Loader,
    ) -> Result<Instance, InstanceError> {
        let name = sanitize_name(name)?;
        validate_version(mc_version)?;
        if let Loader::Fabric { version } = &loader {
            validate_version(version)?;
        }
        let mut instances = self.load_entries()?;
        ensure_unique_name(&instances, &name)?;

        fs::create_dir_all(&self.root)?;
        let id = self.next_id();
        let dir = self.root.join(&id);
        fs::create_dir(&dir)?;

        let instance = Instance {
            id,
            name,
            mc_version: mc_version.to_owned(),
            loader,
            dir,
        };
        instances.push(instance.clone());

        if let Err(error) = self.save_entries(&instances) {
            let _ = fs::remove_dir_all(&instance.dir);
            return Err(error);
        }
        Ok(instance)
    }

    pub fn list(&self) -> Result<Vec<Instance>, InstanceError> {
        self.load_entries()
    }

    pub fn rename(&self, id: &str, new_name: &str) -> Result<Instance, InstanceError> {
        validate_id(id)?;
        let new_name = sanitize_name(new_name)?;
        let mut instances = self.load_entries()?;
        let index = instances.iter().position(|item| item.id == id).ok_or(InstanceError::NotFound)?;
        ensure_unique_name_except(&instances, &new_name, id)?;
        instances[index].name = new_name;
        let updated = instances[index].clone();
        self.save_entries(&instances)?;
        Ok(updated)
    }

    /// Make a full independent copy of the instance directory and its metadata.
    pub fn duplicate(&self, id: &str, new_name: &str) -> Result<Instance, InstanceError> {
        validate_id(id)?;
        let new_name = sanitize_name(new_name)?;
        let mut instances = self.load_entries()?;
        let original = instances.iter().find(|item| item.id == id)
            .cloned().ok_or(InstanceError::NotFound)?;
        ensure_unique_name(&instances, &new_name)?;

        let new_id = self.next_id();
        let new_dir = self.root.join(&new_id);
        let source_dir = self.checked_instance_dir(&original)?;
        fs::create_dir(&new_dir)?;
        if let Err(error) = copy_directory_contents(&source_dir, &new_dir) {
            let _ = fs::remove_dir_all(&new_dir);
            return Err(error);
        }

        let duplicate = Instance {
            id: new_id,
            name: new_name,
            mc_version: original.mc_version,
            loader: original.loader,
            dir: new_dir.clone(),
        };
        instances.push(duplicate.clone());
        if let Err(error) = self.save_entries(&instances) {
            let _ = fs::remove_dir_all(&new_dir);
            return Err(error);
        }
        Ok(duplicate)
    }

    pub fn delete(&self, id: &str) -> Result<(), InstanceError> {
        validate_id(id)?;
        let mut instances = self.load_entries()?;
        let index = instances.iter().position(|item| item.id == id).ok_or(InstanceError::NotFound)?;
        let instance = instances[index].clone();
        let dir = self.checked_instance_dir(&instance)?;

        // Remove the folder first. If persistence fails, the stale metadata is
        // harmless and the next cleanup can retry; no path outside root is touched.
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        instances.remove(index);
        self.save_entries(&instances)?;
        Ok(())
    }

    fn next_id(&self) -> String {
        loop {
            let micros = SystemTime::now().duration_since(UNIX_EPOCH)
                .unwrap_or_default().as_micros();
            let counter = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let id = format!("instance-{micros:x}-{counter:x}");
            if !self.root.join(&id).exists() {
                return id;
            }
        }
    }

    fn metadata_path(&self) -> PathBuf {
        self.root.join(INSTANCES_FILE)
    }

    fn load_entries(&self) -> Result<Vec<Instance>, InstanceError> {
        let metadata = self.metadata_path();
        let backup = self.root.join("instances.json.bak");
        if !metadata.exists() && backup.exists() {
            fs::rename(&backup, &metadata)?;
        }
        if !metadata.exists() {
            return Ok(Vec::new());
        }

        let mut file = File::open(&metadata)?;
        let mut contents = String::new();
        use io::Read;
        file.read_to_string(&mut contents)?;
        match serde_json::from_str::<Vec<Instance>>(&contents) {
            Ok(instances) => Ok(instances),
            Err(_) => {
                // Preserve the damaged metadata for recovery instead of panicking
                // or silently overwriting the user's instance list.
                let corrupt = self.root.join("instances.json.corrupt");
                let destination = if corrupt.exists() {
                    self.root.join(format!("instances.json.corrupt-{}", self.next_id()))
                } else {
                    corrupt
                };
                fs::rename(&metadata, destination)?;
                Ok(Vec::new())
            }
        }
    }

    fn save_entries(&self, instances: &[Instance]) -> Result<(), InstanceError> {
        fs::create_dir_all(&self.root)?;
        let metadata = self.metadata_path();
        let backup = self.root.join("instances.json.bak");
        let temp = self.root.join(format!("instances.json.tmp-{}", self.next_id()));

        let bytes = serde_json::to_vec_pretty(instances)?;
        let mut file = OpenOptions::new().write(true).create_new(true).open(&temp)?;
        if let Err(error) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
            let _ = fs::remove_file(&temp);
            return Err(error.into());
        }
        drop(file);

        if metadata.exists() {
            if backup.exists() {
                fs::remove_file(&backup)?;
            }
            fs::rename(&metadata, &backup)?;
        }
        if let Err(error) = fs::rename(&temp, &metadata) {
            if backup.exists() {
                let _ = fs::rename(&backup, &metadata);
            }
            let _ = fs::remove_file(&temp);
            return Err(error.into());
        }
        if backup.exists() {
            fs::remove_file(backup)?;
        }
        Ok(())
    }

    fn checked_instance_dir(&self, instance: &Instance) -> Result<PathBuf, InstanceError> {
        validate_id(&instance.id)?;
        let canonical_root = fs::canonicalize(&self.root)?;
        let expected = canonical_root.join(&instance.id);
        let candidate = &instance.dir;
        if candidate != &self.root.join(&instance.id) && candidate != &expected {
            return Err(InstanceError::InvalidId);
        }

        let metadata = fs::symlink_metadata(&expected)?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(InstanceError::SymbolicLink);
        }
        let canonical_dir = fs::canonicalize(&expected)?;
        if canonical_dir.parent() != Some(canonical_root.as_path()) {
            return Err(InstanceError::InvalidId);
        }
        Ok(canonical_dir)
    }
}

fn validate_id(id: &str) -> Result<(), InstanceError> {
    if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-') {
        return Err(InstanceError::InvalidId);
    }
    Ok(())
}

fn validate_version(version: &str) -> Result<(), InstanceError> {
    let value = version.trim();
    if value.is_empty() || value.len() > 64 ||
        !value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_' | b'+')) {
        return Err(InstanceError::InvalidName);
    }
    Ok(())
}

fn sanitize_name(input: &str) -> Result<String, InstanceError> {
    let mut output = String::new();
    let mut previous_separator = false;

    for character in input.trim().chars() {
        let replacement = if character.is_alphanumeric() || matches!(character, ' ' | '-' | '_' | '.') {
            character
        } else {
            '-'
        };
        let is_separator = replacement == '-' || replacement == ' ';
        if is_separator && previous_separator {
            continue;
        }
        output.push(replacement);
        previous_separator = is_separator;
        if output.chars().count() >= 48 {
            break;
        }
    }

    let output = output.trim_matches(|character: char| character.is_whitespace() || character == '.' || character == '-' || character == '_');
    if output.is_empty() {
        return Err(InstanceError::InvalidName);
    }
    let upper = output.to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9"];
    if reserved.contains(&upper.as_str()) {
        return Ok(format!("_{output}"));
    }
    Ok(output.to_owned())
}

fn ensure_unique_name(instances: &[Instance], name: &str) -> Result<(), InstanceError> {
    ensure_unique_name_except(instances, name, "")
}

fn ensure_unique_name_except(instances: &[Instance], name: &str, except_id: &str) -> Result<(), InstanceError> {
    if instances.iter().any(|item| item.id != except_id && item.name.eq_ignore_ascii_case(name)) {
        return Err(InstanceError::DuplicateName);
    }
    Ok(())
}

fn copy_directory_contents(source: &Path, destination: &Path) -> Result<(), InstanceError> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            return Err(InstanceError::SymbolicLink);
        }
        if kind.is_dir() {
            fs::create_dir(&destination_path)?;
            copy_directory_contents(&source_path, &destination_path)?;
        } else if kind.is_file() {
            fs::copy(&source_path, &destination_path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{InstanceError, InstanceStore, Loader};
    use std::{fs, path::PathBuf, sync::atomic::{AtomicU64, Ordering}, time::{SystemTime, UNIX_EPOCH}};

    static TEST_DIR_ID: AtomicU64 = AtomicU64::new(1);

    struct TestDir(PathBuf);
    impl TestDir {
        fn new() -> Self {
            let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let path = std::env::temp_dir().join(format!("cinder-instance-test-{stamp}-{}", TEST_DIR_ID.fetch_add(1, Ordering::Relaxed)));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for TestDir {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn create_makes_folder_and_persists() {
        let temp = TestDir::new();
        let store = InstanceStore::new(temp.0.join("instances"));
        let created = store.create("Survival", "1.21.4").unwrap();
        assert!(created.dir.is_dir());
        assert_eq!(store.list().unwrap(), vec![created.clone()]);
        let reopened = InstanceStore::new(store.root().to_path_buf());
        assert_eq!(reopened.list().unwrap(), vec![created]);
    }

    #[test]
    fn name_with_path_separators_is_sanitised() {
        let temp = TestDir::new();
        let store = InstanceStore::new(temp.0.join("instances"));
        let created = store.create("../my\\world/name", "1.21.4").unwrap();
        assert!(!created.name.contains('/') && !created.name.contains('\\'));
        assert!(created.dir.starts_with(store.root()));
    }

    #[test]
    fn duplicate_name_is_rejected() {
        let temp = TestDir::new();
        let store = InstanceStore::new(temp.0.join("instances"));
        store.create("Survival", "1.21.4").unwrap();
        assert!(matches!(store.create("survival", "1.21.4"), Err(InstanceError::DuplicateName)));
    }

    #[test]
    fn delete_removes_folder_only_inside_root() {
        let temp = TestDir::new();
        let store = InstanceStore::new(temp.0.join("instances"));
        let created = store.create("Survival", "1.21.4").unwrap();
        let outside = temp.0.join("keep.txt");
        fs::write(&outside, "keep").unwrap();
        assert!(matches!(store.delete("../keep.txt"), Err(InstanceError::InvalidId)));
        store.delete(&created.id).unwrap();
        assert!(!created.dir.exists());
        assert!(outside.exists());
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn corrupt_instances_file_is_recovered_not_crash() {
        let temp = TestDir::new();
        let root = temp.0.join("instances");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("instances.json"), "{ definitely not json").unwrap();
        let store = InstanceStore::new(root.clone());
        assert!(store.list().unwrap().is_empty());
        assert!(root.join("instances.json.corrupt").exists());
        assert!(store.create("Fresh", "1.21.4").is_ok());
    }

    #[test]
    fn rename_persists_and_keeps_identity() {
        let temp = TestDir::new();
        let store = InstanceStore::new(temp.0.join("instances"));
        let created = store.create("Before", "1.21.4").unwrap();
        let renamed = store.rename(&created.id, "After").unwrap();
        assert_eq!(renamed.id, created.id);
        assert_eq!(renamed.name, "After");
        assert_eq!(store.list().unwrap()[0].name, "After");
    }

    #[test]
    fn duplicate_copies_files_and_keeps_loader_metadata() {
        let temp = TestDir::new();
        let store = InstanceStore::new(temp.0.join("instances"));
        let original = store.create("Source", "1.21.4").unwrap();
        fs::write(original.dir.join("options.txt"), "music:0").unwrap();
        let mut entries = store.list().unwrap();
        entries[0].loader = Loader::Fabric { version: "0.16.10".into() };
        store.save_entries(&entries).unwrap();

        let copy = store.duplicate(&original.id, "Copy").unwrap();
        assert_ne!(copy.id, original.id);
        assert_eq!(copy.loader, Loader::Fabric { version: "0.16.10".into() });
        assert_eq!(fs::read_to_string(copy.dir.join("options.txt")).unwrap(), "music:0");
        assert_eq!(store.list().unwrap().len(), 2);
    }
}
