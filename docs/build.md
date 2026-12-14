# Windows Build & Distribution (Phase 8)

Primary target: Windows 10 / 11 (x64).

## Prerequisites

- Rust (stable, MSVC toolchain) + Visual Studio Build Tools (C++)
- Node.js 18+
- WebView2 runtime (bundled with Windows 11; installer can also bootstrap it)
- (optional) `llama-server.exe` + a GGUF model for local inference

## Build

```bash
npm install
npm run tauri build
```

This runs the frontend build (`npm run build`) then compiles the Rust backend in
release mode (LTO, `strip`) and produces installers under:

```
src-tauri/target/release/bundle/
├── nsis/NEXUS AI Desktop_<version>_x64-setup.exe   # NSIS installer
└── msi/NEXUS AI Desktop_<version>_x64_en-US.msi    # WiX MSI (if tooling available)
```

The portable executable is `src-tauri/target/release/nexus-ai.exe`.

## Bundle configuration (`src-tauri/tauri.conf.json`)

- `productName`: "NEXUS AI Desktop"
- `identifier`: `com.nexusai.desktop`
- `bundle.targets`: `all` (NSIS + MSI on Windows)
- Icons generated from `public/nexus-ai-icon.svg` via `tauri icon`.

## Runtime dependencies

- **No Docker**, **no Electron**.
- llama.cpp is an **optional** external executable: auto-detected from settings →
  PATH → common install dirs. Users can point to it in Settings.
- Models are user-supplied (Hugging Face / Local AI Zone downloader or manual
  import) and stored in the configurable models folder.

## Uninstall

Use Windows "Add or remove programs" (NSIS/MSI) — removes the app; user data in
`%APPDATA%\com.nexusai.desktop` can be removed manually if desired.

## Release checklist

- [x] Frontend production build
- [x] Rust release build (LTO, strip)
- [x] NSIS/MSI bundle configured
- [x] App icon + version metadata
- [x] Installer documentation (this file)
- [ ] Code signing certificate (optional, for distribution)
- [ ] Auto-update feed (future)

## Notes

The release build is heavy (LTO). For iterating, use `npm run tauri dev`.