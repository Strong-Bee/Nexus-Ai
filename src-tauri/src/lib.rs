// NEXUS AI Desktop - Tauri backend entry point.
//
// Sets up tracing, initializes the SQLite database and app state, registers
// command modules, and starts the window.

use tauri::Manager;
use std::path::PathBuf;

mod commands;
pub mod agents;
pub mod core;
pub mod database;
pub mod download;
pub mod inference;
pub mod llama_bootstrap;
pub mod mcp;
pub mod models;
pub mod monitoring;
pub mod providers;
pub mod security;
pub mod server;
mod startup;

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
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            let data_dir = resolve_data_dir(&app.handle())?;
            let state = tauri::async_runtime::block_on(AppState::init(data_dir))?;
            let startup_state = state.clone();
            app.manage(state);
            tracing::info!(target: "nexus_ai", "NEXUS AI Desktop backend initialized");
            // Auto-detect a model and start the local server (if enabled).
            tauri::async_runtime::spawn(async move {
                startup::auto_start_engine(startup_state.clone()).await;
                startup::maybe_start_http(startup_state.clone()).await;
                startup::maybe_connect_mcp(startup_state).await;
            });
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
            commands::messages::update_message,
            commands::messages::delete_message,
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
            commands::providers::test_provider_connection,
            commands::providers::create_provider,
            commands::providers::list_providers,
            commands::providers::get_provider,
            commands::providers::update_provider,
            commands::providers::delete_provider,
            commands::providers::set_default_provider,
            commands::providers::toggle_provider,
            commands::providers::has_provider_key,
            commands::providers::set_provider_key,
            commands::providers::test_saved_provider,
            commands::system::start_http_server,
            commands::system::stop_http_server,
            commands::system::http_server_status,
            commands::system::system_stats,
            commands::mcp::create_mcp_server,
            commands::mcp::list_mcp_servers,
            commands::mcp::get_mcp_server,
            commands::mcp::update_mcp_server,
            commands::mcp::toggle_mcp_server,
            commands::mcp::delete_mcp_server,
            commands::mcp::mcp_connect,
            commands::mcp::mcp_disconnect,
            commands::mcp::mcp_connection_info,
            commands::mcp::mcp_list_tools,
            commands::mcp::mcp_call_tool,
            commands::files::fs_allowed_roots,
            commands::files::fs_read,
            commands::files::fs_write,
            commands::files::fs_list,
            commands::agents::create_agent,
            commands::agents::list_agents,
            commands::agents::get_agent,
            commands::agents::update_agent,
            commands::agents::toggle_agent,
            commands::agents::delete_agent,
            commands::agents::set_agent_avatar,
            commands::agents::run_agent,
            commands::download::local_ai_zone_search,
            commands::download::huggingface_list_files,
            commands::download::start_model_download,
            commands::download::cancel_model_download,
            commands::models::scan_model_directories,
            commands::models::inspect_gguf_file,
            commands::models::import_model,
            commands::models::list_models,
            commands::models::delete_model,
            commands::models::load_model,
            commands::models::unload_model,
            commands::models::model_status,
            commands::models::default_models_directory,
            commands::models::ensure_llama_runtime,
            commands::inference::inference_server_start,
            commands::inference::inference_server_stop,
            commands::inference::inference_status,
            commands::inference::chat_send,
            commands::inference::chat_stop,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NEXUS AI Desktop");
}