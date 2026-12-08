use crate::error::{KiloError, Result};
use crate::types::ProviderConfig;
#[cfg(not(test))]
use keyring::Entry;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error, info};
use zeroize::Zeroize;

#[cfg(test)]
use std::collections::HashMap;
#[cfg(test)]
use std::sync::Mutex;

/// Mock keyring for tests - stores keys in memory instead of OS keyring
#[cfg(test)]
static MOCK_KEYRING: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

#[cfg(test)]
fn get_mock_keyring() -> &'static Mutex<Option<HashMap<String, String>>> {
    &MOCK_KEYRING
}

/// Manages AI provider configurations
pub struct ProviderManager {
    providers: Arc<RwLock<Vec<ProviderConfig>>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct LocalKiloAuthEntry {
    name: String,
    #[serde(rename = "apiKey")]
    api_key: String,
    #[serde(rename = "baseUrl")]
    base_url: Option<String>,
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
        if let Some(mut api_key) = config.api_key.clone() {
            self.store_api_key(&config.id, &api_key)?;
            // Zeroize the API key string from memory after use
            api_key.zeroize();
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

    /// Store API key in OS keyring (or mock keyring in tests)
    #[cfg(not(test))]
    fn store_api_key(&self, provider_id: &str, api_key: &str) -> Result<()> {
        let entry = Entry::new("kilo-tauri", provider_id)
            .map_err(|e| KiloError::KeyringError(e.to_string()))?;
        
        entry
            .set_password(api_key)
            .map_err(|e| KiloError::KeyringError(e.to_string()))?;

        debug!("Stored API key for provider: {}", provider_id);
        Ok(())
    }

    /// Store API key in mock keyring for tests
    #[cfg(test)]
    fn store_api_key(&self, provider_id: &str, api_key: &str) -> Result<()> {
        let mock = get_mock_keyring();
        let mut guard = mock.lock().unwrap();
        if guard.is_none() {
            *guard = Some(HashMap::new());
        }
        guard.as_mut().unwrap().insert(provider_id.to_string(), api_key.to_string());
        debug!("Stored API key in mock keyring for provider: {}", provider_id);
        Ok(())
    }

    /// Load API key from OS keyring (or mock keyring in tests)
    #[cfg(not(test))]
    fn load_api_key(&self, provider_id: &str) -> Result<String> {
        let entry = Entry::new("kilo-tauri", provider_id)
            .map_err(|e| KiloError::KeyringError(e.to_string()))?;
        
        entry
            .get_password()
            .map_err(|e| KiloError::KeyringError(e.to_string()))
    }

    /// Load API key from mock keyring for tests
    #[cfg(test)]
    fn load_api_key(&self, provider_id: &str) -> Result<String> {
        let mock = get_mock_keyring();
        let guard = mock.lock().unwrap();
        guard
            .as_ref()
            .and_then(|m| m.get(provider_id))
            .cloned()
            .ok_or_else(|| KiloError::KeyringError("Key not found in mock keyring".to_string()))
    }

    /// Delete API key from OS keyring (or mock keyring in tests)
    #[cfg(not(test))]
    fn delete_api_key(&self, provider_id: &str) -> Result<()> {
        let entry = Entry::new("kilo-tauri", provider_id)
            .map_err(|e| KiloError::KeyringError(e.to_string()))?;
        
        entry
            .delete_credential()
            .map_err(|e| KiloError::KeyringError(e.to_string()))?;

        Ok(())
    }

    /// Delete API key from mock keyring for tests
    #[cfg(test)]
    fn delete_api_key(&self, provider_id: &str) -> Result<()> {
        let mock = get_mock_keyring();
        let mut guard = mock.lock().unwrap();
        if let Some(ref mut map) = *guard {
            map.remove(provider_id);
        }
        debug!("Deleted API key from mock keyring for provider: {}", provider_id);
        Ok(())
    }

    /// Import providers from local kilo auth.json
    pub async fn import_from_local_kilo(&self) -> Result<Vec<ProviderConfig>> {
        info!("Importing providers from local kilo installation");

        // Determine OS-specific path
        let auth_path = get_local_kilo_auth_path()?;

        // Check if file exists, return empty list if not
        if !auth_path.exists() {
            info!("No auth.json found at {:?}, returning empty list", auth_path);
            return Ok(Vec::new());
        }

        // Read and parse auth.json
        let content = tokio::fs::read_to_string(&auth_path)
            .await
            .map_err(|e| {
                error!("Failed to read auth.json: {}", e);
                KiloError::IoError(e)
            })?;

        // Parse as array of provider entries
        let auth_entries: Vec<LocalKiloAuthEntry> = serde_json::from_str(&content)
            .map_err(|e| {
                error!("Failed to parse auth.json: {}", e);
                KiloError::SerializationError(e)
            })?;

        // Convert to ProviderConfig entries
        let mut imported = Vec::new();
        for mut entry in auth_entries {
            let provider_id = entry.name.to_lowercase().replace(" ", "_");
            
            let provider_config = ProviderConfig {
                id: provider_id,
                name: entry.name.clone(),
                api_key: Some(entry.api_key.clone()),
                base_url: entry.base_url.clone(),
                enabled: true,
            };

            // Zeroize the api_key from the parsed entry
            entry.api_key.zeroize();
            
            imported.push(provider_config);
        }
        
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
        // Linux - try XDG_CONFIG_HOME first (more common for config files)
        std::env::var("XDG_CONFIG_HOME")
            .map(|p| std::path::PathBuf::from(p).join("kilo"))
            .or_else(|_| {
                dirs::home_dir()
                    .map(|p| p.join(".config").join("kilo"))
                    .ok_or_else(|| KiloError::ConfigError("Home directory not found".to_string()))
            })?
    };

    Ok(data_dir.join("auth.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to clear mock keyring between tests
    fn clear_mock_keyring() {
        let mock = get_mock_keyring();
        let mut guard = mock.lock().unwrap();
        *guard = Some(HashMap::new());
    }

    #[tokio::test]
    async fn test_provider_manager_creation() {
        let manager = ProviderManager::new();
        let providers = manager.list_providers().await;
        assert_eq!(providers.len(), 0, "New manager should have no providers");
    }

    #[tokio::test]
    async fn test_save_and_retrieve_provider() {
        clear_mock_keyring();
        let manager = ProviderManager::new();
        
        let config = ProviderConfig {
            id: "test-provider".to_string(),
            name: "Test Provider".to_string(),
            api_key: Some("test-key-123".to_string()),
            base_url: Some("https://api.test.com".to_string()),
            enabled: true,
        };
        
        // Save provider
        let save_result = manager.save_provider(config.clone()).await;
        assert!(save_result.is_ok(), "Should save provider successfully");
        
        // List providers
        let providers = manager.list_providers().await;
        assert_eq!(providers.len(), 1, "Should have one provider");
        assert_eq!(providers[0].id, "test-provider");
        assert_eq!(providers[0].name, "Test Provider");
        
        // API key should not be stored in memory
        assert!(providers[0].api_key.is_none(), "API key should not be in memory");
        
        // But we should be able to retrieve it from mock keyring
        let retrieved = manager.get_provider("test-provider").await;
        assert!(retrieved.is_ok(), "Should retrieve provider successfully");
        let retrieved_config = retrieved.unwrap();
        assert_eq!(retrieved_config.api_key, Some("test-key-123".to_string()), "API key should be retrieved from mock keyring");
    }

    #[tokio::test]
    async fn test_delete_provider() {
        clear_mock_keyring();
        let manager = ProviderManager::new();
        
        let config = ProviderConfig {
            id: "test-delete".to_string(),
            name: "Delete Test".to_string(),
            api_key: Some("key".to_string()),
            base_url: None,
            enabled: true,
        };
        
        // Save then delete
        manager.save_provider(config).await.unwrap();
        assert_eq!(manager.list_providers().await.len(), 1);
        
        manager.delete_provider("test-delete").await.unwrap();
        assert_eq!(manager.list_providers().await.len(), 0, "Provider should be deleted");
        
        // Verify key is deleted from mock keyring
        let key_result = manager.load_api_key("test-delete");
        assert!(key_result.is_err(), "API key should be deleted from mock keyring");
    }

    #[tokio::test]
    async fn test_update_existing_provider() {
        clear_mock_keyring();
        let manager = ProviderManager::new();
        
        let config1 = ProviderConfig {
            id: "update-test".to_string(),
            name: "Original Name".to_string(),
            api_key: Some("key1".to_string()),
            base_url: None,
            enabled: true,
        };
        
        let config2 = ProviderConfig {
            id: "update-test".to_string(),
            name: "Updated Name".to_string(),
            api_key: Some("key2".to_string()),
            base_url: Some("https://new.url".to_string()),
            enabled: true,
        };
        
        // Save original
        manager.save_provider(config1).await.unwrap();
        assert_eq!(manager.list_providers().await.len(), 1);
        
        // Update
        manager.save_provider(config2).await.unwrap();
        let providers = manager.list_providers().await;
        
        assert_eq!(providers.len(), 1, "Should still have only one provider");
        assert_eq!(providers[0].name, "Updated Name", "Name should be updated");
        assert_eq!(providers[0].base_url, Some("https://new.url".to_string()));
        
        // Verify updated key is in mock keyring
        let retrieved = manager.get_provider("update-test").await.unwrap();
        assert_eq!(retrieved.api_key, Some("key2".to_string()), "API key should be updated in mock keyring");
    }

    #[test]
    fn test_get_local_kilo_auth_path() {
        // Test that the function doesn't panic and returns a path
        let result = get_local_kilo_auth_path();
        assert!(result.is_ok(), "Should return a valid path");
        
        let path = result.unwrap();
        assert!(path.to_string_lossy().contains("kilo"), "Path should contain 'kilo'");
        assert!(path.to_string_lossy().ends_with("auth.json"), "Path should end with auth.json");
    }
}
