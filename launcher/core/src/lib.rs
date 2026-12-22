//! Launcher logic that does not depend on the UI: manifests, downloads, instances, accounts.
pub mod accounts;
pub mod assets;
pub mod download;
pub mod fabric;
pub mod instances;
pub mod install;
pub mod java;
pub mod launch;
pub mod manifest;
pub mod mods;
pub mod modrinth;
pub mod settings;
pub mod version;

pub use accounts::{offline_account, Account, AccountError};
pub use assets::{asset_items, AssetIndex, AssetObject};
pub use download::{download_all, DownloadItem, Progress};
pub use fabric::{fetch_fabric_profile, merge as merge_fabric_profile, Error as FabricError, FABRIC_META_BASE_URL, latest_stable_loader_version};
pub use instances::{Instance, InstanceError, InstanceStore, Loader};
pub use install::{install_instance, InstallError};
pub use java::{ensure_java, Error as JavaError, JAVA_RUNTIME_INDEX_URL};
pub use launch::{build_command, LaunchAccount, LaunchContext};
pub use manifest::{Error as ManifestError, Manifest, VersionRef};
pub use mods::{list_mods, remove_mod, set_mod_enabled, ModEntry, ModError};
pub use modrinth::{install_modrinth_project, search_modrinth, ModrinthError, ModrinthHit};
pub use settings::{load_settings, save_settings, LauncherSettings, SettingsError};
pub use version::{resolve_libraries, Arch, AssetIndexRef, JavaVersion, Library, Os, VersionArguments, VersionJson};
