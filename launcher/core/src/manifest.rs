//! Mojang's official Minecraft Java Edition version manifest client.

use serde::Deserialize;

/// Mojang's version manifest v2 endpoint.
pub const MOJANG_MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

const MANIFEST_PATH: &str = "/mc/game/version_manifest_v2.json";

/// Errors returned while retrieving or decoding Mojang's version manifest.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not request Mojang's version manifest: {0}")]
    Request(#[from] reqwest::Error),

    #[error("Mojang's version manifest returned HTTP status {0}")]
    HttpStatus(u16),

    #[error("could not decode Mojang's version manifest: {0}")]
    Json(#[from] serde_json::Error),
}

/// The latest release and snapshot identifiers published by Mojang.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct LatestVersions {
    pub release: String,
    pub snapshot: String,
}

/// A version entry in Mojang's v2 manifest.
///
/// Additional manifest fields are intentionally ignored so Mojang can extend
/// the response without breaking older launcher builds.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct VersionRef {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: String,
    pub url: String,
    pub sha1: String,
}

/// The catalogue of Minecraft Java Edition versions published by Mojang.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    pub latest: LatestVersions,
    pub versions: Vec<VersionRef>,
}

impl Manifest {
    /// Finds a version by its exact Mojang version ID.
    pub fn find(&self, id: &str) -> Option<&VersionRef> {
        self.versions.iter().find(|version| version.id == id)
    }
}

/// Fetches Mojang's version manifest v2.
///
/// The argument may be either a metadata host (or test server host), or the
/// complete manifest URL. Accepting a host keeps the production endpoint
/// fixed while allowing tests to serve the same route locally.
pub async fn fetch_manifest(base: &str) -> Result<Manifest, Error> {
    let endpoint = if base.ends_with("version_manifest_v2.json") {
        base.to_owned()
    } else {
        format!("{}{}", base.trim_end_matches('/'), MANIFEST_PATH)
    };

    let response = reqwest::get(endpoint).await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::HttpStatus(status.as_u16()));
    }

    let body = response.bytes().await?;
    Ok(serde_json::from_slice(&body)?)
}
