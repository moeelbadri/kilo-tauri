# Quick Start Guide

Get up and running with Kilo Desktop in 5 minutes!

## Prerequisites

- Kilo Desktop installed ([Installation Guide](./installation.md))
- Node.js and npm installed
- A code project to work on

## Step 1: Install Kilo CLI

If you haven't already, install the Kilo CLI globally:

```bash
npm install -g @kilocode/kilo
```

Verify installation:
```bash
kilo --version
```

## Step 2: Launch Kilo Desktop

Open Kilo Desktop from your system's application launcher.

You should see the welcome screen with:
- 🚀 Kilo Desktop header
- Workspaces section
- Feature cards (Local Mode, Remote Servers, Secure Storage)

## Step 3: Open a Workspace

### Method 1: Open Local Workspace

1. Click the **"+ Open Local Workspace"** button
2. Select your project folder in the file picker
3. Kilo Desktop will start a local `kilo serve` instance
4. You'll see your workspace appear in the list with:
   - 📁 Project path
   - Status indicator (Ready/Starting/Error)
   - Port number

### Method 2: Use Existing Kilo Server

If you already have `kilo serve` running:
1. Note the port number (e.g., `http://localhost:3000`)
2. Access it through your browser or Kilo SDK

## Step 4: Start Coding

Once your workspace is open:

1. **Via Browser**: Navigate to the displayed port (e.g., `http://localhost:3456`)
2. **Via SDK**: Use the `@kilocode/sdk` in your application
3. **Via CLI**: Use `kilo` commands in your terminal

## Common Workflows

### Opening Multiple Workspaces

You can manage multiple projects simultaneously:

```
1. Click "Open Local Workspace"
2. Select Project A
3. Wait for "Ready" status
4. Click "Open Local Workspace" again
5. Select Project B
```

Each workspace runs independently on its own port.

### Closing a Workspace

To close a workspace:
1. Find the workspace in the list
2. Click the close button (×)
3. The kilo serve process will terminate

> **Note**: This feature is coming soon in the UI. Currently, workspaces close when you quit the app.

## Example: First Session

Let's walk through a complete example:

```bash
# 1. Create a new project
mkdir my-app
cd my-app
npm init -y

# 2. Install dependencies
npm install express

# 3. Create a simple app
echo "const express = require('express');
const app = express();
app.get('/', (req, res) => res.send('Hello World'));
app.listen(3000);" > index.js

# 4. Open Kilo Desktop
# 5. Click "Open Local Workspace"
# 6. Select the my-app folder
# 7. Wait for "Ready" status
# 8. Start coding with AI assistance!
```

## Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl/Cmd + O` | Open workspace |
| `Ctrl/Cmd + W` | Close workspace |
| `Ctrl/Cmd + R` | Refresh workspace list |
| `Ctrl/Cmd + Q` | Quit application |

## Understanding the Interface

### Main Window

```
┌──────────────────────────────────────┐
│  🚀 Kilo Desktop                     │
│  AI-Powered Coding Assistant         │
├──────────────────────────────────────┤
│  Workspaces                          │
│  ┌────────────────────────────────┐  │
│  │ + Open Local Workspace         │  │
│  └────────────────────────────────┘  │
│                                      │
│  📁 C:\projects\my-app               │
│     Status: Ready                    │
│     Port: 3456                       │
├──────────────────────────────────────┤
│  💻 Local Mode    🌐 Remote Servers │
│  🔐 Secure Storage                   │
└──────────────────────────────────────┘
```

### Status Indicators

- **Starting**: 🔵 Kilo server is launching
- **Ready**: ✅ Workspace is active and ready
- **Error**: ❌ Failed to start (see error message)
- **Closed**: ⚫ Workspace has been closed

## Next Steps

Now that you're up and running:

- 📖 [Learn about Local Workspaces](./local-workspaces.md)
- 🌐 [Connect to Remote Servers](./remote-servers.md)
- ⚙️ [Configure Your Setup](./configuration.md)
- 🤖 [Set Up AI Providers](./provider-management.md)

## Troubleshooting Quick Fixes

### "kilo executable not found"
```bash
# Install kilo globally
npm install -g @kilocode/kilo

# Verify installation
which kilo  # Unix/Mac
where kilo  # Windows
```

### Workspace won't open
1. Check that the folder exists
2. Ensure you have read/write permissions
3. Try a different folder
4. Check the error message in red

### Port already in use
- Close other kilo instances
- Or let Kilo Desktop assign a random port automatically

## Need Help?

- 📚 [Full Documentation](./README.md)
- 🐛 [Report Issues](https://github.com/moeelbadri/kilo-tauri/issues)
- 💬 [Ask Questions](https://github.com/moeelbadri/kilo-tauri/discussions)
