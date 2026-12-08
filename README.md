# Kilo Desktop

A powerful desktop UI for Kilo AI coding assistant built with Tauri, Svelte 5, and Rust.

## Features

- 🖥️ **Local Mode**: Manage local `kilo serve` instances
- 🌐 **Remote Mode**: Connect to remote servers via SSH
- 🔐 **Secure Credentials**: OS keyring integration for safe storage
- 🎨 **Modern UI**: Built with Svelte 5 and contemporary design system
- ⚡ **High Performance**: Native Rust backend with Tauri

## Downloads

Get the latest release from the [Releases page](../../releases).

### Windows
- **NSIS Installer** (Recommended): `Kilo-Tauri_x.x.x_x64-setup.exe`
- **MSI Installer**: `Kilo-Tauri_x.x.x_x64_en-US.msi`
- **Portable**: `kilo-tauri.exe`

### macOS
- **DMG Installer**: `Kilo-Tauri_x.x.x_aarch64.dmg` (Apple Silicon)
- **DMG Installer**: `Kilo-Tauri_x.x.x_x64.dmg` (Intel)

### Linux
- **AppImage**: `kilo-tauri_x.x.x_amd64.AppImage`
- **Debian Package**: `kilo-tauri_x.x.x_amd64.deb`

## Development

### Prerequisites

- [Rust](https://rustup.rs/) 1.70+
- [Bun](https://bun.sh/) or Node.js 20+
- Platform-specific requirements:
  - **Windows**: Visual Studio 2022 with C++ tools
  - **macOS**: Xcode Command Line Tools
  - **Linux**: `webkit2gtk-4.1`, `libappindicator3`, `librsvg2`

### Setup

```bash
# Clone the repository
git clone https://github.com/YOUR_USERNAME/kilo-tauri.git
cd kilo-tauri

# Install dependencies
bun install

# Start development server
bun run tauri:dev
```

### Building

```bash
# Build for production
bun run tauri:build

# Output will be in:
# - Windows: src-tauri/target/x86_64-pc-windows-msvc/release/
# - macOS: src-tauri/target/release/
# - Linux: src-tauri/target/release/
```

## Architecture

```
kilo-tauri/
├── src/                    # Svelte 5 frontend
│   ├── App.svelte         # Main component
│   ├── main.ts            # Entry point
│   └── style.css          # Design system
├── src-tauri/             # Rust backend
│   ├── src/
│   │   ├── lib.rs         # Main application setup
│   │   ├── types.rs       # Core type definitions
│   │   ├── local.rs       # Local workspace manager
│   │   ├── remote.rs      # Remote server manager
│   │   ├── providers.rs   # AI provider config
│   │   ├── ipc.rs         # Tauri IPC commands
│   │   └── error.rs       # Error handling
│   └── Cargo.toml         # Rust dependencies
└── .github/
    └── workflows/
        └── release.yml    # Automated releases
```

## Creating a Release

1. Update version in `src-tauri/Cargo.toml` and `package.json`
2. Commit changes: `git commit -am "Release v1.0.0"`
3. Create and push a tag: `git tag v1.0.0 && git push origin v1.0.0`
4. GitHub Actions will automatically build and create a release

## License

MIT

## Contributing

Contributions are welcome! Please open an issue or PR.
