use crate::error::{KiloError, Result};
use crate::types::{LocalWorkspaceConfig, WorkspaceId, WorkspaceStatus};
use rand::rngs::OsRng;
use rand::Rng;
use std::collections::HashMap;
use std::process::Stdio;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command as TokioCommand;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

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
        
        // Find kilo executable
        let kilo_executable = find_kilo_executable()
            .ok_or(KiloError::KiloExecutableNotFound)?;

        // Spawn kilo serve with random port
        // Handle script files that need to be executed through a shell
        let mut child = if kilo_executable.to_string_lossy() == "npx" {
            // npx fallback
            TokioCommand::new("npx")
                .args(&["@kilocode/cli", "serve", "--port", "0"])
                .current_dir(&path)
                .env("KILO_SERVER_PASSWORD", &password)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| KiloError::ProcessSpawnError(e.to_string()))?
        } else {
            // Check file extension to determine if we need a shell
            let extension = kilo_executable
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("");

            match extension {
                #[cfg(windows)]
                "cmd" | "bat" => {
                    // Windows batch files must be run through cmd.exe
                    TokioCommand::new("cmd.exe")
                        .args(&[
                            "/c",
                            &kilo_executable.to_string_lossy(),
                            "serve",
                            "--port",
                            "0",
                        ])
                        .current_dir(&path)
                        .env("KILO_SERVER_PASSWORD", &password)
                        .stdout(Stdio::piped())
                        .stderr(Stdio::piped())
                        .spawn()
                        .map_err(|e| KiloError::ProcessSpawnError(e.to_string()))?
                }
                #[cfg(windows)]
                "ps1" => {
                    // PowerShell scripts must be run through powershell
                    TokioCommand::new("powershell")
                        .args(&[
                            "-File",
                            &kilo_executable.to_string_lossy(),
                            "serve",
                            "--port",
                            "0",
                        ])
                        .current_dir(&path)
                        .env("KILO_SERVER_PASSWORD", &password)
                        .stdout(Stdio::piped())
                        .stderr(Stdio::piped())
                        .spawn()
                        .map_err(|e| KiloError::ProcessSpawnError(e.to_string()))?
                }
                #[cfg(windows)]
                "" => {
                    // Extensionless shim scripts on Windows (npm shim, no .exe)
                    // Run through powershell to execute the shim correctly
                    TokioCommand::new("powershell")
                        .args(&[
                            "-File",
                            &kilo_executable.to_string_lossy(),
                            "serve",
                            "--port",
                            "0",
                        ])
                        .current_dir(&path)
                        .env("KILO_SERVER_PASSWORD", &password)
                        .stdout(Stdio::piped())
                        .stderr(Stdio::piped())
                        .spawn()
                        .map_err(|e| KiloError::ProcessSpawnError(e.to_string()))?
                }
                #[cfg(not(windows))]
                "sh" => {
                    // Shell scripts on Unix
                    TokioCommand::new("bash")
                        .args(&[
                            &kilo_executable.to_string_lossy(),
                            "serve",
                            "--port",
                            "0",
                        ])
                        .current_dir(&path)
                        .env("KILO_SERVER_PASSWORD", &password)
                        .stdout(Stdio::piped())
                        .stderr(Stdio::piped())
                        .spawn()
                        .map_err(|e| KiloError::ProcessSpawnError(e.to_string()))?
                }
                _ => {
                    // Direct execution for binaries
                    TokioCommand::new(&kilo_executable)
                        .args(&["serve", "--port", "0"])
                        .current_dir(&path)
                        .env("KILO_SERVER_PASSWORD", &password)
                        .stdout(Stdio::piped())
                        .stderr(Stdio::piped())
                        .spawn()
                        .map_err(|e| KiloError::ProcessSpawnError(e.to_string()))?
                }
            }
        };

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
            // Kill the process and all its children
            #[cfg(unix)]
            {
                use nix::sys::signal::{self, Signal};
                use nix::unistd::Pid;
                
                if let Some(pid) = workspace.process.id() {
                    let pid = Pid::from_raw(pid as i32);
                    // Send SIGTERM to the process group
                    if let Err(e) = signal::killpg(pid, Signal::SIGTERM) {
                        warn!("Failed to kill process group: {}", e);
                        // Fallback to killing just the main process
                        if let Err(e) = workspace.process.kill().await {
                            warn!("Failed to kill main process: {}", e);
                        }
                    } else {
                        info!("Sent SIGTERM to process group {}", pid);
                        // Wait briefly for graceful shutdown
                        let _ = tokio::time::timeout(
                            std::time::Duration::from_secs(2),
                            workspace.process.wait()
                        ).await;
                    }
                }
            }

            #[cfg(windows)]
            {
                // On Windows, attempt to kill the process tree
                if let Some(pid) = workspace.process.id() {
                    // Use taskkill to kill the process tree
                    let _ = std::process::Command::new("taskkill")
                        .args(&["/F", "/T", "/PID", &pid.to_string()])
                        .output();
                    
                    info!("Sent taskkill to PID {} and children", pid);
                } else {
                    // Fallback to standard kill
                    if let Err(e) = workspace.process.kill().await {
                        warn!("Failed to kill kilo serve process: {}", e);
                    }
                }
            }

            info!("Local workspace closed: {}", workspace_id);
            Ok(())
        } else {
            Err(KiloError::WorkspaceNotFound(workspace_id.to_string()))
        }
    }

    /// Get workspace configuration
    #[allow(dead_code)]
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
    
    let mut rng = OsRng::default();
    (0..PASSWORD_LEN)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}


