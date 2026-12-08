@echo off
REM Quick launcher for Kilo Tauri

set EXE_PATH=src-tauri\target\x86_64-pc-windows-msvc\release\kilo-tauri.exe

if exist "%EXE_PATH%" (
    echo.
    echo Starting Kilo Desktop...
    echo.
    start "" "%EXE_PATH%"
    echo Application started!
) else (
    echo.
    echo ERROR: Executable not found!
    echo.
    echo Please build the application first:
    echo   bun run tauri:build
    echo.
    echo Or run in development mode:
    echo   bun run tauri:dev
    echo.
    pause
)
