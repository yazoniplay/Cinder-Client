//! Thin wrappers that expose `cinder-core` to the web view.
use cinder_core::{Account, Instance, InstanceStore, Loader, ModEntry};
use tauri::{AppHandle, Manager};

const MINECRAFT_VERSION: &str = "1.21.4";

fn store(app: &AppHandle) -> Result<InstanceStore, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(InstanceStore::new(dir.join("instances")))
}

#[tauri::command]
pub fn list_instances(app: AppHandle) -> Result<Vec<Instance>, String> {
    store(&app)?.list().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_instance(app: AppHandle, name: String) -> Result<Instance, String> {
    store(&app)?
        .create(&name, MINECRAFT_VERSION)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_fabric_instance(app: AppHandle, name: String) -> Result<Instance, String> {
    let loader_version = cinder_core::latest_stable_loader_version(MINECRAFT_VERSION)
        .await.map_err(|e| e.to_string())?;
    store(&app)?.create_with_loader(
        &name,
        MINECRAFT_VERSION,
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
