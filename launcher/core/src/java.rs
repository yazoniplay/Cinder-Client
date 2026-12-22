//! Mojang-managed Java runtime selection and installation.

use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
};

use reqwest::Client;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use thiserror::Error;
use tokio::fs;

use crate::download::{download_all, DownloadItem, Error as DownloadError, Progress, LOW_END_CONCURRENCY};

/// Mojang's content-addressed Java runtime catalogue.
pub const JAVA_RUNTIME_INDEX_URL: &str =
    "https://piston-meta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

#[derive(Debug, Error)]
pub enum Error {
    #[error("unsupported platform for Mojang's bundled Java runtime")]
    UnsupportedPlatform,
    #[error("invalid Java runtime component name: {0}")]
    InvalidComponent(String),
    #[error("Java runtime component {component} is unavailable for {platform}")]
    RuntimeUnavailable { component: String, platform: String },
    #[error("Mojang returned an invalid runtime file path: {0}")]
    InvalidRuntimePath(String),
    #[error("Mojang runtime manifest has an invalid file entry: {0}")]
    InvalidRuntimeFile(String),
    #[error("Mojang runtime manifest does not contain bin/javaw.exe")]
    MissingJavaExecutable,
    #[error("request for {url} failed: {source}")]
    Request { url: String, #[source] source: reqwest::Error },
    #[error("Mojang returned HTTP status {status} for {url}")]
    HttpStatus { url: String, status: u16 },
    #[error("could not decode Mojang runtime metadata: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Java runtime download failed: {0}")]
    Download(#[from] DownloadError),
    #[error("I/O operation failed for {path:?}: {source}")]
    Io { path: PathBuf, #[source] source: std::io::Error },
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeIndex {
    #[serde(flatten)]
    platforms: HashMap<String, HashMap<String, Vec<RuntimeRelease>>>,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeRelease {
    #[serde(default)]
    availability: RuntimeAvailability,
    manifest: RuntimeManifestRef,
    version: RuntimeVersion,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct RuntimeAvailability {
    #[serde(default)]
    progress: u32,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeManifestRef {
    sha1: String,
    size: u64,
    url: String,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeVersion {
    name: String,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeManifest {
    files: BTreeMap<String, RuntimeFile>,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeFile {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    downloads: Option<RuntimeDownloads>,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeDownloads {
    #[serde(default)]
    raw: Option<RuntimeArtifact>,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeArtifact {
    sha1: String,
    size: u64,
    url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct InstalledRuntime {
    component: String,
    runtime_version: String,
    manifest_sha1: String,
}

/// Ensures the platform's Mojang runtime for `component` is installed and
/// returns its `bin/javaw.exe` path.
///
/// Mojang's runtime catalogue is checked on each call. An installation is
/// reused only when its marker matches the selected runtime manifest and the
/// Java executable is present. Every downloaded runtime file is verified by
/// the shared downloader before the installation marker is written.
pub async fn ensure_java<F>(
    component: &str,
    runtimes_dir: &Path,
    progress: F,
) -> Result<PathBuf, Error>
where
    F: Fn(Progress) + Send + Sync,
{
    let platform = current_platform()?;
    ensure_java_from_index(component, runtimes_dir, JAVA_RUNTIME_INDEX_URL, platform, progress).await
}

async fn ensure_java_from_index<F>(
    component: &str,
    runtimes_dir: &Path,
    index_url: &str,
    platform: &str,
    progress: F,
) -> Result<PathBuf, Error>
where
    F: Fn(Progress) + Send + Sync,
{
    if !is_safe_name(component) {
        return Err(Error::InvalidComponent(component.to_owned()));
    }

    let client = Client::new();
    let index: RuntimeIndex = fetch_json(&client, index_url).await?;
    let release = index
        .platforms
        .get(platform)
        .and_then(|components| components.get(component))
        .and_then(|releases| releases.iter().find(|release| release.availability.progress >= 100))
        .ok_or_else(|| Error::RuntimeUnavailable {
            component: component.to_owned(),
            platform: platform.to_owned(),
        })?;

    if !is_sha1(&release.manifest.sha1) || release.manifest.url.is_empty() || !is_safe_name(&release.version.name) {
        return Err(Error::InvalidRuntimeFile("runtime manifest reference".to_owned()));
    }

    let runtime_dir = runtimes_dir.join(component).join(&release.version.name);
    let java_path = runtime_dir.join("bin").join("javaw.exe");
    let marker_path = runtime_dir.join(".cinder-runtime.json");
    let expected_marker = InstalledRuntime {
        component: component.to_owned(),
        runtime_version: release.version.name.clone(),
        manifest_sha1: release.manifest.sha1.to_ascii_lowercase(),
    };

    if installed_marker_matches(&marker_path, &java_path, &expected_marker).await? {
        return Ok(java_path);
    }

    let manifest_cache_dir = runtimes_dir.join(".manifests");
    let manifest_path = manifest_cache_dir.join(format!("{}.json", release.manifest.sha1.to_ascii_lowercase()));
    fs::create_dir_all(&manifest_cache_dir)
        .await
        .map_err(|source| io_error(&manifest_cache_dir, source))?;

    download_all(
        vec![DownloadItem {
            url: release.manifest.url.clone(),
            dest: manifest_path.clone(),
            sha1: release.manifest.sha1.clone(),
            size: release.manifest.size,
        }],
        1,
        &progress,
    )
    .await?;

    let manifest_bytes = fs::read(&manifest_path).await.map_err(|source| io_error(&manifest_path, source))?;
    let manifest: RuntimeManifest = serde_json::from_slice(&manifest_bytes)?;
    let mut downloads = Vec::new();
    let mut has_java_executable = false;

    for (relative_path, entry) in manifest.files {
        if entry.kind != "file" {
            continue;
        }

        let destination = safe_runtime_destination(&runtime_dir, &relative_path)?;
        if relative_path == "bin/javaw.exe" {
            has_java_executable = true;
        }

        let artifact = entry
            .downloads
            .and_then(|downloads| downloads.raw)
            .ok_or_else(|| Error::InvalidRuntimeFile(relative_path.clone()))?;

        if !is_sha1(&artifact.sha1) || artifact.url.is_empty() {
            return Err(Error::InvalidRuntimeFile(relative_path));
        }

        downloads.push(DownloadItem {
            url: artifact.url,
            dest: destination,
            sha1: artifact.sha1,
            size: artifact.size,
        });
    }

    if !has_java_executable {
        return Err(Error::MissingJavaExecutable);
    }

    download_all(downloads, LOW_END_CONCURRENCY.min(3), &progress).await?;

    if !is_regular_file(&java_path).await? {
        return Err(Error::MissingJavaExecutable);
    }

    let marker_bytes = serde_json::to_vec(&expected_marker)?;
    let temporary_marker = append_suffix(&marker_path, ".part");
    fs::write(&temporary_marker, marker_bytes)
        .await
        .map_err(|source| io_error(&temporary_marker, source))?;
    match fs::remove_file(&marker_path).await {
        Ok(()) => {}
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {}
        Err(source) => return Err(io_error(&marker_path, source)),
    }
    fs::rename(&temporary_marker, &marker_path)
        .await
        .map_err(|source| io_error(&marker_path, source))?;

    Ok(java_path)
}

async fn fetch_json<T: DeserializeOwned>(client: &Client, url: &str) -> Result<T, Error> {
    let response = client.get(url).send().await.map_err(|source| Error::Request {
        url: url.to_owned(),
        source,
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::HttpStatus {
            url: url.to_owned(),
            status: status.as_u16(),
        });
    }
    let bytes = response.bytes().await.map_err(|source| Error::Request {
        url: url.to_owned(),
        source,
    })?;
    Ok(serde_json::from_slice(&bytes)?)
}

async fn installed_marker_matches(
    marker_path: &Path,
    java_path: &Path,
    expected: &InstalledRuntime,
) -> Result<bool, Error> {
    if !is_regular_file(java_path).await? {
        return Ok(false);
    }

    let marker = match fs::read(marker_path).await {
        Ok(bytes) => serde_json::from_slice::<InstalledRuntime>(&bytes).ok(),
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => None,
        Err(source) => return Err(io_error(marker_path, source)),
    };

    Ok(marker.as_ref() == Some(expected))
}

async fn is_regular_file(path: &Path) -> Result<bool, Error> {
    match fs::symlink_metadata(path).await {
        Ok(metadata) => Ok(metadata.is_file() && !metadata.file_type().is_symlink()),
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(source) => Err(io_error(path, source)),
    }
}

fn safe_runtime_destination(root: &Path, relative_path: &str) -> Result<PathBuf, Error> {
    let invalid = relative_path.is_empty()
        || relative_path.starts_with('/')
        || relative_path.contains(char::from(92))
        || relative_path.split('/').any(|part| {
            part.is_empty() || part == "." || part == ".." || part.contains(':')
        });
    if invalid {
        return Err(Error::InvalidRuntimePath(relative_path.to_owned()));
    }
    let mut destination = root.to_path_buf();
    for part in relative_path.split('/') {
        destination.push(part);
    }
    Ok(destination)
}

fn is_safe_name(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')
        })
}

fn is_sha1(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(suffix);
    PathBuf::from(value)
}

fn io_error(path: &Path, source: std::io::Error) -> Error {
    Error::Io {
        path: path.to_path_buf(),
        source,
    }
}

fn current_platform() -> Result<&'static str, Error> {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    { return Ok("windows-x64"); }

    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    { return Ok("windows-arm64"); }

    #[cfg(all(target_os = "windows", target_arch = "x86"))]
    { return Ok("windows-x86"); }

    #[allow(unreachable_code)]
    Err(Error::UnsupportedPlatform)
}

#[cfg(test)]
mod tests {
    use super::{ensure_java_from_index, InstalledRuntime, JAVA_RUNTIME_INDEX_URL};
    use serde_json::json;
    use sha1::{Digest, Sha1};
    use std::{path::Path, sync::atomic::{AtomicU64, Ordering}};
    use wiremock::{matchers::{method, path}, Mock, MockServer, ResponseTemplate};

    fn digest_hex(bytes: &[u8]) -> String {
        Sha1::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
    }

    struct TestDirectory(std::path::PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            static NEXT_ID: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "cinder-core-java-{}-{}",
                std::process::id(), NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }

    async fn mounted_index(server: &MockServer, manifest_body: &[u8]) {
        let manifest_sha1 = digest_hex(manifest_body);
        let index = json!({
            "windows-x64": {
                "java-runtime-delta": [{
                    "availability": { "group": 1, "progress": 100 },
                    "manifest": {
                        "sha1": manifest_sha1,
                        "size": manifest_body.len(),
                        "url": format!("{}/runtime.json", server.uri())
                    },
                    "version": { "name": "21.0.test" }
                }]
            }
        });

        Mock::given(method("GET")).and(path("/all.json"))
            .respond_with(ResponseTemplate::new(200).set_body_json(index))
            .mount(server).await;
    }

    #[tokio::test]
    async fn ensure_java_reuses_installed_runtime() {
        let server = MockServer::start().await;
        let manifest_body = br#"{"files":{"bin":{"type":"directory"}}}"#;
        mounted_index(&server, manifest_body).await;

        Mock::given(method("GET")).and(path("/runtime.json"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(manifest_body)).expect(0)
            .mount(&server).await;
        Mock::given(method("GET")).and(path("/javaw.exe"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"java")).expect(0)
            .mount(&server).await;

        let directory = TestDirectory::new();
        let runtime_dir = directory.0.join("java-runtime-delta").join("21.0.test");
        std::fs::create_dir_all(runtime_dir.join("bin")).unwrap();
        std::fs::write(runtime_dir.join("bin/javaw.exe"), b"existing java").unwrap();

        let marker = InstalledRuntime {
            component: "java-runtime-delta".to_owned(),
            runtime_version: "21.0.test".to_owned(),
            manifest_sha1: digest_hex(manifest_body),
        };
        std::fs::write(
            runtime_dir.join(".cinder-runtime.json"),
            serde_json::to_vec(&marker).unwrap(),
        ).unwrap();

        let java = ensure_java_from_index(
            "java-runtime-delta",
            &directory.0,
            &format!("{}/all.json", server.uri()),
            "windows-x64",
            |_| {},
        )
        .await
        .expect("matching installed runtime should be reused");

        assert_eq!(java, runtime_dir.join("bin/javaw.exe"));
        server.verify().await;
    }

    #[tokio::test]
    async fn ensure_java_installs_verified_runtime_files() {
        let server = MockServer::start().await;
        let java_bytes = b"verified java runtime executable";
        let java_sha1 = digest_hex(java_bytes);
        let runtime_manifest = json!({
            "files": {
                "bin": { "type": "directory" },
                "bin/javaw.exe": {
                    "type": "file",
                    "downloads": {
                        "raw": {
                            "sha1": java_sha1,
                            "size": java_bytes.len(),
                            "url": format!("{}/javaw.exe", server.uri())
                        }
                    }
                }
            }
        });
        let manifest_body = serde_json::to_vec(&runtime_manifest).unwrap();
        mounted_index(&server, &manifest_body).await;

        Mock::given(method("GET")).and(path("/runtime.json"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(manifest_body.clone()))
            .mount(&server).await;
        Mock::given(method("GET")).and(path("/javaw.exe"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(java_bytes))
            .mount(&server).await;

        let directory = TestDirectory::new();
        let java = ensure_java_from_index(
            "java-runtime-delta",
            &directory.0,
            &format!("{}/all.json", server.uri()),
            "windows-x64",
            |_| {},
        )
        .await
        .expect("runtime should install and verify");

        assert!(java.ends_with("java-runtime-delta/21.0.test/bin/javaw.exe"));
        assert_eq!(std::fs::read(&java).unwrap(), java_bytes);
        assert!(java.parent().unwrap().parent().unwrap().join(".cinder-runtime.json").is_file());
    }

    #[test]
    fn runtime_index_url_is_mojang_piston_metadata() {
        assert_eq!(
            JAVA_RUNTIME_INDEX_URL,
            "https://piston-meta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json"
        );
    }

    #[test]
    fn unsafe_runtime_paths_are_rejected() {
        assert!(super::safe_runtime_destination(Path::new("runtimes"), "../outside").is_err());
        assert!(super::safe_runtime_destination(Path::new("runtimes"), "bin/../outside").is_err());
        assert!(super::safe_runtime_destination(Path::new("runtimes"), "C:/outside").is_err());
    }
}
