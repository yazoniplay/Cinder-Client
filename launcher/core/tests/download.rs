use std::{
    path::PathBuf,
    sync::{atomic::{AtomicU64, Ordering}, Arc, Mutex},
};
use cinder_core::download::{
    download_all, DownloadItem, Error, Progress, DEFAULT_CONCURRENCY, LOW_END_CONCURRENCY,
};
use wiremock::{
    matchers::{method, path},
    Mock, MockServer, ResponseTemplate,
};

const BODY: &[u8] = b"hello world";
const BODY_SHA1: &str = "2aae6c35c94fcfb415dbe95f408b9ce91ee846ed";

struct TestDirectory(PathBuf);
impl TestDirectory {
    fn new() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "cinder-core-download-{}-{}",
            std::process::id(), NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).expect("temporary test directory should be created");
        Self(path)
    }
    fn file(&self, name: &str) -> PathBuf { self.0.join(name) }
}
impl Drop for TestDirectory {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn item(server: &MockServer, destination: PathBuf) -> DownloadItem {
    DownloadItem {
        url: format!("{}/file", server.uri()),
        dest: destination,
        sha1: BODY_SHA1.to_owned(),
        size: BODY.len() as u64,
    }
}

#[tokio::test]
async fn skips_existing_file_with_matching_sha1() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/file")).expect(0)
        .respond_with(ResponseTemplate::new(200).set_body_bytes(BODY))
        .mount(&server).await;
    let directory = TestDirectory::new();
    let destination = directory.file("cached.jar");
    std::fs::write(&destination, BODY).unwrap();

    download_all(vec![item(&server, destination.clone())], DEFAULT_CONCURRENCY, |_| {})
        .await.expect("verified cached file should be reused");
    server.verify().await;
    assert_eq!(std::fs::read(destination).unwrap(), BODY);
}

#[tokio::test]
async fn redownloads_file_with_wrong_sha1() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/file")).expect(1)
        .respond_with(ResponseTemplate::new(200).set_body_bytes(BODY))
        .mount(&server).await;
    let directory = TestDirectory::new();
    let destination = directory.file("outdated.jar");
    std::fs::write(&destination, b"old corrupt content").unwrap();

    download_all(vec![item(&server, destination.clone())], DEFAULT_CONCURRENCY, |_| {})
        .await.expect("replacement download should verify");
    server.verify().await;
    assert_eq!(std::fs::read(destination).unwrap(), BODY);
}

#[tokio::test]
async fn hash_mismatch_from_server_fails_and_leaves_no_file() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/file"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(BODY))
        .mount(&server).await;
    let directory = TestDirectory::new();
    let destination = directory.file("bad-hash.jar");
    let mut download = item(&server, destination.clone());
    download.sha1 = "0000000000000000000000000000000000000000".to_owned();

    let result = download_all(vec![download], DEFAULT_CONCURRENCY, |_| {}).await;
    assert!(matches!(result, Err(Error::HashMismatch { .. })));
    assert!(!destination.exists());
    assert!(!directory.file("bad-hash.jar.part").exists());
}

#[tokio::test]
async fn truncated_response_fails_and_leaves_no_file() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/file"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"short"))
        .mount(&server).await;
    let directory = TestDirectory::new();
    let destination = directory.file("truncated.jar");
    let mut download = item(&server, destination.clone());
    download.size = 100;

    let result = download_all(vec![download], DEFAULT_CONCURRENCY, |_| {}).await;
    assert!(matches!(result, Err(Error::SizeMismatch { .. })));
    assert!(!destination.exists());
    assert!(!directory.file("truncated.jar.part").exists());
}

#[tokio::test]
async fn progress_reports_bytes_and_total() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/file"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(BODY))
        .mount(&server).await;
    let directory = TestDirectory::new();
    let snapshots = Arc::new(Mutex::new(Vec::<Progress>::new()));
    let callback_snapshots = Arc::clone(&snapshots);

    download_all(vec![item(&server, directory.file("progress.jar"))], DEFAULT_CONCURRENCY, move |p| {
        callback_snapshots.lock().unwrap().push(p);
    }).await.expect("download should succeed");

    let snapshots = snapshots.lock().unwrap();
    let last = snapshots.last().expect("initial and final progress should be reported");
    assert_eq!(last.bytes_done, BODY.len() as u64);
    assert_eq!(last.total_bytes, BODY.len() as u64);
    assert_eq!(last.completed_items, 1);
    assert_eq!(last.total_items, 1);
}

#[tokio::test]
async fn non_success_status_is_reported_without_partial_file() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/file"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server).await;
    let directory = TestDirectory::new();
    let destination = directory.file("unavailable.jar");
    let result = download_all(vec![item(&server, destination.clone())], DEFAULT_CONCURRENCY, |_| {}).await;

    assert!(matches!(result, Err(Error::HttpStatus { status: 503, .. })));
    assert!(!destination.exists());
    assert!(!directory.file("unavailable.jar.part").exists());
}

#[tokio::test]
async fn zero_concurrency_is_rejected() {
    let result = download_all(Vec::new(), 0, |_| {}).await;
    assert!(matches!(result, Err(Error::InvalidConcurrency)));
}

#[tokio::test]
async fn duplicate_destinations_are_rejected_before_network_requests() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/file")).expect(0)
        .respond_with(ResponseTemplate::new(200).set_body_bytes(BODY))
        .mount(&server).await;
    let directory = TestDirectory::new();
    let destination = directory.file("duplicate.jar");
    let result = download_all(
        vec![item(&server, destination.clone()), item(&server, destination)],
        DEFAULT_CONCURRENCY, |_| {},
    ).await;

    assert!(matches!(result, Err(Error::DuplicateDestination(_))));
    server.verify().await;
}

#[test]
fn concurrency_presets_match_launcher_plan() {
    assert_eq!(DEFAULT_CONCURRENCY, 6);
    assert_eq!(LOW_END_CONCURRENCY, 4);
}
