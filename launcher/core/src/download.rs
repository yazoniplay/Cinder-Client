//! Concurrent, SHA-1-verified downloads for Minecraft files.

use std::{collections::HashSet, path::{Component, Path, PathBuf}, sync::{Arc, Mutex}};
use futures_util::{stream, StreamExt};
use reqwest::Client;
use sha1::{Digest, Sha1};
use thiserror::Error;
use tokio::{fs::{self, File}, io::{AsyncReadExt, AsyncWriteExt}};

pub const DEFAULT_CONCURRENCY: usize = 6;
pub const LOW_END_CONCURRENCY: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadItem {
    pub url: String,
    pub dest: PathBuf,
    pub sha1: String,
    pub size: u64,
}

/// bytes_done counts downloaded bytes and verified cached bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub bytes_done: u64,
    pub total_bytes: u64,
    pub completed_items: usize,
    pub total_items: usize,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("download concurrency must be greater than zero")]
    InvalidConcurrency,
    #[error("invalid SHA-1 checksum for destination {0:?}")]
    InvalidSha1(PathBuf),
    #[error("multiple downloads target the same destination: {0:?}")]
    DuplicateDestination(PathBuf),
    #[error("destination or temporary path is not a regular file: {0:?}")]
    InvalidDestination(PathBuf),
    #[error("could not create the HTTP client: {0}")]
    Client(#[from] reqwest::Error),
    #[error("request for {url} failed: {source}")]
    Request { url: String, #[source] source: reqwest::Error },
    #[error("download from {url} returned HTTP status {status}")]
    HttpStatus { url: String, status: u16 },
    #[error("I/O operation failed for {path:?}: {source}")]
    Io { path: PathBuf, #[source] source: std::io::Error },
    #[error("download size mismatch for {path:?}: expected {expected} bytes, received {actual}")]
    SizeMismatch { path: PathBuf, expected: u64, actual: u64 },
    #[error("SHA-1 mismatch for {path:?}: expected {expected}, received {actual}")]
    HashMismatch { path: PathBuf, expected: String, actual: String },
}

/// Stream downloads to sibling temporary files, then atomically publish only
/// files whose size and SHA-1 match Mojang metadata. Cached files undergo the
/// same checks before reuse. A failed transfer never leaves a trusted target.
pub async fn download_all<F>(items: Vec<DownloadItem>, concurrency: usize, progress: F) -> Result<(), Error>
where F: Fn(Progress) + Send + Sync {
    if concurrency == 0 { return Err(Error::InvalidConcurrency); }

    let mut destinations = HashSet::new();
    for item in &items {
        if item.sha1.len() != 40 || !item.sha1.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(Error::InvalidSha1(item.dest.clone()));
        }
        if !destinations.insert(destination_key(&item.dest)) {
            return Err(Error::DuplicateDestination(item.dest.clone()));
        }
    }

    let total_bytes = items.iter().fold(0_u64, |sum, item| sum.saturating_add(item.size));
    let state = Arc::new(Mutex::new(Progress {
        bytes_done: 0, total_bytes, completed_items: 0, total_items: items.len(),
    }));
    progress(snapshot(&state));
    if items.is_empty() { return Ok(()); }

    let client = Client::builder().build()?;
    let results = stream::iter(items.into_iter().map(|item| {
        let client = client.clone();
        let state = Arc::clone(&state);
        let progress = &progress;
        async move { download_one(client, item, state, progress).await }
    }))
    .buffer_unordered(concurrency)
    .collect::<Vec<_>>()
    .await;

    let mut first_error = None;
    for result in results {
        if let Err(error) = result {
            if first_error.is_none() { first_error = Some(error); }
        }
    }
    match first_error { Some(error) => Err(error), None => Ok(()) }
}

async fn download_one<F>(client: Client, item: DownloadItem, state: Arc<Mutex<Progress>>, progress: &F) -> Result<(), Error>
where F: Fn(Progress) + Send + Sync {
    let expected_hash = item.sha1.to_ascii_lowercase();
    let parent = item.dest.parent().filter(|path| !path.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).await.map_err(|source| io_error(parent, source))?;

    match fs::symlink_metadata(&item.dest).await {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !metadata.is_file() {
                return Err(Error::InvalidDestination(item.dest.clone()));
            }
            let (existing_size, existing_hash) = hash_file(&item.dest).await?;
            if existing_size == item.size && existing_hash == expected_hash {
                update_progress(&state, progress, |current| {
                    current.bytes_done = current.bytes_done.saturating_add(item.size);
                    current.completed_items += 1;
                });
                return Ok(());
            }
            fs::remove_file(&item.dest).await.map_err(|source| io_error(&item.dest, source))?;
        }
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {}
        Err(source) => return Err(io_error(&item.dest, source)),
    }

    let part_path = append_suffix(&item.dest, ".part");
    match fs::symlink_metadata(&part_path).await {
        Ok(metadata) => {
            if !metadata.is_file() && !metadata.file_type().is_symlink() {
                return Err(Error::InvalidDestination(part_path));
            }
            fs::remove_file(&part_path).await.map_err(|source| io_error(&part_path, source))?;
        }
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {}
        Err(source) => return Err(io_error(&part_path, source)),
    }

    let mut response = client.get(&item.url).send().await.map_err(|source| Error::Request {
        url: item.url.clone(), source,
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::HttpStatus { url: item.url.clone(), status: status.as_u16() });
    }

    let mut cleanup = PartFileGuard::new(part_path.clone());
    let mut file = File::create(&part_path).await.map_err(|source| io_error(&part_path, source))?;
    let mut hasher = Sha1::new();
    let mut received = 0_u64;

    while let Some(chunk) = response.chunk().await.map_err(|source| Error::Request {
        url: item.url.clone(), source,
    })? {
        let chunk_size = u64::try_from(chunk.len()).unwrap_or(u64::MAX);
        let next_size = received.saturating_add(chunk_size);
        if next_size > item.size {
            return Err(Error::SizeMismatch { path: item.dest.clone(), expected: item.size, actual: next_size });
        }
        file.write_all(&chunk).await.map_err(|source| io_error(&part_path, source))?;
        hasher.update(&chunk);
        received = next_size;
        update_progress(&state, progress, |current| {
            current.bytes_done = current.bytes_done.saturating_add(chunk_size);
        });
    }

    if received != item.size {
        return Err(Error::SizeMismatch { path: item.dest.clone(), expected: item.size, actual: received });
    }
    file.flush().await.map_err(|source| io_error(&part_path, source))?;
    file.sync_all().await.map_err(|source| io_error(&part_path, source))?;
    drop(file);

    let actual_hash = hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    if actual_hash != expected_hash {
        return Err(Error::HashMismatch { path: item.dest.clone(), expected: expected_hash, actual: actual_hash });
    }

    fs::rename(&part_path, &item.dest).await.map_err(|source| io_error(&item.dest, source))?;
    cleanup.disarm();
    update_progress(&state, progress, |current| { current.completed_items += 1; });
    Ok(())
}

