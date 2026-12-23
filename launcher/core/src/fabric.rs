//! Fabric Meta profile retrieval and Mojang version-profile merging.
use std::collections::HashSet;

use reqwest::Client;
use serde::Deserialize;
use thiserror::Error;
use crate::version::VersionJson;

/// Official Fabric Meta API base URL.
pub const FABRIC_META_BASE_URL: &str = "https://meta.fabricmc.net/";

#[derive(Debug, Error)]
pub enum Error {
    #[error("Minecraft version and Fabric Loader version must not be empty")]
    EmptyVersion,
    #[error("invalid Fabric Meta base URL: {0}")]
    InvalidUrl(String),
    #[error("could not request Fabric profile from {url}: {source}")]
    Request { url: String, #[source] source: reqwest::Error },
    #[error("Fabric Meta returned HTTP status {status} for {url}")]
    HttpStatus { url: String, status: u16 },
    #[error("could not decode Fabric profile JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Fabric profile targets Minecraft {actual:?}, expected {expected}")]
    VersionMismatch { expected: String, actual: Option<String> },
}

#[derive(Deserialize)]
struct LoaderVersionEntry {
    loader: LoaderVersion,
}

#[derive(Deserialize)]
struct LoaderVersion {
    version: String,
    #[serde(default)]
    stable: bool,
}

/// Returns the newest stable Fabric Loader version for a Minecraft release.
pub async fn latest_stable_loader_version(game: &str) -> Result<String, Error> {
    if game.is_empty() || game.len() > 32
        || !game.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return Err(Error::EmptyVersion);
    }
    let url = format!("{}v2/versions/loader/{game}", FABRIC_META_BASE_URL);
    let response = Client::new().get(&url).send().await.map_err(|source| Error::Request {
        url: url.clone(), source,
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::HttpStatus { url, status: status.as_u16() });
    }
    let versions: Vec<LoaderVersionEntry> = response.json().await.map_err(|source| Error::Request {
        url: url.clone(), source,
    })?;
    versions.into_iter().find(|entry| entry.loader.stable)
        .map(|entry| entry.loader.version)
        .ok_or(Error::EmptyVersion)
}

/// Fetches the standard client profile for the requested Minecraft and Fabric Loader versions.
pub async fn fetch_fabric_profile(game: &str, loader: &str) -> Result<VersionJson, Error> {
    fetch_fabric_profile_from(FABRIC_META_BASE_URL, game, loader).await
}

async fn fetch_fabric_profile_from(base: &str, game: &str, loader: &str) -> Result<VersionJson, Error> {
    if game.trim().is_empty() || loader.trim().is_empty() {
        return Err(Error::EmptyVersion);
    }

    let mut endpoint = reqwest::Url::parse(base).map_err(|error| Error::InvalidUrl(error.to_string()))?;
    {
        let mut segments = endpoint.path_segments_mut().map_err(|_| Error::InvalidUrl(base.to_owned()))?;
        segments.pop_if_empty();
        segments.extend(["v2", "versions", "loader", game, loader, "profile", "json"]);
    }

    let url = endpoint.to_string();
    let response = Client::new().get(&url).send().await.map_err(|source| Error::Request {
        url: url.clone(), source,
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::HttpStatus { url, status: status.as_u16() });
    }

    let bytes = response.bytes().await.map_err(|source| Error::Request {
        url: url.clone(), source,
    })?;
    let profile: VersionJson = serde_json::from_slice(&bytes)?;
    if profile.inherits_from.as_deref() != Some(game) {
        return Err(Error::VersionMismatch { expected: game.to_owned(), actual: profile.inherits_from });
    }
    Ok(profile)
}

/// Combines a Mojang version with a Fabric profile. Vanilla libraries remain
/// first; Fabric libraries and game/JVM arguments are appended in profile order.
pub fn merge(mut base: VersionJson, fabric: VersionJson) -> VersionJson {
    if fabric.id.is_some() { base.id = fabric.id; }
    if fabric.inherits_from.is_some() { base.inherits_from = fabric.inherits_from; }
    if fabric.main_class.is_some() { base.main_class = fabric.main_class; }
    if fabric.minecraft_arguments.is_some() { base.minecraft_arguments = fabric.minecraft_arguments; }
    if fabric.java_version.is_some() { base.java_version = fabric.java_version; }

    if let Some(fabric_arguments) = fabric.arguments {
        match base.arguments.as_mut() {
            Some(base_arguments) => {
                base_arguments.game.extend(fabric_arguments.game);
                base_arguments.jvm.extend(fabric_arguments.jvm);
            }
            None => base.arguments = Some(fabric_arguments),
        }
    }
    // Both sides can ship the same library (ASM, for one). Fabric refuses to
    // start with two copies, and it needs its own version.
    let replaced: HashSet<String> = fabric.libraries.iter().map(|library| artifact_key(&library.name)).collect();
    base.libraries.retain(|library| !replaced.contains(&artifact_key(&library.name)));
    base.libraries.extend(fabric.libraries);
    base
}

/// A Maven coordinate without its version: group, artifact and any classifier.
fn artifact_key(coordinate: &str) -> String {
    coordinate.split(':').enumerate().filter(|(index, _)| *index != 2)
        .map(|(_, part)| part).collect::<Vec<_>>().join(":")
}

#[cfg(test)]
mod tests {
    use super::{fetch_fabric_profile_from, merge, Error, FABRIC_META_BASE_URL};
    use crate::version::{VersionArguments, VersionJson};
    use wiremock::{matchers::{method, path}, Mock, MockServer, ResponseTemplate};

    const PROFILE: &str = include_str!("../tests/fixtures/fabric-1.21.4-0.16.10.json");

