-- ============================================================
-- NEXUS AI Desktop - Seed
-- Migration 0006: Avatar icons for preset agents
-- Avatars reference files in public/agent-icons/<name>.png
-- ============================================================

UPDATE agents SET config = '{"avatar":"assistant"}' WHERE id = 'preset-general';
UPDATE agents SET config = '{"avatar":"developer"}' WHERE id = 'preset-code-reviewer';
UPDATE agents SET config = '{"avatar":"scholar"}'   WHERE id = 'preset-research';
UPDATE agents SET config = '{"avatar":"artist"}'    WHERE id = 'preset-writer';
UPDATE agents SET config = '{"avatar":"librarian"}' WHERE id = 'preset-tutor';