/// Find kilo executable in common locations
fn find_kilo_executable() -> Option<PathBuf> {
    // Determine the correct which command for the platform
    #[cfg(windows)]
    let which_cmd = "where";
    #[cfg(not(windows))]
    let which_cmd = "which";

    // 1. Check PATH first, preferring .cmd (Windows) / .exe over extensionless shims
    if let Ok(output) = std::process::Command::new(which_cmd)
        .arg("kilo")
        .output()
    {
        if output.status.success() {
            if let Ok(path_str) = String::from_utf8(output.stdout) {
                let lines: Vec<&str> = path_str.lines().filter(|l| !l.trim().is_empty()).collect();

                // On Windows, `where kilo` returns multiple entries: the shim,
                // kilo.cmd, kilo.ps1, etc. Prefer a .cmd/.exe over extensionless.
                #[cfg(windows)]
                {
                    // First pass: prefer .exe explicitly, then .cmd
                    for desired in ["exe", "cmd"] {
                        for line in &lines {
                            let p = PathBuf::from(line.trim());
                            if p.exists()
                                && p.extension().and_then(|s| s.to_str()) == Some(desired)
                            {
                                info!("Found kilo executable at: {:?}", p);
                                return Some(p);
                            }
                        }
                    }
                    // Fall back to the bundled node binary path if present
                    for line in &lines {
                        let p = PathBuf::from(line.trim());
                        if !p.exists() {
                            continue;
                        }
                        let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
                        // Skip .ps1 and extensionless shims; they cannot be spawned directly
                        if ext == "ps1" || ext.is_empty() {
                            continue;
                        }
                        info!("Found kilo executable at: {:?}", p);
                        return Some(p);
                    }
                }

                #[cfg(not(windows))]
                {
                    let first_line = lines.first()?;
                    let path = PathBuf::from(first_line.trim());
                    if path.exists() {
                        return Some(path);
                    }
                }
            }
        }
    }

    // 1b. On Windows, even if `where kilo` failed, check the npm global dir for a .cmd
    #[cfg(windows)]
    {
        if let Some(home) = dirs::home_dir() {
            let cmd_shim = home.join("AppData\\Roaming\\npm\\kilo.cmd");
            if cmd_shim.exists() {
                info!("Found kilo executable at: {:?}", cmd_shim);
                return Some(cmd_shim);
            }
        }
    }

    // 2. Check npm global installations
    let possible_locations = vec![
        // npm global on Windows
        dirs::home_dir().map(|h| h.join("AppData\\Roaming\\npm\\kilo.cmd")),
        dirs::home_dir().map(|h| h.join("AppData\\Roaming\\npm\\kilo.ps1")),
        dirs::home_dir().map(|h| h.join("AppData\\Roaming\\npm\\kilo")),
        
        // Program Files
        Some(PathBuf::from("C:\\Program Files\\nodejs\\kilo.cmd")),
        Some(PathBuf::from("C:\\Program Files\\nodejs\\kilo")),
        
        // Unix-like paths (for WSL or cross-platform)
        Some(PathBuf::from("/usr/local/bin/kilo")),
        Some(PathBuf::from("/usr/bin/kilo")),
        dirs::home_dir().map(|h| h.join(".npm-global/bin/kilo")),
        dirs::home_dir().map(|h| h.join(".local/bin/kilo")),
    ];

    for location in possible_locations.into_iter().flatten() {
        debug!("Checking for kilo at: {:?}", location);
        if location.exists() {
            info!("Found kilo executable at: {:?}", location);
            return Some(location);
        }
    }

    // 3. Try npx as fallback
    if let Ok(output) = std::process::Command::new(which_cmd)
        .arg("npx")
        .output()
    {
        if output.status.success() {
            warn!("kilo not found, but npx is available - will use 'npx @kilocode/kilo' as fallback");
            return Some(PathBuf::from("npx"));
        }
    }

    None
}
/// Extract port number from kilo serve output line
fn extract_port_from_line(line: &str) -> Option<u16> {
    // Look for patterns like "http://127.0.0.1:12345" or "localhost:12345"
    if let Some(start) = line.find("http://") {
        let url_part = &line[start + 7..]; // Skip "http://"
        if let Some(colon_pos) = url_part.rfind(':') {
            let after_colon = &url_part[colon_pos + 1..];
            // Extract digits until non-digit
            let port_str: String = after_colon.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(port) = port_str.parse::<u16>() {
                if port > 1024 { // Valid user port range
                    return Some(port);
                }
            }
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

    #[tokio::test]
    async fn test_workspace_manager_creation() {
        let manager = LocalWorkspaceManager::new();
        let workspaces = manager.list_workspaces().await;
        assert_eq!(workspaces.len(), 0, "New manager should have no workspaces");
    }

    #[tokio::test]
    async fn test_duplicate_workspace_error() {
        let manager = LocalWorkspaceManager::new();
        
        // Test that opening a nonexistent workspace fails
        let result = manager.open_workspace("/nonexistent/path".to_string()).await;
        assert!(result.is_err(), "Should fail to open workspace without kilo");
    }

    #[test]
    fn test_find_kilo_executable_does_not_panic() {
        // This test checks that the function doesn't panic
        let result = find_kilo_executable();
        
        // The result will be None if kilo isn't installed, which is fine
        // We're just testing that the function completes without errors
        println!("Kilo executable search result: {:?}", result);
    }
}