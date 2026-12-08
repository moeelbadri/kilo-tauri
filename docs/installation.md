# Installation Guide

Get Kilo Desktop up and running on your system in just a few steps.

## System Requirements

### Minimum Requirements
- **OS**: Windows 10+, macOS 11+, or Linux (Ubuntu 20.04+)
- **RAM**: 4GB
- **Disk Space**: 500MB
- **Internet**: Required for initial setup

### Recommended
- **RAM**: 8GB or more
- **Disk Space**: 1GB or more

## Download

Visit the [Releases Page](https://github.com/moeelbadri/kilo-tauri/releases/latest) to download the latest version.

## Installation by Platform

### 🪟 Windows

#### Option 1: NSIS Installer (Recommended)
1. Download `Kilo-Desktop_x.x.x_x64-setup.exe`
2. Double-click the installer
3. Follow the installation wizard
4. Launch from Start Menu or Desktop shortcut

#### Option 2: MSI Installer
1. Download `Kilo-Desktop_x.x.x_x64_en-US.msi`
2. Double-click the MSI file
3. Complete the installation wizard
4. Find "Kilo Desktop" in your Start Menu

#### Option 3: Portable
1. Download `kilo-desktop.exe`
2. Place it in any folder
3. Double-click to run (no installation needed)

### 🍎 macOS

#### Apple Silicon (M1/M2/M3)
1. Download `Kilo-Desktop_x.x.x_aarch64.dmg`
2. Open the DMG file
3. Drag "Kilo Desktop" to Applications folder
4. Launch from Applications

> **Note**: On first launch, you may need to right-click → Open to bypass Gatekeeper.

#### Intel Macs
1. Download `Kilo-Desktop_x.x.x_x64.dmg`
2. Open the DMG file
3. Drag to Applications
4. Launch from Applications

### 🐧 Linux

#### AppImage (All Distributions)
```bash
# Download the AppImage
wget https://github.com/moeelbadri/kilo-tauri/releases/latest/download/kilo-desktop_x.x.x_amd64.AppImage

# Make it executable
chmod +x kilo-desktop_x.x.x_amd64.AppImage

# Run it
./kilo-desktop_x.x.x_amd64.AppImage
```

#### Debian/Ubuntu (.deb)
```bash
# Download the .deb package
wget https://github.com/moeelbadri/kilo-tauri/releases/latest/download/kilo-desktop_x.x.x_amd64.deb

# Install
sudo dpkg -i kilo-desktop_x.x.x_amd64.deb

# If dependencies are missing:
sudo apt-get install -f

# Launch
kilo-desktop
```

## Post-Installation

After installation:

1. **Install Kilo CLI** (if not already installed)
   ```bash
   npm install -g @kilocode/kilo
   ```

2. **Launch Kilo Desktop**
   - Open the application from your system's application launcher

3. **Continue to [Quick Start Guide](./quickstart.md)**

## Updating

### Automatic Updates
Kilo Desktop checks for updates automatically and will notify you when a new version is available.

### Manual Update
1. Download the latest version from the [Releases Page](https://github.com/moeelbadri/kilo-tauri/releases/latest)
2. Install over your existing installation
3. Your settings and workspaces will be preserved

## Uninstalling

### Windows
- **Settings** → **Apps** → **Kilo Desktop** → **Uninstall**
- Or use the uninstaller from Start Menu

### macOS
- Drag "Kilo Desktop" from Applications to Trash
- Empty Trash

### Linux
```bash
# If installed via .deb
sudo apt remove kilo-desktop

# If using AppImage
rm kilo-desktop_x.x.x_amd64.AppImage
```

## Troubleshooting

If you encounter issues:
- See [Troubleshooting Guide](./troubleshooting.md)
- [Report an Issue](https://github.com/moeelbadri/kilo-tauri/issues)

## Next Steps

- [Quick Start Guide](./quickstart.md) - Get started in 5 minutes
- [Configuration](./configuration.md) - Customize your setup
