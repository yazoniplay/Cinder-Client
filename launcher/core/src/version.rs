//! Mojang version JSON parsing and platform-specific library resolution.
use std::collections::HashSet;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os { Windows, Linux, MacOs }
impl Os {
    fn mojang_name(self) -> &'static str {
        match self { Self::Windows => "windows", Self::Linux => "linux", Self::MacOs => "osx" }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch { X86, X86_64, Arm32, Arm64 }
impl Arch {
    fn mojang_name(self) -> &'static str {
        match self { Self::X86 | Self::Arm32 => "x86", Self::X86_64 => "x86_64", Self::Arm64 => "arm64" }
    }
    fn classifier_bits(self) -> &'static str {
        match self { Self::X86 | Self::Arm32 => "32", Self::X86_64 | Self::Arm64 => "64" }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct VersionJson {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(rename = "inheritsFrom", default)]
    pub inherits_from: Option<String>,
    #[serde(rename = "mainClass", default)]
    pub main_class: Option<String>,
    #[serde(rename = "minecraftArguments", default)]
    pub minecraft_arguments: Option<String>,
    #[serde(default)]
    pub arguments: Option<VersionArguments>,
    #[serde(rename = "assetIndex", default)]
    pub asset_index: Option<AssetIndexRef>,
    #[serde(rename = "type", default)]
    pub version_type: Option<String>,
    #[serde(default)]
    pub libraries: Vec<VersionLibrary>,
    #[serde(rename = "javaVersion", default)]
    pub java_version: Option<JavaVersion>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct VersionArguments {
    #[serde(default)]
    pub game: Vec<Value>,
    #[serde(default)]
    pub jvm: Vec<Value>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct AssetIndexRef {
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct JavaVersion {
    pub component: String,
    #[serde(rename = "majorVersion", default)]
    pub major_version: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct VersionLibrary {
    pub name: String,
    #[serde(default)]
    pub url: Option<String>,
    /// Fabric puts the checksum and size here instead of under `downloads`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(default)]
    pub downloads: Option<LibraryDownloads>,
    #[serde(default)]
    pub natives: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub rules: Option<Vec<LibraryRule>>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LibraryDownloads {
    #[serde(default)]
    pub artifact: Option<Artifact>,
    #[serde(default)]
    pub classifiers: std::collections::HashMap<String, Artifact>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Artifact {
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LibraryRule {
    pub action: String,
    #[serde(default)]
    pub os: Option<RuleOs>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct RuleOs {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub arch: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Library {
    pub name: String,
    pub path: String,
    pub url: String,
    pub sha1: String,
    pub size: u64,
    pub native: bool,
}

pub fn resolve_libraries(version: &VersionJson, os: Os, arch: Arch) -> Vec<Library> {
    let mut resolved = Vec::new();
    let mut seen_paths = HashSet::new();
    for library in &version.libraries {
        if !library_is_allowed(library.rules.as_deref(), os, arch) { continue; }
        let repository = library.url.as_deref().unwrap_or("https://libraries.minecraft.net/");
        let repository = format!("{}/", repository.trim_end_matches('/'));
        if let Some(downloads) = &library.downloads {
            if let Some(artifact) = &downloads.artifact {
                push_artifact(&mut resolved, &mut seen_paths, &library.name, artifact, &repository, false);
            }
            if let Some(template) = library.natives.as_ref().and_then(|n| n.get(os.mojang_name())) {
                let classifier = template.replace(concat!("$", "{arch}"), arch.classifier_bits());
                if let Some(artifact) = downloads.classifiers.get(&classifier) {
                    let name = format!("{}:{}", library.name, classifier);
                    push_artifact(&mut resolved, &mut seen_paths, &name, artifact, &repository, true);
                }
            }
        } else if library.natives.is_none() {
            // Maven-style entry (Fabric): only a coordinate and a repository.
            let artifact = Artifact {
                path: None,
                url: String::new(),
                sha1: library.sha1.clone(),
                size: library.size,
            };
            push_artifact(&mut resolved, &mut seen_paths, &library.name, &artifact, &repository, false);
        }
    }
    resolved
}

fn library_is_allowed(rules: Option<&[LibraryRule]>, os: Os, arch: Arch) -> bool {
    let Some(rules) = rules else { return true; };
    let mut allowed = false;
    for rule in rules {
        let matches = rule.os.as_ref().is_none_or(|rule_os| {
            rule_os.name.as_deref().is_none_or(|name| name == os.mojang_name())
                && rule_os.arch.as_deref().is_none_or(|name| name == arch.mojang_name())
        });
        if matches {
            match rule.action.as_str() {
                "allow" => allowed = true,
                "disallow" => allowed = false,
                _ => {}
            }
        }
    }
    allowed
}

fn push_artifact(output: &mut Vec<Library>, seen_paths: &mut HashSet<String>, name: &str, artifact: &Artifact, repository: &str, native: bool) {
    let path = artifact.path.clone().or_else(|| maven_path(name)).unwrap_or_default();
    if path.is_empty() || !seen_paths.insert(path.clone()) { return; }
    let url = if artifact.url.is_empty() { format!("{}{}", repository, path) } else { artifact.url.clone() };
    output.push(Library {
        name: name.to_owned(), path, url,
        sha1: artifact.sha1.clone().unwrap_or_default(),
        size: artifact.size.unwrap_or_default(), native,
    });
}

fn maven_path(coordinate: &str) -> Option<String> {
    let coordinate = coordinate.split('@').next().unwrap_or(coordinate);
    let mut parts = coordinate.split(':');
    let group = parts.next()?;
    let artifact = parts.next()?;
    let version = parts.next()?;
    let classifier = parts.next();
    if parts.next().is_some() || group.is_empty() || artifact.is_empty() || version.is_empty() { return None; }
    let group_path = group.replace('.', "/");
    let file = match classifier {
        Some(value) if !value.is_empty() => format!("{artifact}-{version}-{value}.jar"),
        _ => format!("{artifact}-{version}.jar"),
    };
    Some(format!("{group_path}/{artifact}/{version}/{file}"))
}

#[cfg(test)]
mod unit_tests {
    use super::{maven_path, Arch, Os};
    #[test]
    fn maven_coordinate_becomes_repository_path() {
        assert_eq!(maven_path("org.lwjgl:lwjgl:3.3.3:natives-windows").as_deref(),
            Some("org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar"));
    }
    #[test]
    fn fabric_maven_entries_are_resolved() {
        let version: super::VersionJson = serde_json::from_value(serde_json::json!({
            "libraries": [{"name":"net.fabricmc:intermediary:1.21.4","url":"https://maven.fabricmc.net/"}]
        })).unwrap();
        let libraries = super::resolve_libraries(&version, Os::Windows, Arch::X86_64);
        assert_eq!(libraries.len(), 1);
        assert_eq!(libraries[0].url, "https://maven.fabricmc.net/net/fabricmc/intermediary/1.21.4/intermediary-1.21.4.jar");
    }
    #[test]
    fn macos_uses_mojang_os_name() { assert_eq!(Os::MacOs.mojang_name(), "osx"); }
    #[test]
    fn architecture_classifier_bits_are_stable() {
        assert_eq!(Arch::X86_64.classifier_bits(), "64");
        assert_eq!(Arch::Arm32.classifier_bits(), "32");
    }
}
