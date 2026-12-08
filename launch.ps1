#!/usr/bin/env pwsh
# Quick launcher for Kilo Tauri

$ExePath = "src-tauri\target\x86_64-pc-windows-msvc\release\kilo-tauri.exe"

if (Test-Path $ExePath) {
    Write-Host "🚀 Launching Kilo Desktop..." -ForegroundColor Cyan
    Start-Process $ExePath
    Write-Host "✅ Application started!" -ForegroundColor Green
} else {
    Write-Host "❌ Executable not found!" -ForegroundColor Red
    Write-Host ""
    Write-Host "Please build the application first:" -ForegroundColor Yellow
    Write-Host "  bun run tauri:build" -ForegroundColor White
    Write-Host ""
    Write-Host "Or run in development mode:" -ForegroundColor Yellow
    Write-Host "  bun run tauri:dev" -ForegroundColor White
}
