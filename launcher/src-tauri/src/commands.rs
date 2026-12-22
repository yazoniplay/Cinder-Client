//! Thin wrappers that expose `cinder-core` to the web view.
use cinder_core::{Account, Instance, InstanceStore};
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
