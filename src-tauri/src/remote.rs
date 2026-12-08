use crate::error::{JsonRpcErrorObject, KiloError, Result};
use crate::types::{RemoteServerConfig, SshAuthMethod, WorkspaceId};
use serde::{Deserialize, Serialize};
use ssh2::Session;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};
use tracing::{debug, error, info};
/// JSON-RPC 2.0 request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub id: String,
    pub method: String,
    pub params: serde_json::Value,
}

impl JsonRpcRequest {
    pub fn new(id: String, method: String, params: serde_json::Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            method,
            params,
        }
    }
}

/// JSON-RPC 2.0 response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcErrorObject>,
}

/// JSON-RPC notification (server to client)
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcNotification {
    pub jsonrpc: String,
    pub method: String,
    pub params: serde_json::Value,
}

/// Remote workspace information returned from workspace.open
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteWorkspaceInfo {
    pub workspace_id: String,
    pub port: u16,
    pub password: String,
}

/// HTTP response from forwarded request
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: String,
}

/// Remote connection manager - handles SSH connections and JSON-RPC communication
pub struct RemoteConnectionManager {
    connections: Arc<RwLock<HashMap<String, RemoteConnection>>>,
}

struct RemoteConnection {
    #[allow(dead_code)]
    config: RemoteServerConfig,
    client: Arc<Mutex<JsonRpcClient>>,
}

/// JSON-RPC client over SSH
struct JsonRpcClient {
    session: Session,
    request_id: AtomicU64,
}

impl JsonRpcClient {
    /// Create a new SSH session and authenticate
    fn connect(config: &RemoteServerConfig) -> Result<Self> {
        let tcp = TcpStream::connect(format!("{}:{}", config.hostname, config.port))
            .map_err(|e| KiloError::SshError(format!("Failed to connect to {}:{}: {}", config.hostname, config.port, e)))?;

        let mut session = Session::new()
            .map_err(|e| KiloError::SshError(format!("Failed to create SSH session: {}", e)))?;

        session.set_tcp_stream(tcp);
        session.handshake()
            .map_err(|e| KiloError::SshError(format!("SSH handshake failed: {}", e)))?;

        // Authenticate based on the configured method
        match &config.auth {
            SshAuthMethod::Password => {
                // Try to get password from keyring
                let password = keyring::Entry::new("kilo-tauri", &format!("ssh:{}@{}", config.username, config.hostname))
                    .and_then(|entry| entry.get_password())
                    .map_err(|e| KiloError::SshAuthError(format!("Failed to retrieve password from keyring: {}", e)))?;

                session.userauth_password(&config.username, &password)
                    .map_err(|e| KiloError::SshAuthError(format!("Password authentication failed: {}", e)))?;
            }
            SshAuthMethod::Key { path } => {
                let key_path = Path::new(path);
                session.userauth_pubkey_file(&config.username, None, key_path, None)
                    .map_err(|e| KiloError::SshAuthError(format!("Key authentication failed: {}", e)))?;
            }
            SshAuthMethod::Agent => {
                session.userauth_agent(&config.username)
                    .map_err(|e| KiloError::SshAuthError(format!("Agent authentication failed: {}", e)))?;
            }
        }

        if !session.authenticated() {
            return Err(KiloError::SshAuthError("Authentication completed but session not authenticated".to_string()));
        }

        Ok(Self {
            session,
            request_id: AtomicU64::new(1),
        })
    }

    /// Generate a unique request ID
    fn next_id(&self) -> String {
        self.request_id.fetch_add(1, Ordering::SeqCst).to_string()
    }

