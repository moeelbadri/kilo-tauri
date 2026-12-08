#!/usr/bin/env pwsh
# Release script for Kilo Tauri
# Usage: .\release.ps1 1.0.0

param(
    [Parameter(Mandatory=$true)]
    [string]$Version
)

# Validate version format
if ($Version -notmatch '^\d+\.\d+\.\d+$') {
    Write-Error "Version must be in format: x.y.z (e.g., 1.0.0)"
    exit 1
}

$TagName = "v$Version"

Write-Host "🚀 Preparing release $TagName..." -ForegroundColor Cyan

# Check if git repo is clean
$status = git status --porcelain
if ($status) {
    Write-Error "Git working directory is not clean. Commit or stash changes first."
    exit 1
}

# Update version in Cargo.toml
Write-Host "📝 Updating version in Cargo.toml..." -ForegroundColor Yellow
$cargoPath = "src-tauri\Cargo.toml"
$cargo = Get-Content $cargoPath -Raw
$cargo = $cargo -replace 'version = "\d+\.\d+\.\d+"', "version = `"$Version`""
Set-Content $cargoPath $cargo

# Update version in package.json
Write-Host "📝 Updating version in package.json..." -ForegroundColor Yellow
$packagePath = "package.json"
$package = Get-Content $packagePath -Raw
$package = $package -replace '"version": "\d+\.\d+\.\d+"', "`"version`": `"$Version`""
Set-Content $packagePath $package

# Update version in tauri.conf.json
Write-Host "📝 Updating version in tauri.conf.json..." -ForegroundColor Yellow
$tauriConfPath = "src-tauri\tauri.conf.json"
$tauriConf = Get-Content $tauriConfPath -Raw
$tauriConf = $tauriConf -replace '"version": "\d+\.\d+\.\d+"', "`"version`": `"$Version`""
Set-Content $tauriConfPath $tauriConf

# Commit changes
Write-Host "💾 Committing version bump..." -ForegroundColor Yellow
git add src-tauri/Cargo.toml package.json src-tauri/tauri.conf.json
git commit -m "Release $TagName"

# Create tag
Write-Host "🏷️  Creating tag $TagName..." -ForegroundColor Yellow
git tag -a $TagName -m "Release $TagName"

Write-Host ""
Write-Host "✅ Release $TagName prepared!" -ForegroundColor Green
Write-Host ""
Write-Host "Next steps:" -ForegroundColor Cyan
Write-Host "  1. Review the changes: git show"
Write-Host "  2. Push to GitHub: git push && git push origin $TagName"
Write-Host "  3. GitHub Actions will automatically build and create the release"
Write-Host ""
