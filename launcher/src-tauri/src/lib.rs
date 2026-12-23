mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::list_instances,
            commands::create_instance,
            commands::create_fabric_instance,
            commands::rename_instance,
            commands::duplicate_instance,
            commands::delete_instance,
            commands::get_launcher_settings,
            commands::save_launcher_settings,
            commands::search_modrinth_mods,
            commands::install_modrinth_mod,
            commands::list_instance_mods,
            commands::set_instance_mod_enabled,
            commands::remove_instance_mod,
            commands::list_installed_instances,
            commands::install_instance,
            commands::launch_instance,
            commands::save_player_skin,
            commands::list_versions,
            commands::offline_account
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
