//! Launcher logic that does not depend on the UI: manifests, downloads, instances, accounts.

pub mod manifest;

pub use manifest::{Error as ManifestError, Manifest, VersionRef};

#[cfg(test)]
mod tests {
    #[test]
    fn it_runs() {
        assert_eq!(1 + 1, 2);
    }
}
