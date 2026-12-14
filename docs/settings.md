# Settings

The Settings page (`src/features/settings/SettingsPage.tsx`) provides 12 sections.
All values persist to the `user_settings` table (SQLite) through the
`get_settings` / `set_settings` commands.

## Sections

| Section | Key settings |
|---------|--------------|
| **General** | Application name/version/runtime/data dir; auto-start server; auto-connect MCP |
| **Appearance** | Theme (dark / light / system) with live preview; reduce motion |
| **Language** | Display language (en, id, es, fr, de, ja, zh) |
| **Model settings** | **Models directory** (configurable via folder picker, any location), llama server host/port/executable; context size, temperature, top-p, top-k, repeat penalty |
| **Providers** | Preset endpoints (OpenAI/OpenRouter/Ollama/LM Studio/llama.cpp), base URL, request timeout, **Test connection** button (probes `/v1/models`, shows latency + model count) |
| **MCP** | Require tool approval, auto-reconnect, tool timeout (client in Phase 4) |
| **Agents** | Max iterations, default permission, allow autonomous (engine in Phase 5) |
| **API server** | Enable server, port, require API key, CORS; localhost-only warning |
| **Hardware** | Hardware profile (low-end / balanced / performance), GPU layers, CPU threads, batch size |
| **Storage** | DB info; export/import/clear (Phase 8) |
| **Security** | Tool approval, filesystem sandbox, audit log, secrets note |
| **Diagnostics** | Backend health check, log level, system monitoring |

## Persistence & UX

- **Store**: `src/stores/settingsStore.ts` (Zustand).
  - `load()` fetches all settings once (skipped if already loaded).
  - `set(key, value)` updates locally and marks the key **dirty**.
  - `save()` bulk-persists only dirty keys via `set_settings`.
- **Unsaved-change indicator** in the header shows the count; the Save button
  is disabled when nothing changed.
- **Theme** applies immediately on change (`applyTheme`) by toggling the
  `.light` class on `<html>`; the saved theme is re-applied at app startup.

## Theme

The dark palette is defined in `@theme` (`src/styles.css`). The `.light`
block overrides the same CSS variables, so every Tailwind `bg-*`/`text-*`
utility that references a theme token recolors automatically.

## Seeded defaults

New keys are seeded by migrations `0002_seed_settings.sql` and
`0003_more_settings.sql`, guaranteeing dropdowns and toggles render with a
sensible initial value before the user changes anything.

## Provider connection test

The **Providers → Connection test** panel calls the `test_provider_connection`
Rust command (`src-tauri/src/commands/providers.rs`). It:

1. Validates the base URL (`http://` / `https://`).
2. Probes `…/v1/models` then `…/models` (skips to the next on 404/405).
3. Sends an `Authorization: Bearer <key>` header only when a key is supplied.
4. Reports `ok`, HTTP status, latency (ms), and discovered model count.

The API key typed in the panel is transient (component state only); it is not
persisted and never written to the database.

## Model storage location

The models folder is fully user-configurable and can point anywhere on disk:

- **Settings → Model settings → Models directory** — type a path, click
  **Browse…** for a native folder picker (`@tauri-apps/plugin-dialog`), or use
  **Use default location** to switch to `<appDataDir>/models`.
- The value is stored under the `models.directory` setting and remembered across
  restarts.
- **Model Library** pre-fills its scan box with this folder and adds a **Browse…**
  button; picking/scanning updates `models.directory` automatically.

The default location is created on demand by the `default_models_directory`
command (returns `<appDataDir>/models`). Nothing is downloaded automatically.