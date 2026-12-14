-- ============================================================
-- NEXUS AI Desktop - Initial Schema
-- Migration 001: Core tables
-- ============================================================

PRAGMA foreign_keys = ON;

-- ------------------------------------------------------------
-- conversations
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS conversations (
    id          TEXT PRIMARY KEY NOT NULL,
    title       TEXT NOT NULL DEFAULT 'New conversation',
    project_id  TEXT,
    agent_mode  TEXT NOT NULL DEFAULT 'chat',
    provider_id TEXT,
    model_id    TEXT,
    system_prompt TEXT,
    created_at  TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE SET NULL
);

CREATE INDEX IF NOT EXISTS idx_conversations_updated_at ON conversations(updated_at);
CREATE INDEX IF NOT EXISTS idx_conversations_project_id ON conversations(project_id);

-- ------------------------------------------------------------
-- messages
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS messages (
    id              TEXT PRIMARY KEY NOT NULL,
    conversation_id TEXT NOT NULL,
    role            TEXT NOT NULL CHECK (role IN ('system','user','assistant','tool')),
    content         TEXT NOT NULL DEFAULT '',
    model           TEXT,
    provider        TEXT,
    tool_calls      TEXT,          -- JSON array of tool calls
    tool_call_id    TEXT,
    usage           TEXT,          -- JSON: prompt_tokens, completion_tokens, etc.
    error           TEXT,
    created_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (conversation_id) REFERENCES conversations(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_messages_conversation_id ON messages(conversation_id);
CREATE INDEX IF NOT EXISTS idx_messages_created_at ON messages(created_at);

-- ------------------------------------------------------------
-- projects
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS projects (
    id            TEXT PRIMARY KEY NOT NULL,
    name          TEXT NOT NULL,
    description   TEXT,
    instructions  TEXT,
    path          TEXT,
    model_id      TEXT,
    provider_id   TEXT,
    created_at    TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at    TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_projects_name ON projects(name);

-- ------------------------------------------------------------
-- project_files
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS project_files (
    id         TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    path       TEXT NOT NULL,
    mime_type  TEXT,
    size_bytes INTEGER,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_project_files_project_id ON project_files(project_id);

-- ------------------------------------------------------------
-- providers
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS providers (
    id            TEXT PRIMARY KEY NOT NULL,
    name          TEXT NOT NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('local','cloud','custom')),
    provider_type TEXT NOT NULL,          -- 'llamacpp' | 'lmstudio' | 'ollama' | 'openai' | 'anthropic' | 'gemini' | 'openrouter' | 'custom'
    base_url      TEXT,
    api_key_ref   TEXT,                   -- reference to secret storage key (not the key itself)
    enabled       INTEGER NOT NULL DEFAULT 1,
    is_default    INTEGER NOT NULL DEFAULT 0,
    config        TEXT,                   -- JSON extra config
    created_at    TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at    TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- ------------------------------------------------------------
-- models
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS models (
    id              TEXT PRIMARY KEY NOT NULL,
    provider_id     TEXT,
    name            TEXT NOT NULL,
    display_name    TEXT,
    kind            TEXT NOT NULL DEFAULT 'remote' CHECK (kind IN ('local','remote')),
    path            TEXT,                -- local GGUF path
    size_bytes      INTEGER,             -- file size for local models
    quantization    TEXT,                -- e.g. Q4_K_M
    context_size    INTEGER NOT NULL DEFAULT 8192,
    temperature     REAL,
    top_p           REAL,
    top_k           INTEGER,
    repeat_penalty  REAL,
    gpu_layers      INTEGER,
    cpu_threads     INTEGER,
    batch_size      INTEGER,
    is_default      INTEGER NOT NULL DEFAULT 0,
    config          TEXT,
    created_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (provider_id) REFERENCES providers(id) ON DELETE SET NULL
);

CREATE INDEX IF NOT EXISTS idx_models_provider_id ON models(provider_id);

-- ------------------------------------------------------------
-- mcp_servers
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS mcp_servers (
    id              TEXT PRIMARY KEY NOT NULL,
    name            TEXT NOT NULL,
    transport       TEXT NOT NULL CHECK (transport IN ('stdio','http','sse')),
    command         TEXT,                -- for stdio transport
    args            TEXT,                -- JSON array
    url             TEXT,                -- for http/sse transport
    env             TEXT,                -- JSON object for environment
    working_dir     TEXT,
    enabled         INTEGER NOT NULL DEFAULT 1,
    auto_connect    INTEGER NOT NULL DEFAULT 1,
    permission      TEXT NOT NULL DEFAULT 'ask',  -- 'ask' | 'allow' | 'deny'
    config          TEXT,
    created_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- ------------------------------------------------------------
-- agents
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS agents (
    id              TEXT PRIMARY KEY NOT NULL,
    name            TEXT NOT NULL,
    mode            TEXT NOT NULL CHECK (mode IN ('chat','code','research','mcp','file','autonomous')),
    description     TEXT,
    system_prompt   TEXT,
    max_iterations  INTEGER NOT NULL DEFAULT 10,
    max_tokens      INTEGER,
    temperature     REAL,
    model_id        TEXT,
    provider_id     TEXT,
    permission      TEXT NOT NULL DEFAULT 'ask',
    tools           TEXT,                -- JSON array of allowed tools
    enabled         INTEGER NOT NULL DEFAULT 1,
    config          TEXT,
    created_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- ------------------------------------------------------------
-- tool_executions
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS tool_executions (
    id              TEXT PRIMARY KEY NOT NULL,
    conversation_id TEXT,
    message_id      TEXT,
    tool_name       TEXT NOT NULL,
    server_id       TEXT,                -- MCP server id if from MCP
    args            TEXT,                -- JSON arguments
    result          TEXT,
    status          TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','running','success','error')),
    duration_ms     INTEGER,
    error           TEXT,
    started_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    finished_at     TIMESTAMP,
    FOREIGN KEY (conversation_id) REFERENCES conversations(id) ON DELETE SET NULL
);

CREATE INDEX IF NOT EXISTS idx_tool_executions_conversation ON tool_executions(conversation_id);

-- ------------------------------------------------------------
-- user_settings
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS user_settings (
    key         TEXT PRIMARY KEY NOT NULL,
    value       TEXT NOT NULL,
    updated_at  TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- ------------------------------------------------------------
-- usage_statistics
-- ------------------------------------------------------------
CREATE TABLE IF NOT EXISTS usage_statistics (
    id              TEXT PRIMARY KEY NOT NULL,
    provider_id     TEXT,
    model_id        TEXT,
    prompt_tokens   INTEGER NOT NULL DEFAULT 0,
    completion_tokens INTEGER NOT NULL DEFAULT 0,
    total_tokens    INTEGER NOT NULL DEFAULT 0,
    requests        INTEGER NOT NULL DEFAULT 1,
    date            TEXT NOT NULL,       -- YYYY-MM-DD
    created_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_usage_date ON usage_statistics(date);
CREATE UNIQUE INDEX IF NOT EXISTS uq_usage_provider_model_date
    ON usage_statistics(provider_id, model_id, date);