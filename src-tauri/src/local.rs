use crate::error::{KiloError, Result};
use crate::types::{LocalWorkspaceConfig, WorkspaceId, WorkspaceStatus};
use rand::Rng;
use std::collections::HashMap;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command as TokioCommand;
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

/// Manages local kilo serve processes
pub struct LocalWorkspaceManager {
    workspaces: Arc<RwLock<HashMap<WorkspaceId, LocalWorkspace>>>,
}

struct LocalWorkspace {
    id: WorkspaceId,
    config: LocalWorkspaceConfig,
    #[allow(dead_code)]
    process: tokio::process::Child,
    status: WorkspaceStatus,
}

impl LocalWorkspaceManager {
    pub fn new() -> Self {
        Self {
            workspaces: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Open a local workspace by spawning kilo serve
    pub async fn open_workspace(&self, path: String) -> Result<(WorkspaceId, LocalWorkspaceConfig)> {
        info!("Opening local workspace at: {}", path);

        // Check if workspace already exists for this path
        {
            let workspaces = self.workspaces.read().await;
            if workspaces.values().any(|w| w.config.path == path) {
                return Err(KiloError::WorkspaceAlreadyExists(path));
            }
        }

        // Generate random password for Basic Auth
        let password = generate_password();
        
        // Spawn kilo serve with random port
        let mut child = TokioCommand::new("kilo")
            .args(&["serve", "--port", "0"])
            .current_dir(&path)
            .env("KILO_SERVER_PASSWORD", &password)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| KiloError::ProcessSpawnError(e.to_string()))?;

        // Parse stdout to extract the assigned port
        let stdout = child.stdout.take().ok_or_else(|| {
            KiloError::ProcessSpawnError("Failed to capture stdout".to_string())
        })?;

        let mut reader = BufReader::new(stdout).lines();
        let mut port: Option<u16> = None;

        // Read output line by line to find the port
        while let Some(line) = reader.next_line().await? {
            debug!("kilo serve output: {}", line);
            
            // Look for port in output (e.g., "Server listening on http://127.0.0.1:12345")
            if let Some(extracted_port) = extract_port_from_line(&line) {
                port = Some(extracted_port);
                info!("Detected port: {}", extracted_port);
                break;
            }
        }

        let port = port.ok_or_else(|| {
            KiloError::OutputParseError("Failed to extract port from kilo serve output".to_string())
        })?;

        let workspace_id = WorkspaceId::new();
        let config = LocalWorkspaceConfig {
            path: path.clone(),
            port,
            password: password.clone(),
        };

        let workspace = LocalWorkspace {
            id: workspace_id.clone(),
            config: config.clone(),
            process: child,
            status: WorkspaceStatus::Ready,
        };

        // Store workspace
        {
            let mut workspaces = self.workspaces.write().await;
            workspaces.insert(workspace_id.clone(), workspace);
        }

        info!("Local workspace opened: {} on port {}", workspace_id, port);
        Ok((workspace_id, config))
    }

    /// Close a workspace and terminate the kilo serve process
    pub async fn close_workspace(&self, workspace_id: &WorkspaceId) -> Result<()> {
        info!("Closing local workspace: {}", workspace_id);

        let mut workspaces = self.workspaces.write().await;
        
        if let Some(mut workspace) = workspaces.remove(workspace_id) {
            // Attempt graceful shutdown (SIGTERM)
            if let Err(e) = workspace.process.kill().await {
                warn!("Failed to kill kilo serve process: {}", e);
            }

            info!("Local workspace closed: {}", workspace_id);
            Ok(())
        } else {
            Err(KiloError::WorkspaceNotFound(workspace_id.to_string()))
        }
    }

    /// Get workspace configuration
    pub async fn get_workspace(&self, workspace_id: &WorkspaceId) -> Result<LocalWorkspaceConfig> {
        let workspaces = self.workspaces.read().await;
        workspaces
            .get(workspace_id)
            .map(|w| w.config.clone())
            .ok_or_else(|| KiloError::WorkspaceNotFound(workspace_id.to_string()))
    }

    /// List all active local workspaces
    pub async fn list_workspaces(&self) -> Vec<(WorkspaceId, LocalWorkspaceConfig, WorkspaceStatus)> {
        let workspaces = self.workspaces.read().await;
        workspaces
            .values()
            .map(|w| (w.id.clone(), w.config.clone(), w.status.clone()))
            .collect()
    }
}

impl Drop for LocalWorkspaceManager {
    fn drop(&mut self) {
        // Note: In async drop is not supported, so cleanup should be done explicitly
        // via close_workspace or a shutdown method
    }
}

/// Generate a cryptographically secure random password
fn generate_password() -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    const PASSWORD_LEN: usize = 32;
    
    let mut rng = rand::thread_rng();
    (0..PASSWORD_LEN)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

/// Extract port number from kilo serve output line
fn extract_port_from_line(line: &str) -> Option<u16> {
    // Look for patterns like "http://127.0.0.1:12345" or "localhost:12345"
    if let Some(start) = line.find("http://") {
        let substr = &line[start..];
        if let Some(colon) = substr.rfind(':') {
            let port_str = &substr[colon + 1..];
            // Extract digits until non-digit
            let port_str: String = port_str.chars().take_while(|c| c.is_ascii_digit()).collect();
            return port_str.parse::<u16>().ok();
        }
    }
    
    // Alternative pattern: "port 12345" or "PORT: 12345"
    if line.to_lowercase().contains("port") {
        for word in line.split_whitespace() {
            if let Ok(port) = word.trim_matches(|c: char| !c.is_ascii_digit()).parse::<u16>() {
                if port > 1024 { // Valid user port range
                    return Some(port);
                }
            }
        }
    }
    
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_port() {
        assert_eq!(
            extract_port_from_line("Server listening on http://127.0.0.1:45678"),
            Some(45678)
        );
        assert_eq!(
            extract_port_from_line("Listening on port 12345"),
            Some(12345)
        );
        assert_eq!(extract_port_from_line("No port here"), None);
    }

    #[test]
    fn test_generate_password() {
        let pwd = generate_password();
        assert_eq!(pwd.len(), 32);
        assert!(pwd.chars().all(|c| c.is_alphanumeric()));
    }
}
