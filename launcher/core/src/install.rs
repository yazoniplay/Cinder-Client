//! End-to-end installation of a Mojang Java Edition instance.
use std::{fs, io::Cursor, path::Path};
use reqwest::Client;
use serde::Deserialize;
use sha1::{Digest, Sha1};
use thiserror::Error;

use crate::{
    assets::{asset_items, AssetIndex},
    download::{download_all, DownloadItem, Progress, LOW_END_CONCURRENCY},
    fabric,
    instances::{Instance, Loader},
    manifest::{fetch_manifest, MOJANG_MANIFEST_URL},
    version::{resolve_libraries, Arch, Os, VersionJson},
};

#[derive(Debug, Error)]
pub enum InstallError {
    #[error("Minecraft version {0} was not found in Mojang's manifest")]
    VersionNotFound(String),
    #[error("Mojang request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("Mojang returned HTTP status {0}")]
    HttpStatus(u16),
    #[error("invalid version metadata: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Mojang manifest failed: {0}")]
    Manifest(#[from] crate::manifest::Error),
    #[error("download failed: {0}")]
    Download(#[from] crate::download::Error),
    #[error("invalid or incomplete Minecraft metadata: {0}")]
    InvalidMetadata(&'static str),
    #[error("unsafe file path in Minecraft metadata: {0}")]
    UnsafePath(String),
    #[error("file operation failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("Fabric profile failed: {0}")]
    Fabric(#[from] crate::fabric::Error),
    #[error("native library archive failed: {0}")]
    Zip(#[from] zip::result::ZipError),
}

#[derive(Deserialize)]
struct VersionDownloads {
    client: crate::version::Artifact,
}

#[derive(Deserialize)]
struct AssetIndexMetadata {
    id: String,
    url: String,
    sha1: String,
    size: u64,
}

#[derive(Deserialize)]
struct MojangVersion {
    #[serde(rename = "assetIndex")]
    asset_index: AssetIndexMetadata,
    downloads: VersionDownloads,
}

/// Installs the selected instance with verified Mojang downloads. Shared
/// libraries and assets are cached once under the instances root.
pub async fn install_instance<F>(
    instances_root: &Path,
    instance: &Instance,
    progress: F,
) -> Result<(), InstallError>
where
    F: Fn(Progress) + Send + Sync,
{
    let manifest = fetch_manifest(MOJANG_MANIFEST_URL).await?;
    let version_ref = manifest.find(&instance.mc_version)
        .ok_or_else(|| InstallError::VersionNotFound(instance.mc_version.clone()))?;
    let client = Client::new();
    let response = client.get(&version_ref.url).send().await?;
    if !response.status().is_success() {
        return Err(InstallError::HttpStatus(response.status().as_u16()));
    }
    let metadata_bytes = response.bytes().await?;
    let metadata: MojangVersion = serde_json::from_slice(&metadata_bytes)?;
    let mut version: VersionJson = serde_json::from_slice(&metadata_bytes)?;

    if let Loader::Fabric { version: loader_version } = &instance.loader {
        let profile = fabric::fetch_fabric_profile(&instance.mc_version, loader_version).await?;
        version = fabric::merge(version, profile);
    }

    let canonical_root = fs::canonicalize(instances_root)?;
    let instance_metadata = fs::symlink_metadata(&instance.dir)?;
    if instance_metadata.file_type().is_symlink() || !instance_metadata.is_dir() {
        return Err(InstallError::UnsafePath(instance.dir.display().to_string()));
    }
    let canonical_instance = fs::canonicalize(&instance.dir)?;
    if canonical_instance.parent() != Some(canonical_root.as_path())
        || canonical_instance.file_name().and_then(|name| name.to_str()) != Some(instance.id.as_str())
    {
        return Err(InstallError::UnsafePath(instance.dir.display().to_string()));
    }
    let game_dir = canonical_instance.as_path();
    let libraries_dir = instances_root.join("shared").join("libraries");
    let assets_dir = instances_root.join("shared").join("assets");
    let natives_dir = game_dir.join("natives");
    let base_version_dir = game_dir.join("versions").join(&instance.mc_version);
    fs::create_dir_all(&base_version_dir)?;
    fs::create_dir_all(&libraries_dir)?;
    fs::create_dir_all(&assets_dir)?;
    fs::create_dir_all(&natives_dir)?;

    let client_artifact = &metadata.downloads.client;
    if client_artifact.url.is_empty() || client_artifact.sha1.as_deref().is_none_or(str::is_empty) || client_artifact.size.is_none() {
        return Err(InstallError::InvalidMetadata("client download"));
    }
    let client_jar = base_version_dir.join(format!("{}.jar", instance.mc_version));
    let mut downloads = vec![DownloadItem {
        url: client_artifact.url.clone(),
        dest: client_jar,
        sha1: client_artifact.sha1.clone().unwrap(),
        size: client_artifact.size.unwrap(),
    }];

    let resolved = resolve_libraries(&version, Os::Windows, Arch::X86_64);
    let mut native_jars = Vec::new();
    for library in &resolved {
        validate_relative_path(&library.path)?;
        if !library.url.starts_with("https://") {
            return Err(InstallError::InvalidMetadata("library artifact"));
        }
        if library.sha1.is_empty() || library.size == 0 {
            // Some Fabric entries publish no checksum; Maven serves it beside the jar.
            download_with_sidecar(&client, &library.url, &libraries_dir.join(&library.path)).await?;
            continue;
        }
        if library.sha1.len() != 40 {
            return Err(InstallError::InvalidMetadata("library artifact"));
        }
        let destination = libraries_dir.join(&library.path);
        downloads.push(DownloadItem {
            url: library.url.clone(),
            dest: destination.clone(),
            sha1: library.sha1.clone(),
            size: library.size,
        });
        if library.native { native_jars.push(destination); }
    }

    let index = &metadata.asset_index;
    if index.id.is_empty() || index.id.contains('/') || index.id.contains('\\')
        || index.sha1.len() != 40 || !index.url.starts_with("https://")
    {
        return Err(InstallError::InvalidMetadata("asset index"));
    }
    let index_path = assets_dir.join("indexes").join(format!("{}.json", index.id));
    downloads.push(DownloadItem {
        url: index.url.clone(),
        dest: index_path.clone(),
        sha1: index.sha1.clone(),
        size: index.size,
    });

    // Keep concurrency intentionally low for older integrated-GPU machines.
    download_all(downloads, LOW_END_CONCURRENCY.min(3), &progress).await?;
    let index: AssetIndex = serde_json::from_slice(&fs::read(&index_path)?)?;
    download_all(asset_items(&index, &assets_dir), LOW_END_CONCURRENCY.min(3), &progress).await?;

    if natives_dir.exists() { fs::remove_dir_all(&natives_dir)?; }
    fs::create_dir_all(&natives_dir)?;
    for jar in native_jars {
        extract_natives(&jar, &natives_dir)?;
    }

    fs::write(game_dir.join("version.json"), serde_json::to_vec_pretty(&version)?)?;
    Ok(())
}

async fn download_with_sidecar(client: &Client, url: &str, destination: &Path) -> Result<(), InstallError> {
    let sidecar = client.get(format!("{url}.sha1")).send().await?;
    if !sidecar.status().is_success() {
        return Err(InstallError::HttpStatus(sidecar.status().as_u16()));
    }
    let expected = sidecar.text().await?.trim().to_ascii_lowercase();
    if expected.len() != 40 {
        return Err(InstallError::InvalidMetadata("library checksum"));
    }
    let matches = |bytes: &[u8]| Sha1::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>() == expected;
    if fs::read(destination).is_ok_and(|bytes| matches(&bytes)) {
        return Ok(());
    }
    let response = client.get(url).send().await?;
    if !response.status().is_success() {
        return Err(InstallError::HttpStatus(response.status().as_u16()));
    }
    let bytes = response.bytes().await?;
    if !matches(&bytes) {
        return Err(InstallError::InvalidMetadata("library checksum mismatch"));
    }
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(destination, &bytes)?;
    Ok(())
}

fn validate_relative_path(value: &str) -> Result<(), InstallError> {
    let invalid = value.is_empty()
        || value.starts_with('/')
        || value.contains('\\')
        || value.contains(':')
        || value.split('/').any(|part| part.is_empty() || part == "." || part == "..");
    if invalid {
        return Err(InstallError::UnsafePath(value.to_owned()));
    }
    Ok(())
}

fn extract_natives(jar: &Path, destination: &Path) -> Result<(), InstallError> {
    let bytes = fs::read(jar)?;
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        if entry.is_dir() || entry.name().starts_with("META-INF/") { continue; }
        let name = entry.name().replace('\\', "/");
        validate_relative_path(&name)?;
        let output = destination.join(&name);
        if let Some(parent) = output.parent() { fs::create_dir_all(parent)?; }
        let mut file = fs::File::create(output)?;
        std::io::copy(&mut entry, &mut file)?;
    }
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::validate_relative_path;
    #[test]
    fn rejects_paths_that_escape_the_library_directory() {
        for path in ["../outside.jar", "/absolute.jar", "C:/outside.jar", "folder/../../outside.jar"] {
            assert!(validate_relative_path(path).is_err());
        }
    }
    #[test]
    fn accepts_normal_maven_paths() {
        assert!(validate_relative_path("org/example/library/1.0/library-1.0.jar").is_ok());
    }
}
