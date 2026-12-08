# Troubleshooting Guide

Common issues and their solutions.

## Installation Issues

### Windows: "Windows protected your PC"

**Problem**: SmartScreen warning on first run

**Solution**:
1. Click "More info"
2. Click "Run anyway"
3. This only happens on first launch

### macOS: "App can't be opened because it is from an unidentified developer"

**Solution**:
1. Right-click the app
2. Select "Open"
3. Click "Open" in the dialog
4. App will now open normally

### Linux: AppImage won't run

**Solution**:
```bash
# Make executable
chmod +x kilo-desktop_*.AppImage

# Install FUSE if needed
sudo apt install libfuse2

# Run
./kilo-desktop_*.AppImage
```

## Workspace Issues

### "kilo executable not found"

**Problem**: Kilo CLI is not installed or not in PATH

**Solution 1** - Install Kilo:
```bash
npm install -g @kilocode/kilo
```

**Solution 2** - Verify PATH:
```bash
# Check if kilo is accessible
which kilo    # Unix/Mac
where kilo    # Windows

# If not found, check npm global path
npm config get prefix
```

**Solution 3** - Use npx (automatic):
Kilo Desktop will automatically use `npx @kilocode/kilo` as a fallback

### Workspace fails to start

**Symptoms**: Error message after clicking "Open Local Workspace"

**Check**:
1. **Permissions**: Ensure you have read/write access to the folder
2. **Path**: Verify the folder path exists
3. **Ports**: Check if port is already in use
4. **Logs**: Look for detailed error messages in the app

**Solution**:
```bash
# Test manually
cd /path/to/your/project
kilo serve --port 3456

# If this works but the app doesn't, report an issue
```

### Port already in use

**Problem**: "Address already in use" or similar error

**Solution**:
```bash
# Find what's using the port (Unix/Mac)
lsof -i :3456

# Find what's using the port (Windows)
netstat -ano | findstr :3456

# Kill the process or close other kilo instances
```

### Multiple workspaces interfering

**Solution**:
- Each workspace uses a different port automatically
- If issues persist, close all workspaces and reopen one at a time

## Performance Issues

### App is slow to start

**Causes**:
- Large number of files in workspace
- Slow disk I/O
- Antivirus scanning

**Solution**:
1. Exclude the workspace folder from antivirus
2. Use SSD instead of HDD if possible
3. Close unnecessary workspaces

### High CPU usage

**Check**:
```bash
# Check if kilo serve is consuming resources
top         # Unix/Mac
taskmgr     # Windows
```

**Solution**:
- Close unused workspaces
- Check kilo serve logs for errors
- Update to latest version

### High memory usage

**Normal**: Each workspace consumes 100-300MB

**Solution if excessive**:
1. Close unused workspaces
2. Restart the application
3. Check for memory leaks and report

## Network Issues

### Can't access workspace on localhost

**Problem**: Browser shows connection refused on the workspace port

**Check**:
1. Workspace status shows "Ready"
2. Port number is correct
3. Firewall isn't blocking the port

**Solution**:
```bash
# Test the connection
curl http://localhost:3456

# Check firewall (Windows)
netsh advfirewall firewall show rule name=all

# Check firewall (macOS)
/usr/libexec/ApplicationFirewall/socketfilterfw --getglobalstate
```

### Remote server connection fails

**Coming soon**: Remote server functionality is under development

## UI Issues

### Window doesn't open

**Solution**:
1. Check if already running in system tray
2. Kill process and restart:
```bash
# Unix/Mac
pkill -f kilo-desktop

# Windows
taskkill /F /IM kilo-desktop.exe
```

### UI is blank or frozen

**Solution**:
1. Force quit: `Ctrl+Q` / `Cmd+Q`
2. Restart the application
3. If persists, clear cache:
   - Windows: `%APPDATA%\kilo-desktop`
   - macOS: `~/Library/Application Support/kilo-desktop`
   - Linux: `~/.config/kilo-desktop`

### Text is too small/large

**Solution**:
1. Use system zoom: `Ctrl/Cmd +` or `Ctrl/Cmd -`
2. Or adjust system display scaling

## Data Issues

### Lost workspace configuration

**Location of config files**:
- Windows: `%APPDATA%\kilo-desktop\`
- macOS: `~/Library/Application Support/kilo-desktop/`
- Linux: `~/.config/kilo-desktop/`

**Recovery**:
- Config is stored in `config.json`
- Workspace data in `workspaces.db`
- These can be backed up manually

### Provider settings not saved

**Check**:
1. Credentials are stored in system keyring
2. Windows: Credential Manager
3. macOS: Keychain
4. Linux: Secret Service / gnome-keyring

**Solution**:
```bash
# Verify keyring access (Linux)
secret-tool lookup service kilo-desktop
```

## Error Messages

### "Failed to spawn kilo serve process"

**Meaning**: Couldn't start the kilo CLI

**Solutions**:
1. Install kilo: `npm install -g @kilocode/kilo`
2. Check PATH
3. Try running manually: `kilo serve`

### "Failed to extract port from kilo serve output"

**Meaning**: Kilo started but we couldn't detect the port

**Solution**:
1. Check kilo CLI version: `kilo --version`
2. Update kilo: `npm update -g @kilocode/kilo`
3. Report issue with output from: `kilo serve --port 0`

### "Workspace already exists"

**Meaning**: This folder is already open

**Solution**:
- Close the existing workspace first
- Or open a different folder

## Logging and Debugging

### Enable debug logs

**Windows**:
```powershell
$env:RUST_LOG="debug"
kilo-desktop.exe
```

**Unix/Mac**:
```bash
RUST_LOG=debug ./kilo-desktop
```

### View logs

**Location**:
- Windows: `%APPDATA%\kilo-desktop\logs\`
- macOS: `~/Library/Logs/kilo-desktop/`
- Linux: `~/.local/share/kilo-desktop/logs/`

**View real-time**:
```bash
# Unix/Mac
tail -f ~/.local/share/kilo-desktop/logs/app.log

# Windows
Get-Content $env:APPDATA\kilo-desktop\logs\app.log -Wait
```

## Still Need Help?

If your issue isn't listed here:

1. **Check existing issues**: [GitHub Issues](https://github.com/moeelbadri/kilo-tauri/issues)
2. **Search discussions**: [GitHub Discussions](https://github.com/moeelbadri/kilo-tauri/discussions)
3. **Create new issue**: [New Issue](https://github.com/moeelbadri/kilo-tauri/issues/new)

### When reporting an issue, include:
- Operating system and version
- Kilo Desktop version
- Kilo CLI version (`kilo --version`)
- Steps to reproduce
- Error messages
- Relevant logs

## Quick Reference

| Issue | Quick Fix |
|-------|-----------|
| Won't install | Check system requirements |
| Won't start | Check if already running |
| kilo not found | `npm install -g @kilocode/kilo` |
| Port in use | Close other kilo instances |
| High CPU | Close unused workspaces |
| Can't connect | Check firewall settings |
| Lost settings | Check config folder |
| Blank window | Restart application |

## Community Support

- 💬 [Discord Server](#) (Coming soon)
- 🐦 [Twitter](#) (Coming soon)
- 📧 [Email Support](#) (Coming soon)
