// NEXUS AI Desktop - Tauri backend entry point.
//
// Sets up tracing, initializes the SQLite database and app state, registers
// command modules, and starts the window.

use tauri::Manager;
use std::path::PathBuf;

mod commands;
pub mod core;
pub mod database;

use core::AppState;

fn init_tracing() {
    #[cfg(debug_assertions)]
    {
        use tracing_subscriber::EnvFilter;
        let _ = tracing_subscriber::fmt()
            .with_env_filter(
                EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| EnvFilter::new("nexus_ai=info,tauri=info")),
            )
            .with_target(false)
            .compact()
            .try_init();
    }
}

/// Resolve the application data directory (creates it when missing).
fn resolve_data_dir(app: &tauri::AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("cannot resolve app data dir: {e}"))?;
    Ok(dir)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_tracing();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(move |app| {
            let data_dir = resolve_data_dir(&app.handle())?;
            let state = tauri::async_runtime::block_on(AppState::init(data_dir))?;
            app.manage(state);
            tracing::info!(target: "nexus_ai", "NEXUS AI Desktop backend initialized");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_info,
            commands::app::health_check,
            commands::conversations::create_conversation,
            commands::conversations::list_conversations,
            commands::conversations::get_conversation,
            commands::conversations::update_conversation,
            commands::conversations::delete_conversation,
            commands::conversations::search_conversations,
            commands::messages::create_message,
            commands::messages::list_messages,
            commands::messages::clear_messages,
            commands::projects::create_project,
            commands::projects::list_projects,
            commands::projects::get_project,
            commands::projects::update_project,
            commands::projects::delete_project,
            commands::projects::attach_project_file,
            commands::projects::list_project_files,
            commands::projects::remove_project_file,
            commands::settings::get_settings,
            commands::settings::get_setting,
            commands::settings::set_setting,
            commands::settings::set_settings,
            commands::settings::delete_setting,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NEXUS AI Desktop");
}