async fn hash_file(path: &Path) -> Result<(u64, String), Error> {
    let mut file = File::open(path).await.map_err(|source| io_error(path, source))?;
    let mut buffer = vec![0_u8; 64 * 1024];
    let mut hasher = Sha1::new();
    let mut size = 0_u64;
    loop {
        let read = file.read(&mut buffer).await.map_err(|source| io_error(path, source))?;
        if read == 0 { break; }
        size = size.saturating_add(u64::try_from(read).unwrap_or(u64::MAX));
        hasher.update(&buffer[..read]);
    }
    Ok((size, hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect::<String>()))
}

fn update_progress<F>(state: &Mutex<Progress>, callback: &F, update: impl FnOnce(&mut Progress))
where F: Fn(Progress) + Send + Sync {
    let current = {
        let mut current = state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        update(&mut current);
        current.clone()
    };
    callback(current);
}

fn snapshot(state: &Mutex<Progress>) -> Progress {
    state.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
}

fn io_error(path: &Path, source: std::io::Error) -> Error {
    Error::Io { path: path.to_path_buf(), source }
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(suffix);
    PathBuf::from(value)
}

fn destination_key(path: &Path) -> String {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => { if !normalized.pop() { normalized.push(component.as_os_str()); } }
            other => normalized.push(other.as_os_str()),
        }
    }
    let value = normalized.to_string_lossy().replace('\\', "/");
    #[cfg(windows)] { value.to_ascii_lowercase() }
    #[cfg(not(windows))] { value }
}

struct PartFileGuard { path: PathBuf, armed: bool }
impl PartFileGuard {
    fn new(path: PathBuf) -> Self { Self { path, armed: true } }
    fn disarm(&mut self) { self.armed = false; }
}
impl Drop for PartFileGuard {
    fn drop(&mut self) {
        if self.armed { let _ = std::fs::remove_file(&self.path); }
    }
}
