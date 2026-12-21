//! Launcher logic that does not depend on the UI: manifests, downloads, instances, accounts.

pub mod manifest;
pub mod version;

pub use manifest::{Error as ManifestError, Manifest, VersionRef};
pub use version::{resolve_libraries, Arch, Library, Os, VersionJson};
