-- ============================================================
-- NEXUS AI Desktop - Seed
-- Migration 0004: Model storage location
-- ============================================================

-- Primary directory users scan for GGUF models. Empty = not configured yet;
-- the app suggests a default under the data directory when empty.
INSERT OR IGNORE INTO user_settings (key, value) VALUES
    ('models.directory', ''),
    ('models.auto_scan', 'false');