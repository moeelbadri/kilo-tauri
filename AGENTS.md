# Repository Guidance

## Build Rules

- **Always keep a freshly built executable at the project root**: after any code edit, run the build and ensure `kilo-tauri.exe` exists at `D:\_archive\medod\Documents\Unnamed-Site-2\rust_projects\kilo-tauri\kilo-tauri.exe`.
- Build command: `bun run tauri:build`. This compiles the frontend (`vite`), the Rust backend (`cargo`), and then copies the release binary to the project root (and `bin\`) via `script/copy-exe.mjs`.
- Do not leave the root without an updated `kilo-tauri.exe` after an edit.

## Project Layout

- `src/` — Svelte frontend (Vite).
- `src-tauri/` — Rust backend (Tauri 2). Main logic in `src-tauri/src/local.rs` spawns `kilo serve`.
- `script/copy-exe.mjs` — post-build step that copies the built exe to the project root.
- `.cargo/config.toml` (under `src-tauri`) holds build/registry settings.

## Toolchain Notes

- Windows target: `x86_64-pc-windows-msvc`.
- `rust-lld` is used as the linker for speed.
- The `cli` npm package is `@kilocode/cli` (installed globally as `kilo`), not `@kilocode/kilo`.
