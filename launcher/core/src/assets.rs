//! Minecraft asset index parsing and object download planning.

use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
};

use serde::Deserialize;

use crate::download::DownloadItem;

/// Mojang's asset index. Logical asset names map to content-addressed objects.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct AssetIndex {
    pub objects: BTreeMap<String, AssetObject>,
}

/// One object referenced by an asset index.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct AssetObject {
    pub hash: String,
    pub size: u64,
}

/// Produces verified downloads for each unique object in the asset index.
///
/// Files are stored under <assets_dir>/objects/<first-two-hash-chars>/<hash>,
/// matching the standard Minecraft assets directory layout. Invalid hashes
/// are ignored rather than being used to construct arbitrary paths or URLs.
pub fn asset_items(index: &AssetIndex, assets_dir: &Path) -> Vec<DownloadItem> {
    let mut items = Vec::new();
    let mut seen_hashes = HashSet::new();

    for object in index.objects.values() {
        let hash = object.hash.to_ascii_lowercase();
        if !is_sha1(&hash) || !seen_hashes.insert(hash.clone()) {
            continue;
        }

        let prefix = &hash[..2];
        items.push(DownloadItem {
            url: format!("https://resources.download.minecraft.net/{prefix}/{hash}"),
            dest: assets_dir.join("objects").join(prefix).join(&hash),
            sha1: hash,
            size: object.size,
        });
    }

    items
}

fn is_sha1(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::{asset_items, AssetIndex};
    use std::path::Path;

    #[test]
    fn asset_object_path_uses_first_two_hash_chars() {
        let index: AssetIndex = serde_json::from_str(
            r#"{"objects":{"minecraft/sounds/ui.click":{"hash":"0123456789abcdef0123456789abcdef01234567","size":123}}}"#,
        )
        .expect("asset index fixture should parse");

        let items = asset_items(&index, Path::new("game/assets"));
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0].dest,
            Path::new("game/assets/objects/01/0123456789abcdef0123456789abcdef01234567")
        );
        assert_eq!(
            items[0].url,
            "https://resources.download.minecraft.net/01/0123456789abcdef0123456789abcdef01234567"
        );
        assert_eq!(items[0].size, 123);
        assert_eq!(items[0].sha1, "0123456789abcdef0123456789abcdef01234567");
    }

    #[test]
    fn duplicate_object_hashes_are_downloaded_once() {
        let index: AssetIndex = serde_json::from_str(
            r#"{"objects":{"one":{"hash":"0123456789abcdef0123456789abcdef01234567","size":10},"two":{"hash":"0123456789abcdef0123456789abcdef01234567","size":10}}}"#,
        )
        .unwrap();

        assert_eq!(asset_items(&index, Path::new("assets")).len(), 1);
    }

    #[test]
    fn invalid_hashes_are_not_used_as_paths() {
        let index: AssetIndex = serde_json::from_str(
            r#"{"objects":{"bad":{"hash":"../../outside","size":10}}}"#,
        )
        .unwrap();

        assert!(asset_items(&index, Path::new("assets")).is_empty());
    }
}
