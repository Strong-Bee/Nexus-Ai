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
| **Model settings** | llama server host/port/executable; context size, temperature, top-p, top-k, repeat penalty |
| **Providers** | Default base URL, request timeout (full manager in Phase 3) |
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