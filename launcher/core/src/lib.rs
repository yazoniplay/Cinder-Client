//! Launcher logic that does not depend on the UI: manifests, downloads, instances, accounts.

pub mod assets;
pub mod download;
pub mod java;
pub mod manifest;
pub mod version;

pub use assets::{asset_items, AssetIndex, AssetObject};
pub use download::{download_all, DownloadItem, Progress};
pub use java::{ensure_java, Error as JavaError, JAVA_RUNTIME_INDEX_URL};
pub use manifest::{Error as ManifestError, Manifest, VersionRef};
pub use version::{resolve_libraries, Arch, JavaVersion, Library, Os, VersionJson};
