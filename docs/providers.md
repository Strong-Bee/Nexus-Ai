# Providers (Phase 3)

Manage local and cloud AI providers. Everything is OpenAI-compatible over HTTP.

## Backend

- **Table**: `providers` (id, name, kind, provider_type, base_url, api_key_ref,
  enabled, is_default, config). Seeded with local llama.cpp (default), Ollama
  and LM Studio (migration `0008_providers.sql`).
- **Secure keys**: `security/secrets.rs` stores API keys in the **OS credential
  store** (Windows Credential Manager via the `keyring` crate), keyed as
  `provider:<id>` — never in the database.
- **Commands** (`commands/providers.rs`):
  `create_provider`, `list_providers`, `get_provider`, `update_provider`,
  `delete_provider`, `set_default_provider`, `toggle_provider`,
  `has_provider_key`, `set_provider_key`, `test_saved_provider`,
  `test_provider_connection`.
- **Chat** (`commands/inference.rs`): `chat_send` accepts `provider_id`; when
  present it uses the provider's `base_url` + stored key + model (falling back
  to a `config.model` in the provider JSON). Otherwise the local llama.cpp
  settings are used.

## Frontend

- **Providers view** (`features/providers/ProvidersPage.tsx`): provider cards
  with type, base URL, default badge, enable toggle, **Test**, edit and delete;
  a slide-over editor with type presets (OpenAI/Anthropic/Gemini/OpenRouter/
  llama.cpp/Ollama/LM Studio/custom), base URL, API key (stored securely),
  enable and default toggles, and an inline connection test.
- **Composer**: a **Provider** dropdown selects the provider for chat
  (cloud providers stream directly; local providers require a running server).
- **Store**: `stores/providerStore.ts`; loaded at startup alongside agents.

## Acceptance criteria — results

| Criterion | Status |
|-----------|--------|
| Provider CRUD persisted | ✅ repo + commands + tests |
| API keys in OS credential store | ✅ `keyring` (Windows native) |
| Connection test per provider | ✅ `test_saved_provider` (stored key) |
| Chat uses selected/cloud provider | ✅ `chat_send(provider_id)` + composer selector |
| Provider switching in UI | ✅ dropdown + default provider |

## Notes

- Anthropic/Gemini use their OpenAI-compatible shims where available.
- Streaming, timeouts and error handling are reused from the Phase 2 inference
  client (SSE parser).