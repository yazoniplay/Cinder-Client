use cinder_core::manifest::{fetch_manifest, Error, MOJANG_MANIFEST_URL};
use wiremock::{
    matchers::{method, path},
    Mock, MockServer, ResponseTemplate,
};

const FIXTURE: &str = include_str!("fixtures/version_manifest_v2.json");
const MANIFEST_PATH: &str = "/mc/game/version_manifest_v2.json";

#[tokio::test]
async fn finds_1_21_4() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(MANIFEST_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_raw(FIXTURE, "application/json"))
        .mount(&server)
        .await;

    let manifest = fetch_manifest(&server.uri()).await.expect("manifest should load");
    let version = manifest.find("1.21.4").expect("1.21.4 should exist");

    assert_eq!(version.id, "1.21.4");
    assert_eq!(version.version_type, "release");
    assert_eq!(
        version.url,
        "https://piston-meta.mojang.com/v1/packages/fixture/1.21.4.json"
    );
    assert_eq!(version.sha1, "0123456789abcdef0123456789abcdef01234567");
}

#[tokio::test]
async fn unknown_version_is_none() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(MANIFEST_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_raw(FIXTURE, "application/json"))
        .mount(&server)
        .await;

    let manifest = fetch_manifest(&server.uri()).await.expect("manifest should load");
    assert!(manifest.find("not-a-real-version").is_none());
}

#[tokio::test]
async fn malformed_json_is_error_not_panic() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(MANIFEST_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_string("{ definitely not json"))
        .mount(&server)
        .await;

    let result = fetch_manifest(&server.uri()).await;
    assert!(matches!(result, Err(Error::Json(_))));
}

#[tokio::test]
async fn official_manifest_url_is_configured() {
    assert_eq!(
        MOJANG_MANIFEST_URL,
        "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"
    );
}

#[tokio::test]
async fn non_success_status_is_reported() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(MANIFEST_PATH))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;

    let result = fetch_manifest(&server.uri()).await;
    assert!(matches!(result, Err(Error::HttpStatus(503))));
}
