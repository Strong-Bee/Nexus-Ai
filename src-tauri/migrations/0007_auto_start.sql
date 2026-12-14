-- ============================================================
-- NEXUS AI Desktop - Seed
-- Migration 0007: Auto-start engine defaults
-- ============================================================

-- Remember the model to auto-load at startup (empty = auto-detect).
INSERT OR IGNORE INTO user_settings (key, value) VALUES
    ('llama.model.default', '');

-- Enable auto-start by default so the local server and model load on launch.
-- (Users can disable this in Settings → General → Startup.)
UPDATE user_settings SET value = 'true' WHERE key = 'app.auto_start_server';