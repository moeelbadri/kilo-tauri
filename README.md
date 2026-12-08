<div align="center">

# 🚀 Kilo Desktop

**A powerful desktop UI for the Kilo AI coding assistant**

Built with Tauri, Svelte 5, and Rust

[![Release](https://img.shields.io/github/v/release/moeelbadri/kilo-tauri?style=flat-square)](https://github.com/moeelbadri/kilo-tauri/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/moeelbadri/kilo-tauri/test.yml?label=tests&style=flat-square)](https://github.com/moeelbadri/kilo-tauri/actions)
[![License](https://img.shields.io/github/license/moeelbadri/kilo-tauri?style=flat-square)](./LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue?style=flat-square)]()

[Download](https://github.com/moeelbadri/kilo-tauri/releases/latest) •
[Documentation](./docs/README.md) •
[Quick Start](./docs/quickstart.md) •
[Report Issue](https://github.com/moeelbadri/kilo-tauri/issues)

![Kilo Desktop Screenshot](./docs/images/screenshot.png)

</div>

---

## ✨ Features

<table>
  <tr>
    <td width="33%" align="center">
      <h3>🖥️ Local Mode</h3>
      Manage local <code>kilo serve</code> instances with automatic port detection and process management
    </td>
    <td width="33%" align="center">
      <h3>🌐 Remote Servers</h3>
      Connect to remote development servers via SSH with secure authentication
    </td>
    <td width="33%" align="center">
      <h3>🔐 Secure Storage</h3>
      OS keyring integration keeps your credentials safe with native encryption
    </td>
  </tr>
  <tr>
    <td align="center">
      <h3>🎨 Modern UI</h3>
      Clean, intuitive interface built with Svelte 5 and contemporary design principles
    </td>
    <td align="center">
      <h3>⚡ High Performance</h3>
      Native Rust backend with Tauri provides lightning-fast performance
    </td>
    <td align="center">
      <h3>✅ Fully Tested</h3>
      Comprehensive test suite with 10+ unit tests and E2E coverage
    </td>
  </tr>
</table>

## 🚀 Quick Start

### Installation

**Download the latest version for your platform:**

<table>
  <tr>
    <th>Platform</th>
    <th>Download</th>
    <th>Format</th>
  </tr>
  <tr>
    <td>🪟 Windows</td>
    <td><a href="https://github.com/moeelbadri/kilo-tauri/releases/latest">NSIS Installer</a></td>
    <td><code>.exe</code></td>
  </tr>
  <tr>
    <td>🍎 macOS (Apple Silicon)</td>
    <td><a href="https://github.com/moeelbadri/kilo-tauri/releases/latest">DMG</a></td>
    <td><code>_aarch64.dmg</code></td>
  </tr>
  <tr>
    <td>🍎 macOS (Intel)</td>
    <td><a href="https://github.com/moeelbadri/kilo-tauri/releases/latest">DMG</a></td>
    <td><code>_x64.dmg</code></td>
  </tr>
  <tr>
    <td>🐧 Linux</td>
    <td><a href="https://github.com/moeelbadri/kilo-tauri/releases/latest">AppImage / DEB</a></td>
    <td><code>.AppImage</code> / <code>.deb</code></td>
  </tr>
</table>

**[📖 Full Installation Guide →](./docs/installation.md)**

### Usage

1. **Install Kilo CLI** (if not already installed)
   ```bash
   npm install -g @kilocode/kilo
   ```

2. **Launch Kilo Desktop** from your applications

3. **Open a workspace** by clicking "+ Open Local Workspace"

4. **Start coding** with AI assistance!

**[📚 Quick Start Guide →](./docs/quickstart.md)**

## 📸 Screenshots

<div align="center">
  <img src="./docs/images/workspace-view.png" alt="Workspace View" width="45%">
  <img src="./docs/images/provider-config.png" alt="Provider Config" width="45%">
</div>

## 📚 Documentation

Comprehensive documentation is available in the [`docs/`](./docs) directory:

- **Getting Started**
  - [Installation Guide](./docs/installation.md)
  - [Quick Start](./docs/quickstart.md)
  - [Configuration](./docs/configuration.md)

- **Features**
  - [Local Workspaces](./docs/local-workspaces.md)
  - [Remote Servers](./docs/remote-servers.md)
  - [Provider Management](./docs/provider-management.md)

- **Development**
  - [Building from Source](./docs/building.md)
  - [Testing](./TESTING.md)
  - [Architecture](./docs/architecture.md)
  - [Contributing](./CONTRIBUTING.md)

- **Support**
  - [Troubleshooting](./docs/troubleshooting.md)
  - [FAQ](./docs/faq.md)

## 🛠️ Development

### Prerequisites

- [Rust](https://rustup.rs/) 1.70+
- [Node.js](https://nodejs.org/) 20+ or [Bun](https://bun.sh/)
- Platform-specific requirements:
  - **Windows**: Visual Studio 2022 with C++ tools
  - **macOS**: Xcode Command Line Tools
  - **Linux**: `webkit2gtk-4.1`, `libappindicator3`, `librsvg2`

### Setup

```bash
# Clone the repository
git clone https://github.com/moeelbadri/kilo-tauri.git
cd kilo-tauri

# Install dependencies
npm install --legacy-peer-deps

# Start development server
npm run tauri:dev
```

### Testing

```bash
# Run all tests
npm test

# Run only Rust tests
npm run test:rust

# Run only E2E tests
npm run test:e2e

# Run E2E tests with UI
npm run test:e2e:ui
```

**[📖 Full Testing Guide →](./TESTING.md)**

### Building

```bash
# Build for production
npm run tauri:build

# Outputs:
# Windows: src-tauri/target/release/bundle/
# macOS: src-tauri/target/release/bundle/
# Linux: src-tauri/target/release/bundle/
```

## 🏗️ Architecture

```
kilo-tauri/
├── src/                    # Svelte 5 frontend
│   ├── App.svelte         # Main application component
│   ├── main.ts            # Application entry point
│   └── style.css          # Global styles
│
├── src-tauri/             # Rust backend
│   ├── src/
│   │   ├── lib.rs         # Main library and app setup
│   │   ├── main.rs        # Binary entry point
│   │   ├── types.rs       # Type definitions
│   │   ├── local.rs       # Local workspace manager
│   │   ├── remote.rs      # Remote server manager
│   │   ├── providers.rs   # AI provider configuration
│   │   ├── ipc.rs         # Tauri IPC commands
│   │   └── error.rs       # Error handling
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
│
├── e2e/                   # E2E tests
│   ├── fixtures.ts        # Test fixtures
│   ├── ui.test.ts         # UI tests
│   └── workspaces.test.ts # Workspace tests
│
├── docs/                  # Documentation
└── .github/workflows/     # CI/CD pipelines
```

## 🤝 Contributing

Contributions are welcome! Here's how you can help:

1. **Report Bugs** - [Open an issue](https://github.com/moeelbadri/kilo-tauri/issues/new?template=bug_report.md)
2. **Suggest Features** - [Request a feature](https://github.com/moeelbadri/kilo-tauri/issues/new?template=feature_request.md)
3. **Submit PRs** - [Contributing Guide](./CONTRIBUTING.md)
4. **Improve Docs** - Documentation PRs are always appreciated!

### Development Workflow

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Run tests (`npm test`)
5. Commit your changes (`git commit -m 'Add amazing feature'`)
6. Push to the branch (`git push origin feature/amazing-feature`)
7. Open a Pull Request

**[📖 Full Contributing Guide →](./CONTRIBUTING.md)**

## 📋 Roadmap

- [x] Local workspace management
- [x] Secure credential storage
- [x] Modern UI with Svelte 5
- [x] Comprehensive test coverage
- [x] Cross-platform support
- [ ] Remote server connections (In Progress)
- [ ] Multiple AI provider support
- [ ] Workspace templates
- [ ] Plugin system
- [ ] Real-time collaboration
- [ ] Dark/Light theme toggle

[View full roadmap →](https://github.com/moeelbadri/kilo-tauri/issues?q=is%3Aopen+is%3Aissue+label%3Aroadmap)

## 🐛 Known Issues

See [Issues](https://github.com/moeelbadri/kilo-tauri/issues) for a list of known issues and feature requests.

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](./LICENSE) file for details.

## 🙏 Acknowledgments

- Built with [Tauri](https://tauri.app/)
- UI powered by [Svelte 5](https://svelte.dev/)
- Inspired by the [Kilo](https://github.com/kilocode) project
- Thanks to all [contributors](https://github.com/moeelbadri/kilo-tauri/graphs/contributors)

## 📊 Project Stats

![GitHub stars](https://img.shields.io/github/stars/moeelbadri/kilo-tauri?style=social)
![GitHub forks](https://img.shields.io/github/forks/moeelbadri/kilo-tauri?style=social)
![GitHub watchers](https://img.shields.io/github/watchers/moeelbadri/kilo-tauri?style=social)

---

<div align="center">

**[Website](#) • [Documentation](./docs/README.md) • [Community](#) • [Twitter](#)**

Made with ❤️ by [moeelbadri](https://github.com/moeelbadri)

</div>
