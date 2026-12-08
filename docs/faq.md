# Frequently Asked Questions (FAQ)

## General Questions

### What is Kilo Desktop?

Kilo Desktop is a native desktop application that provides a graphical interface for managing Kilo AI coding assistant instances. It's built with Tauri (Rust + WebView) for high performance and low resource usage.

### Is it free?

Yes, Kilo Desktop is free and open source under the MIT license.

### What platforms are supported?

- Windows 10 and later
- macOS 11 (Big Sur) and later (Intel and Apple Silicon)
- Linux (Ubuntu 20.04+, Debian 11+, and other modern distributions)

### How is this different from using Kilo CLI directly?

Kilo Desktop provides:
- Graphical workspace management
- Easy start/stop of kilo serve instances
- Visual status monitoring
- Secure credential storage
- Multiple workspace management
- Future features like templates and remote connections

## Installation

### Do I need to install Kilo CLI separately?

Yes, Kilo Desktop requires the Kilo CLI to function. Install it with:
```bash
npm install -g @kilocode/kilo
```

### Why does Windows show a SmartScreen warning?

This is normal for new applications. The app is safe - the warning appears because we're a new publisher. Click "More info" then "Run anyway".

### Can I use a portable version?

Yes, Windows users can download the portable `.exe` that doesn't require installation.

### How do I update to a new version?

Kilo Desktop will notify you when updates are available. You can also manually download the latest version from the [Releases page](https://github.com/moeelbadri/kilo-tauri/releases).

## Usage

### How do I open multiple workspaces?

Click "Open Local Workspace" multiple times to open different projects. Each runs on its own port.

### Where are my workspaces saved?

Workspace configurations are stored in:
- Windows: `%APPDATA%\kilo-desktop\`
- macOS: `~/Library/Application Support/kilo-desktop/`
- Linux: `~/.config/kilo-desktop/`

### Can I use my existing kilo configuration?

Yes, Kilo Desktop can import providers from your local kilo installation.

### How do I close a workspace?

Currently, workspaces close when you quit the application. A close button in the UI is coming in a future update.

### What ports does Kilo Desktop use?

Each workspace is assigned a random available port (typically in the range 3000-65535). The port is displayed in the workspace list.

## Troubleshooting

### "kilo executable not found" error

Install the Kilo CLI:
```bash
npm install -g @kilocode/kilo
```

Verify installation:
```bash
kilo --version
```

### Workspace won't start

Check:
1. Kilo CLI is installed
2. You have permissions to the folder
3. The path exists
4. No other process is using the same port

### High CPU/Memory usage

Each workspace consumes resources. Close unused workspaces to reduce usage. If a single workspace uses excessive resources, check the kilo serve logs.

### App won't launch

Try:
1. Check if already running in system tray
2. Restart your computer
3. Reinstall the application
4. Check the logs (see Troubleshooting Guide)

### Where are the logs?

- Windows: `%APPDATA%\kilo-desktop\logs\`
- macOS: `~/Library/Logs/kilo-desktop/`
- Linux: `~/.local/share/kilo-desktop/logs/`

## Features

### Can I connect to remote servers?

Remote server support is under development and will be available in a future release.

### Can I customize the UI theme?

Theme customization is planned for a future release. Currently, the app uses a dark theme.

### Can I use different AI providers?

Yes, provider management is built in. You can configure multiple AI providers with secure credential storage.

### Does it support VS Code integration?

Kilo Desktop manages kilo serve instances which can be accessed by any client, including VS Code extensions.

## Development

### Can I contribute?

Yes! Contributions are welcome. See the [Contributing Guide](../CONTRIBUTING.md) for details.

### How do I build from source?

See the [Building Guide](./building.md) for complete instructions.

### Where can I report bugs?

Report bugs on [GitHub Issues](https://github.com/moeelbadri/kilo-tauri/issues/new?template=bug_report.md).

### How can I request features?

Submit feature requests on [GitHub Issues](https://github.com/moeelbadri/kilo-tauri/issues/new?template=feature_request.md).

## Security

### Is my data secure?

Yes:
- Credentials are stored in OS keyring (Windows Credential Manager, macOS Keychain, Linux Secret Service)
- API keys are never stored in plain text
- Local communication uses HTTP Basic Auth
- Code and configurations stay on your machine

### Where are API keys stored?

API keys are stored securely in your operating system's credential manager, not in configuration files.

### Can I export my configuration?

Configuration export/import is planned for a future release.

## Comparison

### Kilo Desktop vs Kilo CLI

| Feature | CLI | Desktop |
|---------|-----|---------|
| Start server | ✅ | ✅ |
| GUI | ❌ | ✅ |
| Multi-workspace | Manual | ✅ |
| Credential management | Manual | ✅ Secure |
| Remote connections | ✅ | 🚧 Coming |
| Resource usage | Lower | Moderate |
| Learning curve | Steeper | Easier |

### Kilo Desktop vs Web UI

Kilo Desktop is a native application, while web UIs run in browsers. Desktop provides:
- Native OS integration
- Better performance
- Secure credential storage
- Offline capability
- System tray integration

## Roadmap

### What features are planned?

See the [GitHub Roadmap](https://github.com/moeelbadri/kilo-tauri/issues?q=is%3Aopen+is%3Aissue+label%3Aroadmap) for upcoming features.

### When will remote connections be available?

Remote connection support is under active development. Follow the GitHub repository for updates.

### Can I vote on features?

Yes! Add a 👍 reaction to feature requests you'd like to see implemented.

## Still Have Questions?

- 📚 Check the [Documentation](./README.md)
- 💬 Ask in [Discussions](https://github.com/moeelbadri/kilo-tauri/discussions)
- 🐛 Report in [Issues](https://github.com/moeelbadri/kilo-tauri/issues)
