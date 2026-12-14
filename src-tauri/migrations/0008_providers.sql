-- ============================================================
-- NEXUS AI Desktop - Seed
-- Migration 0008: Default local provider
-- ============================================================

INSERT OR IGNORE INTO providers
    (id, name, kind, provider_type, base_url, api_key_ref, enabled, is_default)
VALUES
    ('local-llamacpp', 'Local llama.cpp', 'local', 'llamacpp', 'http://127.0.0.1:8080/v1', NULL, 1, 1),
    ('local-ollama', 'Ollama (local)', 'local', 'ollama', 'http://127.0.0.1:11434/v1', NULL, 0, 0),
    ('local-lmstudio', 'LM Studio (local)', 'local', 'lmstudio', 'http://127.0.0.1:1234/v1', NULL, 0, 0);