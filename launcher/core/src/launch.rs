//! Construction of the Minecraft Java process command line.
use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

use crate::version::{resolve_libraries, Arch, Os, VersionJson};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchAccount {
    pub name: String,
    pub uuid: String,
    /// Offline accounts deliberately use the zero access token.
    pub access_token: String,
    pub user_type: String,
}

impl LaunchAccount {
    pub fn offline(name: impl Into<String>, uuid: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            uuid: uuid.into(),
            access_token: "0".to_owned(),
            user_type: "legacy".to_owned(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct LaunchContext {
    pub java: PathBuf,
    pub game_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub libraries_dir: PathBuf,
    pub natives_dir: PathBuf,
    pub account: LaunchAccount,
    pub memory_mb: u32,
}

impl LaunchContext {
    fn placeholder_values(&self, version: &VersionJson, classpath: &str) -> Vec<(&'static str, String)> {
        let version_id = version.id.as_deref().unwrap_or("unknown");
        let asset_index = version.asset_index.as_ref().map(|index| index.id.as_str())
            .or(version.inherits_from.as_deref()).unwrap_or(version_id);
        let version_type = version.version_type.as_deref().unwrap_or("release");
        vec![
            ("auth_player_name", self.account.name.clone()),
            ("version_name", version_id.to_owned()),
            ("game_directory", self.game_dir.to_string_lossy().into_owned()),
            ("assets_root", self.assets_dir.to_string_lossy().into_owned()),
            ("assets_index_name", asset_index.to_owned()),
            ("auth_uuid", self.account.uuid.clone()),
            ("auth_access_token", self.account.access_token.clone()),
            ("user_type", self.account.user_type.clone()),
            ("clientid", String::new()),
            ("auth_xuid", String::new()),
            ("auth_session", self.account.access_token.clone()),
            ("user_properties", "{}".to_owned()),
            ("quickPlayPath", String::new()),
            ("quickPlaySingleplayer", String::new()),
            ("quickPlayMultiplayer", String::new()),
            ("quickPlayRealms", String::new()),
            ("version_type", version_type.to_owned()),
            ("natives_directory", self.natives_dir.to_string_lossy().into_owned()),
            ("library_directory", self.libraries_dir.to_string_lossy().into_owned()),
            ("classpath", classpath.to_owned()),
            ("classpath_separator", ";".to_owned()),
            ("launcher_name", "Cinder".to_owned()),
            ("launcher_version", env!("CARGO_PKG_VERSION").to_owned()),
            ("resolution_width", "1280".to_owned()),
            ("resolution_height", "720".to_owned()),
        ]
    }
}

/// Build a Windows Minecraft launch command. Conditional metadata arguments are
/// evaluated for the launcher's supported Windows x86_64 target.
pub fn build_command(version: &VersionJson, ctx: &LaunchContext) -> Command {
    let mut command = Command::new(&ctx.java);
    let classpath = build_classpath(version, ctx);
    let placeholders = ctx.placeholder_values(version, &classpath);

    let mut jvm_args = Vec::new();
    if let Some(arguments) = &version.arguments {
        for argument in &arguments.jvm {
            append_argument(argument, &mut jvm_args);
        }
    }
    let classpath_placeholder = ["$", "{", "classpath", "}"].concat();
    let mut skip_classpath_value = false;
    for argument in jvm_args {
        if skip_classpath_value {
            skip_classpath_value = false;
            continue;
        }
        if matches!(argument.as_str(), "-cp" | "-classpath" | "--class-path") {
            skip_classpath_value = true;
            continue;
        }
        if argument.contains(&classpath_placeholder) || argument.starts_with("-Djava.library.path=") {
            continue;
        }
        command.arg(substitute(&argument, &placeholders));
    }

    command.arg(format!("-Xmx{}M", ctx.memory_mb.max(512)));
    command.arg(format!("-Djava.library.path={}", ctx.natives_dir.display()));
    command.arg("-cp").arg(&classpath);
    if let Some(main_class) = &version.main_class {
        command.arg(main_class);
    }

    if let Some(arguments) = &version.arguments {
        let mut game_args = Vec::new();
        for argument in &arguments.game {
            append_argument(argument, &mut game_args);
        }
        for argument in game_args {
            command.arg(substitute(&argument, &placeholders));
        }
    } else if let Some(legacy) = &version.minecraft_arguments {
        for argument in legacy.split_whitespace() {
            command.arg(substitute(argument, &placeholders));
        }
    }

    command
}

fn build_classpath(version: &VersionJson, ctx: &LaunchContext) -> String {
    let mut paths = Vec::new();
    let mut seen = HashSet::new();
    for library in resolve_libraries(version, Os::Windows, Arch::X86_64) {
        if library.native {
            continue;
        }
        let path = ctx.libraries_dir.join(library.path);
        let value = path.to_string_lossy().into_owned();
        if seen.insert(value.clone()) {
            paths.push(value);
        }
    }

    let base_version = version.inherits_from.as_deref()
        .or(version.id.as_deref())
        .unwrap_or("unknown");
    let client_jar = ctx.game_dir.join("versions").join(base_version).join(format!("{base_version}.jar"));
    let client_path = client_jar.to_string_lossy().into_owned();
    if seen.insert(client_path.clone()) {
        paths.push(client_path);
    }
    paths.join(";")
}

fn append_argument(value: &Value, output: &mut Vec<String>) {
    match value {
        Value::String(argument) => output.push(argument.clone()),
        Value::Array(values) => {
            for value in values {
                append_argument(value, output);
            }
        }
        Value::Object(object) => {
            if !rules_allow(object.get("rules")) {
                return;
            }
            if let Some(value) = object.get("value") {
                append_argument(value, output);
            }
        }
        _ => {}
    }
}

fn rules_allow(rules: Option<&Value>) -> bool {
    let Some(Value::Array(rules)) = rules else { return true; };
    let mut allowed = false;
    for rule in rules {
        let Some(object) = rule.as_object() else { continue; };
        // Feature rules (demo mode, quick play, custom resolution) apply only to
        // features the launcher turns on, and it turns on none.
        if object.contains_key("features") {
            continue;
        }
        let os = object.get("os").and_then(Value::as_object);
        let field = |key: &str| os.and_then(|os| os.get(key)).and_then(Value::as_str);
        let os_matches = field("name").is_none_or(|name| name == "windows")
            && field("arch").is_none_or(|arch| arch == "x86_64");
        if os_matches {
            match object.get("action").and_then(Value::as_str) {
                Some("allow") => allowed = true,
                Some("disallow") => allowed = false,
                _ => {}
            }
        }
    }
    allowed
}

fn substitute(argument: &str, values: &[(&str, String)]) -> String {
    let mut output = argument.to_owned();
    for (key, value) in values {
        output = output.replace(&format!("${{{}}}", key), value);
    }
    output
}


#[cfg(test)]
mod tests {
    use super::{build_command, LaunchAccount, LaunchContext};
    use crate::version::VersionJson;
    use std::path::PathBuf;

    fn fixture() -> VersionJson {
        serde_json::from_value(serde_json::json!({
            "id": "fabric-loader-0.16.10-1.21.4",
            "inheritsFrom": "1.21.4",
            "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
            "type": "release",
            "assetIndex": {"id": "test-assets"},
            "arguments": {
                "jvm": ["-Djava.library.path=${natives_directory}", "-cp", "${classpath}"],
                "game": [
                    "--username", "${auth_player_name}",
                    "--version", "${version_name}",
                    "--gameDir", "${game_directory}",
                    "--assetsDir", "${assets_root}",
                    "--assetIndex", "${assets_index_name}",
                    "--uuid", "${auth_uuid}",
                    "--accessToken", "${auth_access_token}",
                    "--userType", "${user_type}",
                    "--clientId", "${clientid}",
                    "--xuid", "${auth_xuid}",
                    "--versionType", "${version_type}",
                    "--launcher", "${launcher_name}",
                    "--launcherVersion", "${launcher_version}",
                    {"rules":[{"action":"allow","os":{"name":"windows"}}],"value":["--width","${resolution_width}"]},
                    {"rules":[{"action":"allow","os":{"name":"linux"}}],"value":"--linux-only"}
                ]
            },
            "libraries": [{
                "name":"org.lwjgl:lwjgl:3.3.3",
                "downloads":{"artifact":{"path":"org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar","url":"https://libraries.minecraft.net/org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar","sha1":"abc","size":1}}
            }]
        })).expect("valid test version")
    }

    fn context() -> LaunchContext {
        LaunchContext {
            java: PathBuf::from("C:/Java/bin/javaw.exe"),
            game_dir: PathBuf::from("C:/Cinder/instances/default"),
            assets_dir: PathBuf::from("C:/Cinder/assets"),
            libraries_dir: PathBuf::from("C:/Cinder/libraries"),
            natives_dir: PathBuf::from("C:/Cinder/natives"),
            account: LaunchAccount::offline("Player_1", "00000000-0000-3000-8000-000000000001"),
            memory_mb: 4096,
        }
    }

    fn args() -> Vec<String> {
        build_command(&fixture(), &context()).get_args()
            .map(|arg| arg.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn replaces_all_placeholders() {
        assert!(args().iter().all(|arg| !arg.contains("${")));
        let args = args();
        let asset_index = args.iter().position(|arg| arg == "--assetIndex").expect("asset index arg");
        assert_eq!(args[asset_index + 1], "test-assets");
        let version_type = args.iter().position(|arg| arg == "--versionType").expect("version type arg");
        assert_eq!(args[version_type + 1], "release");
    }

    #[test]
    fn includes_xmx_from_memory_setting() {
        assert!(args().iter().any(|arg| arg == "-Xmx4096M"));
    }

    #[test]
    fn classpath_lists_every_library_and_client_jar_once() {
        let args = args();
        let classpath = args.iter().find(|arg| arg.contains("lwjgl-3.3.3.jar")).expect("classpath");
        assert!(classpath.contains("1.21.4.jar"));
        assert_eq!(classpath.matches("lwjgl-3.3.3.jar").count(), 1);
        assert_eq!(classpath.matches("1.21.4.jar").count(), 1);
        assert_eq!(args.iter().filter(|arg| arg.as_str() == "-cp").count(), 1);
        assert_eq!(args.iter().filter(|arg| arg.starts_with("-Djava.library.path=")).count(), 1);
    }

    #[test]
    fn main_class_precedes_game_arguments() {
        let args = args();
        let main = args.iter().position(|arg| arg == "net.fabricmc.loader.impl.launch.knot.KnotClient").unwrap();
        let game = args.iter().position(|arg| arg == "--username").unwrap();
        assert!(main < game);
    }

    #[test]
    fn offline_account_uses_zero_access_token() {
        let args = args();
        let token_index = args.iter().position(|arg| arg == "--accessToken").expect("token arg");
        assert_eq!(args[token_index + 1], "0");
    }

    #[test]
    fn feature_gated_arguments_are_left_out() {
        let mut version = fixture();
        version.arguments.as_mut().unwrap().game.extend([
            serde_json::json!({"rules":[{"action":"allow","features":{"is_demo_user":true}}],"value":"--demo"}),
            serde_json::json!({"rules":[{"action":"allow","features":{"is_quick_play_multiplayer":true}}],"value":["--quickPlayMultiplayer","${quickPlayMultiplayer}"]}),
        ]);
        let args: Vec<String> = build_command(&version, &context()).get_args()
            .map(|arg| arg.to_string_lossy().into_owned()).collect();
        assert!(!args.iter().any(|arg| arg == "--demo" || arg.starts_with("--quickPlay")));
    }

    #[test]
    fn excludes_arguments_for_other_operating_systems() {
        assert!(!args().iter().any(|arg| arg == "--linux-only"));
    }
}
