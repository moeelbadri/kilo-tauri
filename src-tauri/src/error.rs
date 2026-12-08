use serde::{Deserialize, Serialize, Serializer};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum KiloError {
    #[error("kilo executable not found on this system. Install the Kilo CLI first: 'npm install -g @kilocode/kilo', then restart the app. Searched PATH, npm global directories, and npx fallback.")]
    KiloExecutableNotFound,
    #[error("Failed to spawn kilo serve process: {0}")]
    ProcessSpawnError(String),

    #[error("Failed to parse kilo serve output: {0}")]
    OutputParseError(String),

    #[error("Workspace not found: {0}")]
    WorkspaceNotFound(String),

    #[error("SSH connection error: {0}")]
    SshError(String),

    #[error("SSH authentication failed: {0}")]
    SshAuthError(String),

    #[error("JSON-RPC error: {0}")]
    JsonRpcError(String),

    #[error("HTTP request error: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Keyring error: {0}")]
    KeyringError(String),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("Invalid configuration: {0}")]
    ConfigError(String),

    #[error("Remote client protocol error: {0}")]
    ProtocolError(String),

    #[error("Workspace already exists: {0}")]
    WorkspaceAlreadyExists(String),

    #[error("Remote server not found: {0}")]
    RemoteServerNotFound(String),

    #[error("Feature not yet implemented: {0}")]
    NotImplemented(String),
}

// Implement Serialize for Tauri IPC
impl Serialize for KiloError {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<KiloError> for String {
    fn from(err: KiloError) -> Self {
        err.to_string()
    }
}

pub type Result<T> = std::result::Result<T, KiloError>;

/// JSON-RPC 2.0 error object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcErrorObject {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl JsonRpcErrorObject {
    #[allow(dead_code)]
    pub fn new(code: i32, message: String) -> Self {
        Self {
            code,
            message,
            data: None,
        }
    }

    #[allow(dead_code)]
    pub fn with_data(code: i32, message: String, data: serde_json::Value) -> Self {
        Self {
            code,
            message,
            data: Some(data),
        }
    }
}
