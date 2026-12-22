//! Modrinth search and verified Fabric mod installation.
use std::{fs, path::{Path, PathBuf}};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::download::{download_all, DownloadItem};

const API: &str = "https://api.modrinth.com/v2";

#[derive(Debug, Error)]
pub enum ModrinthError {
    #[error("invalid search query or Minecraft version")]
    InvalidInput,
    #[error("Modrinth request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("Modrinth returned HTTP status {0}")]
    HttpStatus(u16),
    #[error("Modrinth response was invalid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("no compatible Fabric JAR was found for this version")]
    NoCompatibleFile,
    #[error("invalid mod download metadata")]
    InvalidFile,
    #[error("this mod file is already installed")]
    AlreadyInstalled,
    #[error("instance was not found")]
    InstanceNotFound,
    #[error("mod download failed: {0}")]
    Download(#[from] crate::download::Error),
    #[error("mod storage I/O failed: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ModrinthHit {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub downloads: u64,
    pub icon_url: Option<String>,
}

#[derive(Deserialize)]
struct SearchResponse { hits: Vec<ModrinthHit> }

#[derive(Deserialize)]
struct VersionResponse { files: Vec<VersionFile> }

#[derive(Deserialize)]
struct VersionFile {
    hashes: FileHashes,
    url: String,
    filename: String,
    size: u64,
    #[serde(default)]
    primary: bool,
}

#[derive(Deserialize)]
struct FileHashes { sha1: String }

fn client() -> Result<reqwest::Client, ModrinthError> {
    Ok(reqwest::Client::builder()
        .user_agent("Cinder/0.1.0 (https://github.com/yazoniplay/Cinder-Client)")
        .build()?)
}

pub async fn search_modrinth(query: &str, minecraft_version: &str) -> Result<Vec<ModrinthHit>, ModrinthError> {
    let query = query.trim();
    if query.is_empty() || query.len() > 100 || !safe_version(minecraft_version) {
        return Err(ModrinthError::InvalidInput);
    }

    let mut url = reqwest::Url::parse(&format!("{API}/search")).expect("static Modrinth URL");
    let version_facet = format!("versions:{minecraft_version}");
    let facets = serde_json::json!([["project_type:mod"], [version_facet], ["categories:fabric"]]);
    url.query_pairs_mut()
        .append_pair("query", query)
        .append_pair("facets", &facets.to_string())
        .append_pair("limit", "20");

    let response = client()?.get(url).send().await?;
    if !response.status().is_success() {
        return Err(ModrinthError::HttpStatus(response.status().as_u16()));
    }
    Ok(response.json::<SearchResponse>().await?.hits)
}

/// Installs the newest compatible Fabric JAR for a Modrinth project.
/// Download metadata and the CDN host are validated; the shared downloader verifies SHA-1.
pub async fn install_modrinth_project(
    instances_root: &Path,
    instance_id: &str,
    project_id: &str,
    minecraft_version: &str,
) -> Result<String, ModrinthError> {
    if !safe_id(instance_id) || !safe_id(project_id) || !safe_version(minecraft_version) {
        return Err(ModrinthError::InvalidInput);
    }
    let instance_dir = checked_instance_dir(instances_root, instance_id)?;
    let mods_dir = instance_dir.join("mods");
    fs::create_dir_all(&mods_dir)?;

    let mut url = reqwest::Url::parse(&format!("{API}/project/{project_id}/version"))
        .expect("static Modrinth URL");
    let loaders = serde_json::json!(["fabric"]).to_string();
    let game_versions = serde_json::json!([minecraft_version]).to_string();
    url.query_pairs_mut()
        .append_pair("loaders", &loaders)
        .append_pair("game_versions", &game_versions);

    let response = client()?.get(url).send().await?;
    if !response.status().is_success() {
        return Err(ModrinthError::HttpStatus(response.status().as_u16()));
    }
    let versions = response.json::<Vec<VersionResponse>>().await?;
    let version = versions.first().ok_or(ModrinthError::NoCompatibleFile)?;
    let file = version.files.iter()
        .filter(|file| file.filename.to_ascii_lowercase().ends_with(".jar"))
        .find(|file| file.primary)
        .or_else(|| version.files.iter().find(|file| file.filename.to_ascii_lowercase().ends_with(".jar")))
        .ok_or(ModrinthError::NoCompatibleFile)?;

    if !safe_filename(&file.filename)
        || file.hashes.sha1.len() != 40
        || !file.hashes.sha1.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(ModrinthError::InvalidFile);
    }
    let parsed = reqwest::Url::parse(&file.url).map_err(|_| ModrinthError::InvalidFile)?;
    if parsed.scheme() != "https" || parsed.host_str() != Some("cdn.modrinth.com") {
        return Err(ModrinthError::InvalidFile);
    }

    let destination = mods_dir.join(&file.filename);
    if destination.exists() {
        return Err(ModrinthError::AlreadyInstalled);
    }
    download_all(vec![DownloadItem {
        url: file.url.clone(),
        dest: destination,
        sha1: file.hashes.sha1.clone(),
        size: file.size,
    }], 1, |_| {}).await?;
    Ok(file.filename.clone())
}

fn checked_instance_dir(root: &Path, id: &str) -> Result<PathBuf, ModrinthError> {
    let canonical_root = fs::canonicalize(root).map_err(|_| ModrinthError::InstanceNotFound)?;
    let candidate = root.join(id);
    let metadata = fs::symlink_metadata(&candidate).map_err(|_| ModrinthError::InstanceNotFound)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(ModrinthError::InstanceNotFound);
    }
    let canonical = fs::canonicalize(&candidate)?;
    if canonical.parent() != Some(canonical_root.as_path()) {
        return Err(ModrinthError::InstanceNotFound);
    }
    Ok(canonical)
}

fn safe_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 64
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn safe_version(value: &str) -> bool {
    !value.is_empty() && value.len() <= 32
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

fn safe_filename(value: &str) -> bool {
    !value.is_empty() && value.len() <= 180 && value.to_ascii_lowercase().ends_with(".jar")
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'(' | b')' | b' ' | b'+'))
}
