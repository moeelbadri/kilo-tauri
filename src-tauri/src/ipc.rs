use crate::error::Result;
use crate::local::LocalWorkspaceManager;
use crate::providers::ProviderManager;
use crate::remote::RemoteConnectionManager;
use crate::types::{
    ProviderConfig, RemoteServerConfig, WorkspaceId, WorkspaceInfo, WorkspaceStatus,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::State;
use tracing::info;

/// Application state shared across all Tauri commands
pub struct AppState {
    pub local_manager: Arc<LocalWorkspaceManager>,
    pub remote_manager: Arc<RemoteConnectionManager>,
    pub provider_manager: Arc<ProviderManager>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            local_manager: Arc::new(LocalWorkspaceManager::new()),
            remote_manager: Arc::new(RemoteConnectionManager::new()),
            provider_manager: Arc::new(ProviderManager::new()),
        }
    }
}

#[allow(dead_code)]
/// Helper function to format WorkspaceStatus for the frontend
fn format_workspace_status(status: &WorkspaceStatus) -> String {
    match status {
        WorkspaceStatus::Starting => "starting".to_string(),
        WorkspaceStatus::Ready => "ready".to_string(),
        WorkspaceStatus::Error { message } => format!("error: {}", message),
        WorkspaceStatus::Closed => "closed".to_string(),
    }
}

// ============================================================================
// Local Workspace Commands
// ============================================================================

#[derive(Debug, Serialize, Deserialize)]
pub struct OpenLocalWorkspaceRequest {
    pub path: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OpenLocalWorkspaceResponse {
    pub workspace_id: String,
    pub port: u16,
}

#[tauri::command]
pub async fn open_local_workspace(
    request: OpenLocalWorkspaceRequest,
    state: State<'_, AppState>,
) -> Result<OpenLocalWorkspaceResponse> {
    info!("IPC: open_local_workspace - {}", request.path);

    let (workspace_id, config) = state.local_manager.open_workspace(request.path).await?;

    Ok(OpenLocalWorkspaceResponse {
        workspace_id: workspace_id.0,
        port: config.port,
    })
}

#[tauri::command]
pub async fn close_workspace(
    workspace_id: String,
    state: State<'_, AppState>,
) -> Result<()> {
    info!("IPC: close_workspace - {}", workspace_id);

    let id = WorkspaceId::from_string(workspace_id);
    state.local_manager.close_workspace(&id).await?;

    Ok(())
}

#[tauri::command]
pub async fn list_workspaces(state: State<'_, AppState>) -> Result<Vec<WorkspaceInfo>> {
    let workspaces = state.local_manager.list_workspaces().await;

    let result = workspaces
        .into_iter()
        .map(|(id, config, status)| WorkspaceInfo {
            id,
            path: config.path,
            connection: crate::types::ConnectionType::Local,
            status,
        })
        .collect();

    Ok(result)
}

// ============================================================================
// Remote Server Commands
// ============================================================================

#[tauri::command]
pub async fn connect_remote_server(
    config: RemoteServerConfig,
    state: State<'_, AppState>,
) -> Result<()> {
    info!("IPC: connect_remote_server - {}", config.hostname);

    state.remote_manager.connect(config).await?;

    Ok(())
}

#[tauri::command]
pub async fn disconnect_remote_server(
    server_id: String,
    state: State<'_, AppState>,
) -> Result<()> {
    info!("IPC: disconnect_remote_server - {}", server_id);

    state.remote_manager.disconnect(&server_id).await?;

    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OpenRemoteWorkspaceRequest {
    pub server_id: String,
    pub path: String,
}

#[tauri::command]
pub async fn open_remote_workspace(
    request: OpenRemoteWorkspaceRequest,
    state: State<'_, AppState>,
) -> Result<OpenLocalWorkspaceResponse> {
    info!(
        "IPC: open_remote_workspace - {} on {}",
        request.path, request.server_id
    );

    let (workspace_id, info) = state
        .remote_manager
        .open_workspace(&request.server_id, request.path)
        .await?;

    Ok(OpenLocalWorkspaceResponse {
        workspace_id: workspace_id.0,
        port: info.port,
    })
}

#[tauri::command]
pub async fn close_remote_workspace(
    server_id: String,
    workspace_id: String,
    state: State<'_, AppState>,
) -> Result<()> {
    info!(
        "IPC: close_remote_workspace - {} on {}",
        workspace_id, server_id
    );

    let id = WorkspaceId::from_string(workspace_id);
    state.remote_manager.close_workspace(&server_id, &id).await?;

    Ok(())
}

// ============================================================================
// Provider Configuration Commands
// ============================================================================

#[tauri::command]
pub async fn save_provider(
    config: ProviderConfig,
    state: State<'_, AppState>,
) -> Result<()> {
    info!("IPC: save_provider - {}", config.name);

    state.provider_manager.save_provider(config).await?;

    Ok(())
}

#[tauri::command]
pub async fn get_provider(
    provider_id: String,
    state: State<'_, AppState>,
) -> Result<ProviderConfig> {
    state.provider_manager.get_provider(&provider_id).await
}

#[tauri::command]
pub async fn list_providers(state: State<'_, AppState>) -> Result<Vec<ProviderConfig>> {
    Ok(state.provider_manager.list_providers().await)
}

#[tauri::command]
pub async fn delete_provider(
    provider_id: String,
    state: State<'_, AppState>,
) -> Result<()> {
    info!("IPC: delete_provider - {}", provider_id);

    state.provider_manager.delete_provider(&provider_id).await?;

    Ok(())
}

#[tauri::command]
pub async fn import_providers_from_local_kilo(
    state: State<'_, AppState>,
) -> Result<Vec<ProviderConfig>> {
    info!("IPC: import_providers_from_local_kilo");

    state.provider_manager.import_from_local_kilo().await
}

// ============================================================================
// Provider Commands
// ============================================================================
