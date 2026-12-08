mod error;
mod ipc;
mod local;
mod providers;
mod remote;
mod types;

use ipc::AppState;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Create application state
    let app_state = AppState::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(app_state)
          .setup(|_app| {
            tracing::info!("Kilo Tauri application starting...");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ipc::open_local_workspace,
            ipc::close_workspace,
            ipc::list_workspaces,
            ipc::connect_remote_server,
            ipc::disconnect_remote_server,
            ipc::open_remote_workspace,
            ipc::close_remote_workspace,
            ipc::save_provider,
            ipc::get_provider,
            ipc::list_providers,
            ipc::delete_provider,
            ipc::import_providers_from_local_kilo,
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
