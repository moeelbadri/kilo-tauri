# Setting Up GitHub Releases

## Step 1: Create GitHub Repository

1. Go to [GitHub](https://github.com/new)
2. Create a new repository named `kilo-tauri`
3. **Don't** initialize with README (we already have one)

## Step 2: Push to GitHub

```bash
# Add your GitHub repository as remote
git remote add origin https://github.com/YOUR_USERNAME/kilo-tauri.git

# Push the code
git push -u origin master
```

## Step 3: Create Your First Release

### Option A: Using the Release Script (Recommended)

```powershell
# Run the release script with your version
.\release.ps1 1.0.0

# Then push
git push && git push --tags
```

### Option B: Manual Release

```bash
# Update versions in:
# - package.json
# - src-tauri/Cargo.toml
# - src-tauri/tauri.conf.json

# Commit and tag
git add .
git commit -m "Release v1.0.0"
git tag v1.0.0

# Push
git push && git push origin v1.0.0
```

## Step 4: Wait for GitHub Actions

1. Go to your repository's **Actions** tab
2. Watch the build progress (takes ~10-15 minutes)
3. When complete, go to **Releases** tab
4. Edit the draft release and publish it

## What Gets Built

The GitHub Action will automatically build:

- **Windows**: `.exe` (portable), `.msi` installer, NSIS installer
- **macOS**: `.dmg` for Apple Silicon and Intel
- **Linux**: `.AppImage` and `.deb` packages

## Troubleshooting

### "Workflow does not have permissions"
Add these permissions in your repo:
1. Settings → Actions → General
2. Workflow permissions → Read and write permissions
3. Save

### macOS code signing (Optional)
For signed macOS builds, add these secrets:
- `APPLE_CERTIFICATE`
- `APPLE_CERTIFICATE_PASSWORD`
- `APPLE_ID`
- `APPLE_PASSWORD`
- `APPLE_TEAM_ID`

See [Tauri's signing guide](https://tauri.app/v1/guides/distribution/sign-macos/)

## Future Releases

Just run:
```powershell
.\release.ps1 1.1.0  # or whatever version
git push && git push --tags
```

GitHub Actions handles the rest!
