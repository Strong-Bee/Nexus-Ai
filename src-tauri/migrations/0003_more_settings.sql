-- ============================================================
-- NEXUS AI Desktop - Seed
-- Migration 0003: Additional settings for the Settings UI
-- ============================================================

INSERT OR IGNORE INTO user_settings (key, value) VALUES
    ('app.auto_start_server', 'false'),
    ('app.auto_connect_mcp', 'true'),
    ('app.reduce_motion', 'false'),
    ('llama.model.top_k', '40'),
    ('llama.model.repeat_penalty', '1.1'),
    ('providers.default_base_url', ''),
    ('providers.timeout_seconds', '120'),
    ('mcp.require_approval', 'true'),
    ('mcp.auto_reconnect', 'true'),
    ('mcp.timeout_seconds', '60'),
    ('agents.max_iterations', '10'),
    ('agents.default_permission', 'ask'),
    ('agents.allow_autonomous', 'false'),
    ('api.server.cors', 'false'),
    ('hardware.gpu_layers', '0'),
    ('hardware.cpu_threads', '0'),
    ('hardware.batch_size', '512'),
    ('security.require_tool_approval', 'true'),
    ('security.fs_sandbox', 'true'),
    ('security.audit_log', 'true'),
    ('logs.level', 'info');