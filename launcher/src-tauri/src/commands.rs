//! Thin wrappers that expose `cinder-core` to the web view.
use cinder_core::{Account, Instance, InstanceStore, Loader, ModEntry, LaunchAccount, LaunchContext};
use tauri::{AppHandle, Manager};

/// Releases from Mojang's manifest, newest first.
#[tauri::command]
pub async fn list_versions() -> Result<Vec<String>, String> {
    let manifest = cinder_core::fetch_manifest(cinder_core::manifest::MOJANG_MANIFEST_URL)
        .await.map_err(|e| e.to_string())?;
    Ok(manifest.versions.into_iter()
        .filter(|version| version.version_type == "release")
        .map(|version| version.id)
        .collect())
}

fn store(app: &AppHandle) -> Result<InstanceStore, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(InstanceStore::new(dir.join("instances")))
}

#[tauri::command]
pub fn list_instances(app: AppHandle) -> Result<Vec<Instance>, String> {
    store(&app)?.list().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_instance(app: AppHandle, name: String, version: String) -> Result<Instance, String> {
    store(&app)?
        .create(&name, &version)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_fabric_instance(app: AppHandle, name: String, version: String) -> Result<Instance, String> {
    let loader_version = cinder_core::latest_stable_loader_version(&version)
        .await.map_err(|e| format!("Fabric isn't available for {version}: {e}"))?;
    store(&app)?.create_with_loader(
        &name,
        &version,
        Loader::Fabric { version: loader_version },
    ).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn rename_instance(app: AppHandle, id: String, name: String) -> Result<Instance, String> {
    store(&app)?.rename(&id, &name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn duplicate_instance(app: AppHandle, id: String, name: String) -> Result<Instance, String> {
    store(&app)?.duplicate(&id, &name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_instance(app: AppHandle, id: String) -> Result<(), String> {
    store(&app)?.delete(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn offline_account(name: String) -> Result<Account, String> {
    cinder_core::offline_account(&name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_instance_mods(app: AppHandle, instance_id: String) -> Result<Vec<ModEntry>, String> {
    let store = store(&app)?;
    cinder_core::list_mods(store.root(), &instance_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_instance_mod_enabled(
    app: AppHandle,
    instance_id: String,
    file_name: String,
    enabled: bool,
) -> Result<(), String> {
    let store = store(&app)?;
    cinder_core::set_mod_enabled(store.root(), &instance_id, &file_name, enabled)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_instance_mod(app: AppHandle, instance_id: String, file_name: String) -> Result<(), String> {
    let store = store(&app)?;
    cinder_core::remove_mod(store.root(), &instance_id, &file_name).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn search_modrinth_mods(query: String, minecraft_version: String) -> Result<Vec<cinder_core::ModrinthHit>, String> {
    cinder_core::search_modrinth(&query, &minecraft_version).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn install_modrinth_mod(
    app: AppHandle,
    instance_id: String,
    project_id: String,
    minecraft_version: String,
) -> Result<String, String> {
    let store = store(&app)?;
    let instance = store.list().map_err(|e| e.to_string())?
        .into_iter().find(|item| item.id == instance_id)
        .ok_or_else(|| "Instance was not found".to_owned())?;
    if !matches!(instance.loader, Loader::Fabric { .. }) {
        return Err("This instance uses Vanilla. Create a Fabric instance to install Fabric mods.".to_owned());
    }
    cinder_core::install_modrinth_project(store.root(), &instance_id, &project_id, &minecraft_version)
        .await.map_err(|e| e.to_string())
}

fn settings_path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("settings.json"))
}

#[tauri::command]
pub fn get_launcher_settings(app: AppHandle) -> Result<cinder_core::LauncherSettings, String> {
    cinder_core::load_settings(&settings_path(&app)?).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_launcher_settings(app: AppHandle, settings: cinder_core::LauncherSettings) -> Result<(), String> {
    cinder_core::save_settings(&settings_path(&app)?, &settings).map_err(|e| e.to_string())
}


#[tauri::command]
pub async fn install_instance(app: AppHandle, instance_id: String) -> Result<(), String> {
    let store = store(&app)?;
    let instance = store.list().map_err(|e| e.to_string())?
        .into_iter().find(|item| item.id == instance_id)
        .ok_or_else(|| "Instance was not found".to_owned())?;
    cinder_core::install_instance(store.root(), &instance, |_| {})
        .await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn launch_instance(
    app: AppHandle,
    instance_id: String,
    username: String,
) -> Result<u32, String> {
    let store = store(&app)?;
    let instance = store.list().map_err(|e| e.to_string())?
        .into_iter().find(|item| item.id == instance_id)
        .ok_or_else(|| "Instance was not found".to_owned())?;
    // Launch is the single entry point: make sure all Mojang/Fabric files
    // are present before constructing the Java command.
    let version_path = instance.dir.join("version.json");
    let client_jar = instance.dir.join("versions").join(&instance.mc_version)
        .join(format!("{}.jar", instance.mc_version));
    // Also repair installs that are missing a library, such as older Fabric ones.
    let libraries = store.root().join("shared").join("libraries");
    let complete = std::fs::read(&version_path).ok()
        .and_then(|bytes| serde_json::from_slice::<cinder_core::VersionJson>(&bytes).ok())
        .is_some_and(|version| cinder_core::resolve_libraries(&version, cinder_core::Os::Windows, cinder_core::Arch::X86_64)
            .iter().all(|library| libraries.join(&library.path).is_file()));
    if !complete || !client_jar.is_file() {
        cinder_core::install_instance(store.root(), &instance, |_| {})
            .await
            .map_err(|e| format!("Minecraft installation failed: {e}"))?;
    }
    let version: cinder_core::VersionJson = serde_json::from_slice(
        &std::fs::read(&version_path).map_err(|e| format!("Could not read installed Minecraft metadata: {e}"))?
    ).map_err(|e| format!("Installed version metadata is invalid: {e}"))?;
    if !client_jar.is_file() {
        return Err("Minecraft client JAR is missing after installation.".to_owned());
    }
    let settings = cinder_core::load_settings(&settings_path(&app)?).map_err(|e| e.to_string())?;
    let java = if let Some(path) = settings.java_path {
        let path = std::path::PathBuf::from(path);
        if !path.is_file() { return Err("The Java executable in Settings does not exist.".to_owned()); }
        path
    } else {
        let component = version.java_version.as_ref()
            .map(|java| java.component.as_str())
            .unwrap_or("java-runtime-delta");
        let runtimes = app.path().app_data_dir().map_err(|e| e.to_string())?.join("runtimes");
        cinder_core::ensure_java(component, &runtimes, |_| {}).await.map_err(|e| e.to_string())?
    };
    let account = cinder_core::offline_account(&username).map_err(|e| e.to_string())?;
    let root = store.root();
    let context = LaunchContext {
        java,
        game_dir: instance.dir.clone(),
        assets_dir: root.join("shared").join("assets"),
        libraries_dir: root.join("shared").join("libraries"),
        natives_dir: instance.dir.join("natives"),
        account: LaunchAccount::offline(account.name, account.uuid),
        memory_mb: settings.memory_mb,
    };
    let mut command = cinder_core::build_command(&version, &context);
    command.current_dir(&instance.dir);

    // Keep Java's startup diagnostics: javaw normally hides the console, which
    // made immediate JVM exits look like a successful launch in the UI.
    let log_path = app.path().app_data_dir().map_err(|e| e.to_string())?.join("latest-launch.log");
    let log = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&log_path)
        .map_err(|e| format!("Could not create Minecraft launch log: {e}"))?;
    let error_log = log.try_clone().map_err(|e| e.to_string())?;
    command.stdout(std::process::Stdio::from(log));
    command.stderr(std::process::Stdio::from(error_log));

    let mut child = command.spawn().map_err(|e| format!("Could not start Minecraft: {e}"))?;
    let pid = child.id();
    std::thread::sleep(std::time::Duration::from_millis(1200));
    if let Some(status) = child.try_wait().map_err(|e| format!("Could not check Minecraft startup: {e}"))? {
        let details = std::fs::read_to_string(&log_path).unwrap_or_default();
        let tail = details.lines().rev().take(18).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
        return Err(format!(
            "Minecraft exited during startup ({status}). Launch log: {}\n{}",
            log_path.display(),
            if tail.is_empty() { "No Java output was captured.".to_owned() } else { tail }
        ));
    }
    // Dropping Child detaches the still-running game process on Windows.
    Ok(pid)
}


#[tauri::command]
pub fn list_installed_instances(app: AppHandle) -> Result<Vec<String>, String> {
    let store = store(&app)?;
    let instances = store.list().map_err(|e| e.to_string())?;
    Ok(instances.into_iter().filter(|instance| {
        let version = instance.dir.join("version.json");
        let client = instance.dir.join("versions").join(&instance.mc_version)
            .join(format!("{}.jar", instance.mc_version));
        version.is_file() && client.is_file()
    }).map(|instance| instance.id).collect())
}

#[tauri::command]
pub fn save_player_skin(app: AppHandle, png_base64: String) -> Result<String, String> {
    use base64::Engine;
    if png_base64.len() > 2_000_000 { return Err("Skin image is too large (maximum 1.5 MB).".to_owned()); }
    let bytes = base64::engine::general_purpose::STANDARD.decode(png_base64)
        .map_err(|_| "Skin image data is invalid.".to_owned())?;
    if bytes.len() < 8 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
        return Err("Choose a valid PNG skin file.".to_owned());
    }
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?.join("player-skin.png");
    std::fs::write(&path, bytes).map_err(|e| format!("Could not save skin: {e}"))?;
    Ok(path.to_string_lossy().into_owned())
}
