use cinder_core::version::{resolve_libraries, Arch, Os, VersionJson};

const FIXTURE: &str = include_str!("fixtures/1.21.4.json");
fn version() -> VersionJson { serde_json::from_str(FIXTURE).expect("fixture should parse") }

#[test]
fn windows_x64_includes_lwjgl_natives_windows() {
    let libraries = resolve_libraries(&version(), Os::Windows, Arch::X86_64);
    let native = libraries.iter().find(|item| item.native).expect("Windows native classifier");
    assert_eq!(native.name, "org.lwjgl:lwjgl:3.3.3:natives-windows-64");
    assert_eq!(native.path, "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar");
    assert!(native.url.ends_with("lwjgl-3.3.3-natives-windows.jar"));
}

#[test]
fn linux_only_library_is_excluded_on_windows() {
    let items = resolve_libraries(&version(), Os::Windows, Arch::X86_64);
    assert!(!items.iter().any(|item| item.name == "com.example:linux-only:1.0"));
}

#[test]
fn libraries_have_unique_paths() {
    let items = resolve_libraries(&version(), Os::Windows, Arch::X86);
    let mut paths = std::collections::HashSet::new();
    assert!(items.iter().all(|item| paths.insert(&item.path)));
}

#[test]
fn last_matching_rule_wins() {
    let x64 = resolve_libraries(&version(), Os::Windows, Arch::X86_64);
    let x86 = resolve_libraries(&version(), Os::Windows, Arch::X86);
    assert!(!x64.iter().any(|item| item.name == "com.example:windows-x64-only:1.0"));
    assert!(x86.iter().any(|item| item.name == "com.example:windows-x64-only:1.0"));
}

#[test]
fn linux_gets_linux_native_classifier_only() {
    let items = resolve_libraries(&version(), Os::Linux, Arch::X86_64);
    assert!(items.iter().any(|item| item.native && item.path.ends_with("natives-linux.jar")));
    assert!(!items.iter().any(|item| item.native && item.path.ends_with("natives-windows.jar")));
}

#[test]
fn artifact_metadata_is_preserved() {
    let items = resolve_libraries(&version(), Os::Windows, Arch::X86);
    let lwjgl = items.iter().find(|item| !item.native && item.name == "org.lwjgl:lwjgl:3.3.3").unwrap();
    assert_eq!(lwjgl.sha1, "1111111111111111111111111111111111111111");
    assert_eq!(lwjgl.size, 100000);
}

#[test]
fn parses_java_runtime_component() {
    let version: VersionJson = serde_json::from_str(
        r#"{"javaVersion":{"component":"java-runtime-delta","majorVersion":21}}"#,
    )
    .expect("Java runtime metadata should parse");
    let java = version.java_version.expect("Java runtime requirement should be present");
    assert_eq!(java.component, "java-runtime-delta");
    assert_eq!(java.major_version, Some(21));
}
