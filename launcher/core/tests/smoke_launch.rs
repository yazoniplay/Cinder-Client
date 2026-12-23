//! Installs real Minecraft versions and starts them. Downloads hundreds of
//! megabytes, so it runs only where asked for: `cargo test --test smoke_launch -- --ignored`.
//!
//! A CI machine has no GPU, so the game can't open its window. Reaching the
//! "Setting user" log line still proves the files, classpath, Java runtime and
//! arguments are right.
use std::{fs, path::Path, process::Stdio, time::{Duration, Instant}};

use cinder_core::*;

async fn starts(root: &Path, version: &str, fabric: bool) {
    let store = InstanceStore::new(root.join("instances"));
    let loader = if fabric {
        Loader::Fabric { version: latest_stable_loader_version(version).await.unwrap() }
    } else {
        Loader::Vanilla
    };
    let name = format!("{version} {}", if fabric { "Fabric" } else { "Vanilla" });
    let instance = store.create_with_loader(&name, version, loader).unwrap();
    install_instance(store.root(), &instance, |_| {}).await.unwrap();

    let json: VersionJson = serde_json::from_slice(&fs::read(instance.dir.join("version.json")).unwrap()).unwrap();
    let component = json.java_version.as_ref().map_or("java-runtime-delta", |java| java.component.as_str());
    let java = ensure_java(component, &root.join("runtimes"), |_| {}).await.unwrap();
    let context = LaunchContext {
        java,
        game_dir: instance.dir.clone(),
        assets_dir: store.root().join("shared").join("assets"),
        libraries_dir: store.root().join("shared").join("libraries"),
        natives_dir: instance.dir.join("natives"),
        account: LaunchAccount::offline("Smoke", "00000000-0000-3000-8000-000000000001"),
        memory_mb: 1024,
    };

    let log = instance.dir.join("smoke.log");
    let file = fs::File::create(&log).unwrap();
    let mut command = build_command(&json, &context);
    command.current_dir(&instance.dir).stdout(Stdio::from(file.try_clone().unwrap())).stderr(Stdio::from(file));
    assert!(!command.get_args().any(|arg| arg == "--demo"));
    let mut child = command.spawn().unwrap();

    let deadline = Instant::now() + Duration::from_secs(120);
    let output = loop {
        let output = String::from_utf8_lossy(&fs::read(&log).unwrap_or_default()).into_owned();
        let finished = child.try_wait().unwrap().is_some();
        if output.contains("Setting user: Smoke") || finished || Instant::now() > deadline {
            break output;
        }
        std::thread::sleep(Duration::from_millis(500));
    };
    let _ = child.kill();
    let _ = child.wait();
    println!("----- {name} -----\n{output}");
    assert!(output.contains("Setting user: Smoke"), "{name} did not reach startup");
}

#[tokio::test]
#[ignore]
async fn real_versions_start() {
    let root = std::env::temp_dir().join(format!("cinder-smoke-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    starts(&root, "1.21.4", true).await;
    starts(&root, "1.20.1", false).await;
    starts(&root, "1.8.9", false).await;
}
