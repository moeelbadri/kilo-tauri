# Building Kilo Desktop from Source

This guide will walk you through building Kilo Desktop from source code.

## Prerequisites

### Required Tools

1. **Rust** (1.70 or later)
   ```bash
   # Install Rust via rustup
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   
   # Or on Windows, download from https://rustup.rs/
   ```

2. **Node.js** (20 or later)
   ```bash
   # Using nvm (recommended)
   nvm install 20
   nvm use 20
   
   # Or download from https://nodejs.org/
   ```

3. **Git**
   ```bash
   # Verify installation
   git --version
   ```

### Platform-Specific Requirements

#### Windows
- **Visual Studio 2022** with C++ build tools
  - Download: https://visualstudio.microsoft.com/downloads/
  - Select "Desktop development with C++" workload
  - Or install Build Tools only

- **WebView2** (usually pre-installed on Windows 11)
  - Download: https://developer.microsoft.com/en-us/microsoft-edge/webview2/

#### macOS
- **Xcode Command Line Tools**
  ```bash
  xcode-select --install
  ```

#### Linux (Debian/Ubuntu)
```bash
sudo apt update
sudo apt install -y \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev \
  libappindicator3-dev \
  librsvg2-dev \
  patchelf \
  libssl-dev
```

#### Linux (Fedora)
```bash
sudo dnf install \
  gtk3-devel \
  webkit2gtk4.1-devel \
  libappindicator-gtk3-devel \
  librsvg2-devel \
  patchelf \
  openssl-devel
```

#### Linux (Arch)
```bash
sudo pacman -S \
  gtk3 \
  webkit2gtk-4.1 \
  libappindicator-gtk3 \
  librsvg \
  patchelf \
  openssl
```

## Clone the Repository

```bash
# Clone
git clone https://github.com/moeelbadri/kilo-tauri.git
cd kilo-tauri

# Or if you forked it
git clone https://github.com/YOUR-USERNAME/kilo-tauri.git
cd kilo-tauri
```

## Install Dependencies

```bash
# Install Node.js dependencies
npm install --legacy-peer-deps

# Or using Bun
bun install
```

This will install:
- Frontend dependencies (Svelte, Vite, etc.)
- Tauri CLI
- Development tools (Playwright, TypeScript, etc.)

Rust dependencies are managed by Cargo and will be downloaded automatically during the build.

## Development Build

### Start Development Server

```bash
npm run tauri:dev
```

This will:
1. Build the Rust backend in debug mode
2. Start the Vite development server
3. Launch the application with hot-reload enabled

**Hot Reload:**
- Frontend changes (Svelte, CSS, TS) reload automatically
- Rust changes require restarting the app

### Development Features

- **DevTools**: Press `F12` to open Chrome DevTools
- **Console**: View logs in both app and terminal
- **Fast Iteration**: Frontend changes are instant

## Production Build

### Build for Your Platform

```bash
npm run tauri:build
```

This will:
1. Compile TypeScript and bundle frontend
2. Build Rust in release mode with optimizations
3. Create platform-specific installers

**Build Output Locations:**

#### Windows
```
src-tauri/target/release/bundle/
├── nsis/          # NSIS installer (.exe)
├── msi/           # MSI installer (.msi)
└── kilo-tauri.exe # Portable executable
```

#### macOS
```
src-tauri/target/release/bundle/
├── dmg/           # DMG installer
└── macos/         # .app bundle
```

#### Linux
```
src-tauri/target/release/bundle/
├── deb/           # Debian package (.deb)
├── appimage/      # AppImage (.AppImage)
└── rpm/           # RPM package (if configured)
```

### Build Options

**Release with debugging symbols:**
```bash
cargo build --release --features devtools
npm run tauri build
```

**Optimized binary size:**
```bash
# Edit src-tauri/Cargo.toml
[profile.release]
opt-level = "z"  # Optimize for size
lto = true       # Link-time optimization
codegen-units = 1
strip = true     # Strip symbols
```

## Running Tests

Before building, ensure all tests pass:

```bash
# Run all tests
npm test

# Or separately
npm run test:rust  # Rust unit tests
npm run test:e2e   # E2E tests

# Pre-release checks
./pre-release.ps1  # Windows
./pre-release.sh   # Unix/Mac (create this script)
```

## Cross-Compilation

### Building for Different Targets

