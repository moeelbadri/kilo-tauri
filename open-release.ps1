#!/usr/bin/env pwsh
# Open the folder containing the built executables

$ReleasePath = "src-tauri\target\x86_64-pc-windows-msvc\release"
$BundlePath = "$ReleasePath\bundle"

if (Test-Path $ReleasePath) {
    Write-Host "📂 Opening release folder..." -ForegroundColor Cyan
    explorer $ReleasePath
    
    if (Test-Path $BundlePath) {
        Write-Host "📦 Opening installers folder..." -ForegroundColor Cyan
        explorer $BundlePath
    }
    
    Write-Host ""
    Write-Host "Files available:" -ForegroundColor Green
    
    if (Test-Path "$ReleasePath\kilo-tauri.exe") {
        $size = [math]::Round((Get-Item "$ReleasePath\kilo-tauri.exe").Length/1MB,2)
        Write-Host "  ✓ Standalone EXE: $size MB" -ForegroundColor White
    }
    
    if (Test-Path "$BundlePath\nsis") {
        $nsisFiles = Get-ChildItem "$BundlePath\nsis" -Filter "*.exe"
        foreach ($file in $nsisFiles) {
            $size = [math]::Round($file.Length/1MB,2)
            Write-Host "  ✓ NSIS Installer: $size MB" -ForegroundColor White
        }
    }
    
    if (Test-Path "$BundlePath\msi") {
        $msiFiles = Get-ChildItem "$BundlePath\msi" -Filter "*.msi"
        foreach ($file in $msiFiles) {
            $size = [math]::Round($file.Length/1MB,2)
            Write-Host "  ✓ MSI Installer: $size MB" -ForegroundColor White
        }
    }
} else {
    Write-Host "❌ Build not found!" -ForegroundColor Red
    Write-Host ""
    Write-Host "Please build the application first:" -ForegroundColor Yellow
    Write-Host "  bun run tauri:build" -ForegroundColor White
}
