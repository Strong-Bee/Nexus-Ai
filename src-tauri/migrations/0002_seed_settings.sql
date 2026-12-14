-- ============================================================
-- NEXUS AI Desktop - Seed
-- Migration 0002: Default settings
-- ============================================================

INSERT OR IGNORE INTO user_settings (key, value) VALUES
    ('app.name', 'NEXUS AI Desktop'),
    ('app.version', '0.1.0'),
    ('app.theme', 'dark'),
    ('app.language', 'en'),
    ('app.hardware_profile', 'balanced'),
    ('llama.server.host', '127.0.0.1'),
    ('llama.server.port', '8080'),
    ('llama.server.executable', ''),
    ('llama.model.context_size', '8192'),
    ('llama.model.temperature', '0.7'),
    ('llama.model.top_p', '0.9'),
    ('api.server.enabled', 'false'),
    ('api.server.port', '8081'),
    ('api.server.require_auth', 'false'),
    ('monitoring.enabled', 'true');