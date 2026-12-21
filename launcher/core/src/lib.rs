//! Launcher logic that does not depend on the UI: manifests, downloads, instances, accounts.

pub mod download;
pub mod manifest;
pub mod version;

pub use download::{download_all, DownloadItem, Progress};
pub use manifest::{Error as ManifestError, Manifest, VersionRef};
pub use version::{resolve_libraries, Arch, Library, Os, VersionJson};