    /// Send a JSON-RPC request and wait for response
    fn send_request(&mut self, method: &str, params: serde_json::Value) -> Result<JsonRpcResponse> {
        let request = JsonRpcRequest::new(self.next_id(), method.to_string(), params);
        
        // Spawn remote kilo client if not already running
        // For now, we'll execute commands directly via SSH
        let mut channel = self.session.channel_session()
            .map_err(|e| KiloError::SshError(format!("Failed to open SSH channel: {}", e)))?;

        // Send the JSON-RPC request
        let request_json = serde_json::to_string(&request)?;
        debug!("Sending JSON-RPC request: {}", request_json);

        // Execute the kilo remote client command
        channel.exec("kilo remote-client")
            .map_err(|e| KiloError::SshError(format!("Failed to execute remote command: {}", e)))?;

        // Write request to stdin
        channel.write_all(request_json.as_bytes())
            .map_err(KiloError::IoError)?;
        channel.write_all(b"\n")
            .map_err(KiloError::IoError)?;
        channel.flush()
            .map_err(KiloError::IoError)?;

        // Send EOF to indicate end of input
        channel.send_eof()
            .map_err(|e| KiloError::SshError(format!("Failed to send EOF: {}", e)))?;

        // Read response from stdout
        let mut reader = BufReader::new(&mut channel);
        let mut response_line = String::new();
        reader.read_line(&mut response_line)
            .map_err(KiloError::IoError)?;

        debug!("Received JSON-RPC response: {}", response_line);

        // Parse response
        let response: JsonRpcResponse = serde_json::from_str(&response_line)
            .map_err(|e| KiloError::ProtocolError(format!("Failed to parse JSON-RPC response: {}", e)))?;

        // Wait for the channel to close
        channel.wait_close()
            .map_err(|e| KiloError::SshError(format!("Failed to close channel: {}", e)))?;

        // Check for JSON-RPC error
        if let Some(err) = &response.error {
            return Err(KiloError::JsonRpcError(format!("JSON-RPC error {}: {}", err.code, err.message)));
        }

        Ok(response)
    }
}
impl RemoteConnectionManager {
    pub fn new() -> Self {
        Self {
            connections: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Connect to a remote server via SSH
    pub async fn connect(&self, config: RemoteServerConfig) -> Result<()> {
        info!("Connecting to remote server: {}", config.hostname);

        // Create SSH connection (blocking operation, run in spawn_blocking)
        let config_clone = config.clone();
        let client = tokio::task::spawn_blocking(move || {
            JsonRpcClient::connect(&config_clone)
        }).await
            .map_err(|e| KiloError::SshError(format!("Failed to spawn SSH connection task: {}", e)))?
            .map_err(|e| {
                error!("SSH connection failed: {}", e);
                e
            })?;

        let connection = RemoteConnection {
            config: config.clone(),
            client: Arc::new(Mutex::new(client)),
        };

        let mut connections = self.connections.write().await;
        connections.insert(config.id.clone(), connection);

        info!("Connected to remote server: {}", config.id);
        Ok(())
    }

    /// Disconnect from a remote server
    pub async fn disconnect(&self, server_id: &str) -> Result<()> {
        info!("Disconnecting from remote server: {}", server_id);

        let mut connections = self.connections.write().await;
        if connections.remove(server_id).is_none() {
            return Err(KiloError::RemoteServerNotFound(server_id.to_string()));
        }

        info!("Disconnected from remote server: {}", server_id);
        Ok(())
    }

    /// Open a workspace on a remote server
    pub async fn open_workspace(
        &self,
        server_id: &str,
        path: String,
    ) -> Result<(WorkspaceId, RemoteWorkspaceInfo)> {
        info!("Opening remote workspace on {}: {}", server_id, path);

        let connections = self.connections.read().await;
        let connection = connections
            .get(server_id)
            .ok_or_else(|| KiloError::RemoteServerNotFound(server_id.to_string()))?;

        let client = connection.client.clone();

        // Send JSON-RPC request (blocking operation)
        let response = tokio::task::spawn_blocking(move || {
            let mut client = client.blocking_lock();
            let params = serde_json::json!({ "path": path });
            client.send_request("workspace.open", params)
        }).await
            .map_err(|e| KiloError::SshError(format!("Failed to spawn request task: {}", e)))??;

        // Parse the result
        let result = response.result
            .ok_or_else(|| KiloError::ProtocolError("Missing result in workspace.open response".to_string()))?;

        let workspace_info: RemoteWorkspaceInfo = serde_json::from_value(result)
            .map_err(|e| KiloError::ProtocolError(format!("Failed to parse workspace info: {}", e)))?;

        let workspace_id = WorkspaceId::from_string(workspace_info.workspace_id.clone());

        info!("Opened remote workspace: {}", workspace_id);
        Ok((workspace_id, workspace_info))
    }

    /// Close a workspace on a remote server
    pub async fn close_workspace(
        &self,
        server_id: &str,
        workspace_id: &WorkspaceId,
    ) -> Result<()> {
        info!(
            "Closing remote workspace {} on {}",
            workspace_id, server_id
        );

        let connections = self.connections.read().await;
        let connection = connections
            .get(server_id)
            .ok_or_else(|| KiloError::RemoteServerNotFound(server_id.to_string()))?;

        let client = connection.client.clone();
        let workspace_id_str = workspace_id.to_string();

        // Send JSON-RPC request (blocking operation)
        tokio::task::spawn_blocking(move || {
            let mut client = client.blocking_lock();
            let params = serde_json::json!({ "workspace_id": workspace_id_str });
            client.send_request("workspace.close", params)
        }).await
            .map_err(|e| KiloError::SshError(format!("Failed to spawn request task: {}", e)))??;

        info!("Closed remote workspace: {}", workspace_id);
        Ok(())
    }

    /// Forward an HTTP request to a remote workspace
    #[allow(dead_code)]
    pub async fn forward_request(
        &self,
        server_id: &str,
        workspace_id: &WorkspaceId,
        method: String,
        path: String,
        headers: HashMap<String, String>,
        body: Option<String>,
    ) -> Result<HttpResponse> {
        debug!(
            "Forwarding {} {} to workspace {} on {}",
            method, path, workspace_id, server_id
        );

        let connections = self.connections.read().await;
        let connection = connections
            .get(server_id)
            .ok_or_else(|| KiloError::RemoteServerNotFound(server_id.to_string()))?;

        let client = connection.client.clone();
        let workspace_id_str = workspace_id.to_string();

        // Send JSON-RPC request (blocking operation)
        let response = tokio::task::spawn_blocking(move || {
            let mut client = client.blocking_lock();
            let params = serde_json::json!({
                "workspace_id": workspace_id_str,
                "method": method,
                "path": path,
                "headers": headers,
                "body": body,
            });
            client.send_request("request.forward", params)
        }).await
            .map_err(|e| KiloError::SshError(format!("Failed to spawn request task: {}", e)))??;

        // Parse the result
        let result = response.result
            .ok_or_else(|| KiloError::ProtocolError("Missing result in request.forward response".to_string()))?;

        let http_response: HttpResponse = serde_json::from_value(result)
            .map_err(|e| KiloError::ProtocolError(format!("Failed to parse HTTP response: {}", e)))?;

        Ok(http_response)
    }

    /// Subscribe to events from a remote workspace
    #[allow(dead_code)]
    pub async fn subscribe_events(
        &self,
        server_id: &str,
        workspace_id: &WorkspaceId,
    ) -> Result<()> {
        info!(
            "Subscribing to events for workspace {} on {}",
            workspace_id, server_id
        );

        let connections = self.connections.read().await;
        let connection = connections
            .get(server_id)
            .ok_or_else(|| KiloError::RemoteServerNotFound(server_id.to_string()))?;

        let client = connection.client.clone();
        let workspace_id_str = workspace_id.to_string();

        // Send JSON-RPC request (blocking operation)
        tokio::task::spawn_blocking(move || {
            let mut client = client.blocking_lock();
            let params = serde_json::json!({ "workspace_id": workspace_id_str });
            client.send_request("event.subscribe", params)
        }).await
            .map_err(|e| KiloError::SshError(format!("Failed to spawn request task: {}", e)))??;

        Ok(())
    }

    /// Unsubscribe from events
    #[allow(dead_code)]
    pub async fn unsubscribe_events(
        &self,
        server_id: &str,
        workspace_id: &WorkspaceId,
    ) -> Result<()> {
        info!(
            "Unsubscribing from events for workspace {} on {}",
            workspace_id, server_id
        );

        let connections = self.connections.read().await;
        let connection = connections
            .get(server_id)
            .ok_or_else(|| KiloError::RemoteServerNotFound(server_id.to_string()))?;

        let client = connection.client.clone();
        let workspace_id_str = workspace_id.to_string();

        // Send JSON-RPC request (blocking operation)
        tokio::task::spawn_blocking(move || {
            let mut client = client.blocking_lock();
            let params = serde_json::json!({ "workspace_id": workspace_id_str });
            client.send_request("event.unsubscribe", params)
        }).await
            .map_err(|e| KiloError::SshError(format!("Failed to spawn request task: {}", e)))??;

        Ok(())
    }
}