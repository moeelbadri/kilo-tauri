use crate::error::{KiloError, Result};
use crate::types::ProviderConfig;
use keyring::Entry;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error, info};

/// Manages AI provider configurations
pub struct ProviderManager {
    providers: Arc<RwLock<Vec<ProviderConfig>>>,
}

impl ProviderManager {
    pub fn new() -> Self {
        Self {
            providers: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Add or update a provider configuration
    pub async fn save_provider(&self, config: ProviderConfig) -> Result<()> {
        info!("Saving provider configuration: {}", config.name);

        // Store API key in OS keyring if present
        if let Some(api_key) = &config.api_key {
            self.store_api_key(&config.id, api_key)?;
        }

        // Store non-sensitive config
        let mut providers = self.providers.write().await;
        
        // Remove existing provider with same id
        providers.retain(|p| p.id != config.id);
        
        // Add new config (without storing the key in memory)
        let mut safe_config = config.clone();
        safe_config.api_key = None; // Don't keep key in memory
        providers.push(safe_config);

        Ok(())
    }

    /// Get a provider configuration (with API key from keyring)
    pub async fn get_provider(&self, provider_id: &str) -> Result<ProviderConfig> {
        let providers = self.providers.read().await;
        
        let mut config = providers
            .iter()
            .find(|p| p.id == provider_id)
            .cloned()
            .ok_or_else(|| KiloError::ConfigError(format!("Provider not found: {}", provider_id)))?;

        // Load API key from keyring
        if let Ok(api_key) = self.load_api_key(&config.id) {
            config.api_key = Some(api_key);
        }

        Ok(config)
    }

    /// List all providers (without API keys)
    pub async fn list_providers(&self) -> Vec<ProviderConfig> {
        let providers = self.providers.read().await;
        providers.clone()
    }

    /// Delete a provider
    pub async fn delete_provider(&self, provider_id: &str) -> Result<()> {
        info!("Deleting provider: {}", provider_id);

        // Delete API key from keyring
        let _ = self.delete_api_key(provider_id);

        let mut providers = self.providers.write().await;
        providers.retain(|p| p.id != provider_id);

        Ok(())
    }

    /// Store API key in OS keyring
    fn store_api_key(&self, provider_id: &str, api_key: &str) -> Result<()> {
        let entry = Entry::new("kilo-tauri", provider_id)
            .map_err(|e| KiloError::KeyringError(e.to_string()))?;
        
        entry
            .set_password(api_key)
            .map_err(|e| KiloError::KeyringError(e.to_string()))?;

        debug!("Stored API key for provider: {}", provider_id);
        Ok(())
    }

    /// Load API key from OS keyring
    fn load_api_key(&self, provider_id: &str) -> Result<String> {
        let entry = Entry::new("kilo-tauri", provider_id)
            .map_err(|e| KiloError::KeyringError(e.to_string()))?;
        
        entry
            .get_password()
            .map_err(|e| KiloError::KeyringError(e.to_string()))
    }

    /// Delete API key from OS keyring
    fn delete_api_key(&self, provider_id: &str) -> Result<()> {
        let entry = Entry::new("kilo-tauri", provider_id)
            .map_err(|e| KiloError::KeyringError(e.to_string()))?;
        
        entry
            .delete_credential()
            .map_err(|e| KiloError::KeyringError(e.to_string()))?;

        Ok(())
    }

    /// Import providers from local kilo auth.json
    pub async fn import_from_local_kilo(&self) -> Result<Vec<ProviderConfig>> {
        info!("Importing providers from local kilo installation");

        // Determine OS-specific path
        let auth_path = get_local_kilo_auth_path()?;

        // Read and parse auth.json
        let content = tokio::fs::read_to_string(&auth_path)
            .await
            .map_err(|e| KiloError::IoError(e))?;

        let auth_data: serde_json::Value = serde_json::from_str(&content)?;

        // Parse providers from auth.json structure
        let mut imported = Vec::new();

        // TODO: Parse actual auth.json structure from kilo CLI
        // For now, this is a placeholder
        
        info!("Imported {} providers from local kilo", imported.len());
        Ok(imported)
    }
}

/// Get the OS-specific path to local kilo's auth.json
fn get_local_kilo_auth_path() -> Result<std::path::PathBuf> {
    let data_dir = if cfg!(target_os = "windows") {
        std::env::var("APPDATA")
            .map(|p| std::path::PathBuf::from(p).join("kilo"))
            .map_err(|_| KiloError::ConfigError("APPDATA not set".to_string()))?
    } else if cfg!(target_os = "macos") {
        dirs::home_dir()
            .ok_or_else(|| KiloError::ConfigError("Home directory not found".to_string()))?
            .join("Library")
            .join("Application Support")
            .join("kilo")
    } else {
        // Linux
        std::env::var("XDG_DATA_HOME")
            .map(|p| std::path::PathBuf::from(p).join("kilo"))
            .or_else(|_| {
                dirs::home_dir()
                    .map(|p| p.join(".local").join("share").join("kilo"))
                    .ok_or_else(|| KiloError::ConfigError("Home directory not found".to_string()))
            })?
    };

    Ok(data_dir.join("auth.json"))
}
