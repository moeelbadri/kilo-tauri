# Kilo Tauri - Quick Start Guide

## Running the Standalone EXE

The standalone executable is located at:
```
src-tauri\target\x86_64-pc-windows-msvc\release\kilo-tauri.exe
```

### To Run:
1. Navigate to the folder in Windows Explorer
2. Double-click `kilo-tauri.exe`
3. The application window will open

**OR** use PowerShell:
```powershell
.\src-tauri\target\x86_64-pc-windows-msvc\release\kilo-tauri.exe
```

## Creating a Portable Distribution

To share the standalone exe:

```powershell
# Copy the exe to a distribution folder
New-Item -ItemType Directory -Path "dist-portable" -Force
Copy-Item "src-tauri\target\x86_64-pc-windows-msvc\release\kilo-tauri.exe" -Destination "dist-portable\"

# Optionally add a README
@"
Kilo Desktop - Portable Version

Just run kilo-tauri.exe to start the application.
No installation required!

Requirements:
- Windows 10 or later
- WebView2 runtime (usually pre-installed on Windows 11)
"@ | Out-File "dist-portable\README.txt"
```

## Installing with the Installer

### NSIS Installer (Recommended - 2.76 MB)
1. Run: `src-tauri\target\x86_64-pc-windows-msvc\release\bundle\nsis\Kilo Tauri_0.1.0_x64-setup.exe`
2. Follow the installation wizard
3. Creates Start Menu shortcuts
4. Includes uninstaller

### MSI Installer (4.24 MB)
1. Run: `src-tauri\target\x86_64-pc-windows-msvc\release\bundle\msi\Kilo Tauri_0.1.0_x64_en-US.msi`
2. Follow the installation wizard
3. Enterprise-friendly format
4. Supports silent installation: `msiexec /i "Kilo Tauri_0.1.0_x64_en-US.msi" /quiet`

## WebView2 Requirement

Kilo Tauri uses Microsoft Edge WebView2 for rendering the UI.

**Checking if WebView2 is installed:**
```powershell
Get-ItemProperty -Path "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" -ErrorAction SilentlyContinue
```

**Installing WebView2 (if needed):**
1. Download from: https://go.microsoft.com/fwlink/p/?LinkId=2124703
2. Run the installer
3. It's automatically installed on Windows 11

## Troubleshooting

### "Application failed to start"
- Ensure WebView2 is installed
- Check if antivirus is blocking the exe
- Run as Administrator

### "Cannot find kilo command"
- The application spawns `kilo serve` processes
- Ensure Kilo CLI is installed: `npm install -g @kilocode/cli`
- Or install via: `curl -fsSL https://kilo.ai/install | sh`

### "Port already in use"
- The app uses random ports for local workspaces
- Close any conflicting applications

## File Locations

When installed, the application stores data in:
- **Windows**: `%APPDATA%\com.kilo.desktop`
- **Logs**: `%APPDATA%\com.kilo.desktop\logs`
- **Database**: `%APPDATA%\com.kilo.desktop\kilo.db`

For portable exe, data is stored in the same locations.

## Uninstalling

### If installed via NSIS:
1. Use Windows Settings → Apps
2. Or run the uninstaller from Start Menu

### If installed via MSI:
1. Use Windows Settings → Apps
2. Or: `msiexec /x "Kilo Tauri_0.1.0_x64_en-US.msi"`

### For portable exe:
1. Just delete the exe file
2. Optionally delete `%APPDATA%\com.kilo.desktop`

## Command Line Options

```bash
# Start the application
kilo-tauri.exe

# View help (if implemented)
kilo-tauri.exe --help

# Specify a workspace to open
kilo-tauri.exe --workspace "C:\path\to\project"
```

## Next Steps

1. Launch the application
2. Configure AI providers in Settings
3. Open a local workspace or connect to a remote server
4. Start coding with Kilo!

## Support

- GitHub Issues: https://github.com/YOUR_USERNAME/kilo-tauri/issues
- Documentation: https://kilo.ai/docs