    fn parse_profile() -> VersionJson {
        serde_json::from_str(PROFILE).expect("Fabric fixture should parse")
    }

    fn base_version() -> VersionJson {
        serde_json::from_str(
            r#"{
                "id":"1.21.4",
                "mainClass":"net.minecraft.client.main.Main",
                "arguments":{"game":["--gameDir","gameDir"],"jvm":["-cp","classpath"]},
                "libraries":[
                    {"name":"org.ow2.asm:asm:9.6"},
                    {"name":"com.mojang:logging:1.5.10"}
                ],
                "javaVersion":{"component":"java-runtime-delta","majorVersion":21}
            }"#,
        ).expect("vanilla version should parse")
    }

    #[test]
    fn merge_uses_fabric_main_class() {
        let merged = merge(base_version(), parse_profile());
        assert_eq!(merged.main_class.as_deref(), Some("net.fabricmc.loader.impl.launch.knot.KnotClient"));
        assert_eq!(merged.id.as_deref(), Some("fabric-loader-0.16.10-1.21.4"));
        assert_eq!(merged.inherits_from.as_deref(), Some("1.21.4"));
    }

    #[test]
    fn merge_keeps_vanilla_libraries_and_adds_fabric_ones() {
        let merged = merge(base_version(), parse_profile());
        assert_eq!(merged.libraries.len(), 4);
        assert_eq!(merged.libraries[0].name, "org.ow2.asm:asm:9.6");
        assert_eq!(merged.libraries[1].name, "com.mojang:logging:1.5.10");
        assert_eq!(merged.libraries[2].name, "net.fabricmc:fabric-loader:0.16.10");
        assert_eq!(merged.libraries[3].name, "net.fabricmc:intermediary:1.21.4");
    }

    #[test]
    fn fabric_version_of_a_shared_library_wins() {
        let library = |name: &str| serde_json::from_value::<VersionJson>(serde_json::json!({"libraries":[{"name":name}]})).unwrap();
        let mut base = library("org.ow2.asm:asm:9.6");
        base.libraries.extend(library("org.lwjgl:lwjgl:3.3.3:natives-windows").libraries);
        let mut fabric = library("org.ow2.asm:asm:9.10.1");
        fabric.libraries.extend(library("org.lwjgl:lwjgl:3.3.3").libraries);
        let names: Vec<String> = merge(base, fabric).libraries.into_iter().map(|library| library.name).collect();
        assert_eq!(names, ["org.lwjgl:lwjgl:3.3.3:natives-windows", "org.ow2.asm:asm:9.10.1", "org.lwjgl:lwjgl:3.3.3"]);
    }

    #[test]
    fn merge_appends_jvm_and_game_arguments() {
        let merged = merge(base_version(), parse_profile());
        let arguments = merged.arguments.expect("merged arguments should exist");
        assert_eq!(arguments.game.len(), 3);
        assert_eq!(arguments.jvm.len(), 3);
        assert_eq!(arguments.game[0], "--gameDir");
        assert_eq!(arguments.game[2], "--fabric");
        assert_eq!(arguments.jvm[0], "-cp");
        assert_eq!(arguments.jvm[2], "-Dfabric.debug=true");
    }

    #[test]
    fn merge_keeps_vanilla_java_requirement_when_fabric_omits_it() {
        let merged = merge(base_version(), parse_profile());
        let java = merged.java_version.expect("vanilla Java requirement should remain");
        assert_eq!(java.component, "java-runtime-delta");
        assert_eq!(java.major_version, Some(21));
    }

    #[tokio::test]
    async fn fetches_profile_from_fabric_meta_endpoint() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v2/versions/loader/1.21.4/0.16.10/profile/json"))
            .respond_with(ResponseTemplate::new(200).set_body_string(PROFILE))
            .expect(1).mount(&server).await;
        let profile = fetch_fabric_profile_from(&format!("{}/", server.uri()), "1.21.4", "0.16.10")
            .await.expect("Fabric profile should be fetched");
        assert_eq!(profile.id.as_deref(), Some("fabric-loader-0.16.10-1.21.4"));
        server.verify().await;
    }

    #[tokio::test]
    async fn rejects_profile_for_different_minecraft_version() {
        let server = MockServer::start().await;
        let wrong = r#"{"id":"fabric-loader-0.16.10-1.20.1","inheritsFrom":"1.20.1"}"#;
        Mock::given(method("GET"))
            .and(path("/v2/versions/loader/1.21.4/0.16.10/profile/json"))
            .respond_with(ResponseTemplate::new(200).set_body_string(wrong)).mount(&server).await;
        let error = fetch_fabric_profile_from(&format!("{}/", server.uri()), "1.21.4", "0.16.10")
            .await.expect_err("wrong game version must be rejected");
        assert!(matches!(error, Error::VersionMismatch { .. }));
    }

    #[tokio::test]
    async fn reports_non_success_http_status() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v2/versions/loader/1.21.4/0.16.10/profile/json"))
            .respond_with(ResponseTemplate::new(404)).mount(&server).await;
        let error = fetch_fabric_profile_from(&format!("{}/", server.uri()), "1.21.4", "0.16.10")
            .await.expect_err("HTTP errors must not be parsed as profiles");
        assert!(matches!(error, Error::HttpStatus { status: 404, .. }));
    }

    #[tokio::test]
    async fn rejects_empty_version_without_network_request() {
        let error = fetch_fabric_profile_from(FABRIC_META_BASE_URL, "", "0.16.10")
            .await.expect_err("empty game version must be rejected");
        assert!(matches!(error, Error::EmptyVersion));
    }

    #[test]
    fn argument_defaults_are_empty() {
        let arguments = VersionArguments::default();
        assert!(arguments.game.is_empty());
        assert!(arguments.jvm.is_empty());
    }
}