#### From macOS to build for both architectures:
```bash
# Install targets
rustup target add aarch64-apple-darwin
rustup target add x86_64-apple-darwin

# Build for Apple Silicon
npm run tauri build -- --target aarch64-apple-darwin

# Build for Intel
npm run tauri build -- --target x86_64-apple-darwin

# Build universal binary
npm run tauri build -- --target universal-apple-darwin
```

#### From Linux to build for different distributions:
```bash
# Build AppImage (most compatible)
npm run tauri build -- --target appimage

# Build DEB
npm run tauri build -- --target deb

# Build RPM
npm run tauri build -- --target rpm
```

## Troubleshooting Build Issues

### Rust compilation errors

```bash
# Update Rust
rustup update

# Clean build
cd src-tauri
cargo clean
cd ..
npm run tauri:build
```

### Node.js dependency issues

```bash
# Clean install
rm -rf node_modules package-lock.json
npm install --legacy-peer-deps
```

### Platform-specific issues

#### Windows: "link.exe not found"
- Install Visual Studio C++ Build Tools
- Restart terminal after installation

#### macOS: "xcrun: error"
- Run `xcode-select --install`
- Accept Xcode license: `sudo xcodebuild -license accept`

#### Linux: "webkit2gtk not found"
- Install system dependencies (see Platform-Specific Requirements)
- Verify with `pkg-config --modversion webkit2gtk-4.1`

### Tauri CLI issues

```bash
# Reinstall Tauri CLI
npm install -D @tauri-apps/cli@latest
```

## Optimizing Build Performance

### Faster Rust Compilation

```bash
# Install sccache (compilation caching)
cargo install sccache

# Configure in ~/.cargo/config.toml
[build]
rustc-wrapper = "/path/to/sccache"
```

### Parallel Compilation

```bash
# Use all CPU cores
export CARGO_BUILD_JOBS=$(nproc)  # Linux/Mac
$env:CARGO_BUILD_JOBS=$env:NUMBER_OF_PROCESSORS  # Windows PowerShell
```

### Faster Frontend Builds

```bash
# Use Bun instead of npm (much faster)
bun install
bun run tauri:build
```

## Development Tips

### Useful Commands

```bash
# Format code
cargo fmt                    # Rust
npm run format              # TypeScript/Svelte

# Lint
cargo clippy                # Rust
npm run lint                # TypeScript/Svelte

# Check without building
cargo check                 # Fast check

# Watch mode
cargo watch -x check        # Auto-check on changes
```

### IDE Setup

**VS Code (Recommended):**
- Install "rust-analyzer" extension
- Install "Svelte for VS Code" extension
- Install "Tauri" extension

**Other IDEs:**
- IntelliJ IDEA with Rust plugin
- Sublime Text with Rust Enhanced
- Vim with rust.vim

## Debugging

### Debug Rust Backend

```bash
# With lldb (macOS/Linux)
rust-lldb target/debug/kilo-tauri

# With gdb (Linux)
rust-gdb target/debug/kilo-tauri

# With Visual Studio (Windows)
# Open target/debug/kilo-tauri.exe in Visual Studio
```

### Debug Frontend

- Open DevTools (F12)
- Use browser debugging tools
- Check console for errors

### Enable Debug Logs

```bash
# Windows
$env:RUST_LOG="debug"
npm run tauri:dev

# Unix/Mac
RUST_LOG=debug npm run tauri:dev
```

## CI/CD Build

The project includes GitHub Actions workflows:

- `.github/workflows/test.yml` - Run tests
- `.github/workflows/release.yml` - Build releases

Builds are triggered automatically on:
- Push to main/develop
- Pull requests
- Version tags (for releases)

## Next Steps

After building:

1. Test the application thoroughly
2. Run the full test suite
3. Create an issue or PR if you find bugs
4. Read the [Contributing Guide](../CONTRIBUTING.md)

## Resources

- [Tauri Documentation](https://tauri.app/v1/guides/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Svelte Tutorial](https://svelte.dev/tutorial)
- [Project Architecture](./architecture.md)

## Need Help?

- 💬 [Ask in Discussions](https://github.com/moeelbadri/kilo-tauri/discussions)
- 🐛 [Report Build Issues](https://github.com/moeelbadri/kilo-tauri/issues/new?template=bug_report.md)
- 📧 Check existing [build-related issues](https://github.com/moeelbadri/kilo-tauri/issues?q=is%3Aissue+label%3Abuild)
