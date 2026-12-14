//! Repositories for all core entities.
//!
//! Each module exposes plain async functions on `&SqlitePool`. They return
//! `DatabaseError` for entity-level failures; callers wrap into `AppError`.
//!
//! Functions not yet consumed by command handlers are marked `#[allow(dead_code)]`
//! at module level: they are exercised by the integration tests in
//! `src-tauri/tests/database.rs` and will be wired to commands in later phases.

#![allow(dead_code)]

use sqlx::sqlite::SqlitePool;

use super::models::*;
use super::DatabaseError;
use crate::core::AppResult;

// ---------------------------------------------------------------------------
// Conversations
// ---------------------------------------------------------------------------

pub async fn create_conversation(
    pool: &SqlitePool,
    id: &str,
    title: &str,
    project_id: Option<&str>,
    agent_mode: &str,
    provider_id: Option<&str>,
    model_id: Option<&str>,
    system_prompt: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO conversations (id, title, project_id, agent_mode, provider_id, model_id, system_prompt)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(title)
    .bind(project_id)
    .bind(agent_mode)
    .bind(provider_id)
    .bind(model_id)
    .bind(system_prompt)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_conversations(pool: &SqlitePool) -> AppResult<Vec<Conversation>> {
    let rows = sqlx::query_as::<_, Conversation>(
        "SELECT * FROM conversations ORDER BY updated_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn list_conversations_by_project(
    pool: &SqlitePool,
    project_id: &str,
) -> AppResult<Vec<Conversation>> {
    let rows = sqlx::query_as::<_, Conversation>(
        "SELECT * FROM conversations WHERE project_id = ? ORDER BY updated_at DESC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_conversation(pool: &SqlitePool, id: &str) -> AppResult<Conversation> {
    sqlx::query_as::<_, Conversation>("SELECT * FROM conversations WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| DatabaseError::NotFound(format!("conversation {id}")))
        .map_err(Into::into)
}

pub async fn update_conversation(
    pool: &SqlitePool,
    id: &str,
    title: Option<&str>,
    agent_mode: Option<&str>,
    system_prompt: Option<&str>,
    project_id: Option<&str>,
) -> AppResult<()> {
    let mut q = String::from("UPDATE conversations SET updated_at = CURRENT_TIMESTAMP");
    let mut pieces: Vec<&str> = Vec::new();
    if title.is_some() {
        pieces.push("title = ?");
    }
    if agent_mode.is_some() {
        pieces.push("agent_mode = ?");
    }
    if system_prompt.is_some() {
        pieces.push("system_prompt = ?");
    }
    if project_id.is_some() {
        pieces.push("project_id = ?");
    }

    if pieces.is_empty() {
        q.push_str(" WHERE id = ?");
        sqlx::query(&q).bind(id).execute(pool).await?;
        return Ok(());
    }
    q.push_str(", ");
    q.push_str(&pieces.join(", "));
    q.push_str(" WHERE id = ?");

    let mut query = sqlx::query(&q);
    if let Some(t) = title {
        query = query.bind(t);
    }
    if let Some(m) = agent_mode {
        query = query.bind(m);
    }
    if let Some(s) = system_prompt {
        query = query.bind(s);
    }
    if let Some(p) = project_id {
        query = query.bind(p);
    }
    let result = query.bind(id).execute(pool).await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("conversation {id}"))).map_err(Into::into);
    }
    Ok(())
}

pub async fn delete_conversation(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM conversations WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("conversation {id}"))).map_err(Into::into);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Messages
// ---------------------------------------------------------------------------

pub async fn create_message(
    pool: &SqlitePool,
    id: &str,
    conversation_id: &str,
    role: &str,
    content: &str,
    model: Option<&str>,
    provider: Option<&str>,
    tool_calls: Option<&str>,
    tool_call_id: Option<&str>,
    usage: Option<&str>,
    error_msg: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO messages (id, conversation_id, role, content, model, provider, tool_calls, tool_call_id, usage, error)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(conversation_id)
    .bind(role)
    .bind(content)
    .bind(model)
    .bind(provider)
    .bind(tool_calls)
    .bind(tool_call_id)
    .bind(usage)
    .bind(error_msg)
    .execute(pool)
    .await?;

    // Touch conversation for ordering.
    sqlx::query("UPDATE conversations SET updated_at = CURRENT_TIMESTAMP WHERE id = ?")
        .bind(conversation_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_messages(pool: &SqlitePool, conversation_id: &str) -> AppResult<Vec<Message>> {
    let rows = sqlx::query_as::<_, Message>(
        "SELECT * FROM messages WHERE conversation_id = ? ORDER BY created_at ASC",
    )
    .bind(conversation_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn delete_messages(pool: &SqlitePool, conversation_id: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM messages WHERE conversation_id = ?")
        .bind(conversation_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Update a single message's content (used by the chat "edit" action).
pub async fn update_message(pool: &SqlitePool, id: &str, content: &str) -> AppResult<()> {
    let result = sqlx::query("UPDATE messages SET content = ? WHERE id = ?")
        .bind(content)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("message {id}"))).map_err(Into::into);
    }
    // Touch the parent conversation so it sorts to the top.
    sqlx::query(
        "UPDATE conversations SET updated_at = CURRENT_TIMESTAMP
         WHERE id = (SELECT conversation_id FROM messages WHERE id = ?)",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Delete a single message by id.
pub async fn delete_message(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM messages WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("message {id}"))).map_err(Into::into);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Projects
// ---------------------------------------------------------------------------

pub async fn create_project(
    pool: &SqlitePool,
    id: &str,
    name: &str,
    description: Option<&str>,
    instructions: Option<&str>,
    path: Option<&str>,
    model_id: Option<&str>,
    provider_id: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO projects (id, name, description, instructions, path, model_id, provider_id)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(name)
    .bind(description)
    .bind(instructions)
    .bind(path)
    .bind(model_id)
    .bind(provider_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_projects(pool: &SqlitePool) -> AppResult<Vec<Project>> {
    let rows = sqlx::query_as::<_, Project>(
        "SELECT * FROM projects ORDER BY updated_at DESC, created_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_project(pool: &SqlitePool, id: &str) -> AppResult<Project> {
    sqlx::query_as::<_, Project>("SELECT * FROM projects WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| DatabaseError::NotFound(format!("project {id}")))
        .map_err(Into::into)
}

pub async fn update_project(
    pool: &SqlitePool,
    id: &str,
    name: Option<&str>,
    description: Option<&str>,
    instructions: Option<&str>,
    path: Option<&str>,
) -> AppResult<()> {
    let mut q = String::from("UPDATE projects SET updated_at = CURRENT_TIMESTAMP");
    let mut pieces: Vec<&str> = Vec::new();
    if name.is_some() {
        pieces.push("name = ?");
    }
    if description.is_some() {
        pieces.push("description = ?");
    }
    if instructions.is_some() {
        pieces.push("instructions = ?");
    }
    if path.is_some() {
        pieces.push("path = ?");
    }

    if pieces.is_empty() {
        q.push_str(" WHERE id = ?");
        sqlx::query(&q).bind(id).execute(pool).await?;
        return Ok(());
    }
    q.push_str(", ");
    q.push_str(&pieces.join(", "));
    q.push_str(" WHERE id = ?");

    let mut query = sqlx::query(&q);
    if let Some(v) = name {
        query = query.bind(v);
    }
    if let Some(v) = description {
        query = query.bind(v);
    }
    if let Some(v) = instructions {
        query = query.bind(v);
    }
    if let Some(v) = path {
        query = query.bind(v);
    }
    let result = query.bind(id).execute(pool).await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("project {id}"))).map_err(Into::into);
    }
    Ok(())
}

pub async fn delete_project(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM projects WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("project {id}"))).map_err(Into::into);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Project files
// ---------------------------------------------------------------------------

pub async fn attach_project_file(
    pool: &SqlitePool,
    id: &str,
    project_id: &str,
    path: &str,
    mime_type: Option<&str>,
    size_bytes: Option<i64>,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO project_files (id, project_id, path, mime_type, size_bytes)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(project_id)
    .bind(path)
    .bind(mime_type)
    .bind(size_bytes)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_project_files(
    pool: &SqlitePool,
    project_id: &str,
) -> AppResult<Vec<ProjectFile>> {
    let rows = sqlx::query_as::<_, ProjectFile>(
        "SELECT * FROM project_files WHERE project_id = ? ORDER BY created_at ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn remove_project_file(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM project_files WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("project file {id}"))).map_err(Into::into);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Providers
// ---------------------------------------------------------------------------

pub async fn create_provider(
    pool: &SqlitePool,
    id: &str,
    name: &str,
    kind: &str,
    provider_type: &str,
    base_url: Option<&str>,
    api_key_ref: Option<&str>,
    config: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO providers (id, name, kind, provider_type, base_url, api_key_ref, config)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(name)
    .bind(kind)
    .bind(provider_type)
    .bind(base_url)
    .bind(api_key_ref)
    .bind(config)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_providers(pool: &SqlitePool) -> AppResult<Vec<Provider>> {
    let rows =
        sqlx::query_as::<_, Provider>("SELECT * FROM providers ORDER BY enabled DESC, name")
            .fetch_all(pool)
            .await?;
    Ok(rows)
}

pub async fn get_provider(pool: &SqlitePool, id: &str) -> AppResult<Provider> {
    sqlx::query_as::<_, Provider>("SELECT * FROM providers WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| DatabaseError::NotFound(format!("provider {id}")))
        .map_err(Into::into)
}

pub async fn delete_provider(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM providers WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("provider {id}"))).map_err(Into::into);
    }
    Ok(())
}

pub async fn set_default_provider(pool: &SqlitePool, id: &str) -> AppResult<()> {
    // reset all
    sqlx::query("UPDATE providers SET is_default = 0").execute(pool).await?;
    // set one
    let result = sqlx::query("UPDATE providers SET is_default = 1 WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("provider {id}"))).map_err(Into::into);
    }
    Ok(())
}

pub async fn set_provider_enabled(pool: &SqlitePool, id: &str, enabled: bool) -> AppResult<()> {
    let result = sqlx::query("UPDATE providers SET enabled = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?")
        .bind(enabled as i64)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("provider {id}"))).map_err(Into::into);
    }
    Ok(())
}

/// Update a provider's editable fields (partial).
#[allow(clippy::too_many_arguments)]
pub async fn update_provider(
    pool: &SqlitePool,
    id: &str,
    name: Option<&str>,
    kind: Option<&str>,
    provider_type: Option<&str>,
    base_url: Option<&str>,
    config: Option<&str>,
    enabled: Option<bool>,
) -> AppResult<()> {
    let mut q = String::from("UPDATE providers SET updated_at = CURRENT_TIMESTAMP");
    let mut pieces: Vec<&str> = Vec::new();
    if name.is_some() {
        pieces.push("name = ?");
    }
    if kind.is_some() {
        pieces.push("kind = ?");
    }
    if provider_type.is_some() {
        pieces.push("provider_type = ?");
    }
    if base_url.is_some() {
        pieces.push("base_url = ?");
    }
    if config.is_some() {
        pieces.push("config = ?");
    }
    if enabled.is_some() {
        pieces.push("enabled = ?");
    }
    if pieces.is_empty() {
        q.push_str(" WHERE id = ?");
        sqlx::query(&q).bind(id).execute(pool).await?;
        return Ok(());
    }
    q.push_str(", ");
    q.push_str(&pieces.join(", "));
    q.push_str(" WHERE id = ?");

    let mut query = sqlx::query(&q);
    if let Some(v) = name {
        query = query.bind(v);
    }
    if let Some(v) = kind {
        query = query.bind(v);
    }
    if let Some(v) = provider_type {
        query = query.bind(v);
    }
    if let Some(v) = base_url {
        query = query.bind(v);
    }
    if let Some(v) = config {
        query = query.bind(v);
    }
    if let Some(v) = enabled {
        query = query.bind(if v { 1i64 } else { 0i64 });
    }
    let result = query.bind(id).execute(pool).await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("provider {id}"))).map_err(Into::into);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Models
// ---------------------------------------------------------------------------

pub async fn create_model(
    pool: &SqlitePool,
    id: &str,
    provider_id: Option<&str>,
    name: &str,
    display_name: Option<&str>,
    kind: &str,
    path: Option<&str>,
    size_bytes: Option<i64>,
    quantization: Option<&str>,
    context_size: i64,
    temperature: Option<f64>,
    top_p: Option<f64>,
    top_k: Option<i64>,
    repeat_penalty: Option<f64>,
    gpu_layers: Option<i64>,
    cpu_threads: Option<i64>,
    batch_size: Option<i64>,
    config: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO models (id, provider_id, name, display_name, kind, path, size_bytes,
                             quantization, context_size, temperature, top_p, top_k,
                             repeat_penalty, gpu_layers, cpu_threads, batch_size, config)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(provider_id)
    .bind(name)
    .bind(display_name)
    .bind(kind)
    .bind(path)
    .bind(size_bytes)
    .bind(quantization)
    .bind(context_size)
    .bind(temperature)
    .bind(top_p)
    .bind(top_k)
    .bind(repeat_penalty)
    .bind(gpu_layers)
    .bind(cpu_threads)
    .bind(batch_size)
    .bind(config)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_models(pool: &SqlitePool) -> AppResult<Vec<Model>> {
    let rows = sqlx::query_as::<_, Model>("SELECT * FROM models ORDER BY is_default DESC, name")
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub async fn get_model(pool: &SqlitePool, id: &str) -> AppResult<Model> {
    sqlx::query_as::<_, Model>("SELECT * FROM models WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| DatabaseError::NotFound(format!("model {id}")))
        .map_err(Into::into)
}

pub async fn delete_model(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM models WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("model {id}"))).map_err(Into::into);
    }
    Ok(())
}

/// Mark one model as the default (used for auto-start).
pub async fn set_default_model(pool: &SqlitePool, id: &str) -> AppResult<()> {
    sqlx::query("UPDATE models SET is_default = 0").execute(pool).await?;
    let result = sqlx::query("UPDATE models SET is_default = 1, updated_at = CURRENT_TIMESTAMP WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("model {id}"))).map_err(Into::into);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// MCP servers
// ---------------------------------------------------------------------------

pub async fn create_mcp_server(
    pool: &SqlitePool,
    id: &str,
    name: &str,
    transport: &str,
    command: Option<&str>,
    args: Option<&str>,
    url: Option<&str>,
    env: Option<&str>,
    working_dir: Option<&str>,
    permission: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO mcp_servers (id, name, transport, command, args, url, env, working_dir, permission)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(name)
    .bind(transport)
    .bind(command)
    .bind(args)
    .bind(url)
    .bind(env)
    .bind(working_dir)
    .bind(permission)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_mcp_servers(pool: &SqlitePool) -> AppResult<Vec<McpServer>> {
    let rows =
        sqlx::query_as::<_, McpServer>("SELECT * FROM mcp_servers ORDER BY name").fetch_all(pool).await?;
    Ok(rows)
}

pub async fn get_mcp_server(pool: &SqlitePool, id: &str) -> AppResult<McpServer> {
    sqlx::query_as::<_, McpServer>("SELECT * FROM mcp_servers WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| DatabaseError::NotFound(format!("mcp server {id}")))
        .map_err(Into::into)
}

pub async fn delete_mcp_server(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM mcp_servers WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("mcp server {id}"))).map_err(Into::into);
    }
    Ok(())
}

pub async fn set_mcp_server_enabled(
    pool: &SqlitePool,
    id: &str,
    enabled: bool,
) -> AppResult<()> {
    let result = sqlx::query("UPDATE mcp_servers SET enabled = ? WHERE id = ?")
        .bind(enabled as i64)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("mcp server {id}"))).map_err(Into::into);
    }
    Ok(())
}

/// Update an MCP server's editable fields (partial).
#[allow(clippy::too_many_arguments)]
pub async fn update_mcp_server(
    pool: &SqlitePool,
    id: &str,
    name: Option<&str>,
    transport: Option<&str>,
    command: Option<&str>,
    args: Option<&str>,
    url: Option<&str>,
    env: Option<&str>,
    working_dir: Option<&str>,
    permission: Option<&str>,
    enabled: Option<bool>,
    auto_connect: Option<bool>,
) -> AppResult<()> {
    let mut q = String::from("UPDATE mcp_servers SET updated_at = CURRENT_TIMESTAMP");
    let mut pieces: Vec<&str> = Vec::new();
    if name.is_some() { pieces.push("name = ?"); }
    if transport.is_some() { pieces.push("transport = ?"); }
    if command.is_some() { pieces.push("command = ?"); }
    if args.is_some() { pieces.push("args = ?"); }
    if url.is_some() { pieces.push("url = ?"); }
    if env.is_some() { pieces.push("env = ?"); }
    if working_dir.is_some() { pieces.push("working_dir = ?"); }
    if permission.is_some() { pieces.push("permission = ?"); }
    if enabled.is_some() { pieces.push("enabled = ?"); }
    if auto_connect.is_some() { pieces.push("auto_connect = ?"); }

    if pieces.is_empty() {
        q.push_str(" WHERE id = ?");
        sqlx::query(&q).bind(id).execute(pool).await?;
        return Ok(());
    }
    q.push_str(", ");
    q.push_str(&pieces.join(", "));
    q.push_str(" WHERE id = ?");

    let mut query = sqlx::query(&q);
    if let Some(v) = name { query = query.bind(v); }
    if let Some(v) = transport { query = query.bind(v); }
    if let Some(v) = command { query = query.bind(v); }
    if let Some(v) = args { query = query.bind(v); }
    if let Some(v) = url { query = query.bind(v); }
    if let Some(v) = env { query = query.bind(v); }
    if let Some(v) = working_dir { query = query.bind(v); }
    if let Some(v) = permission { query = query.bind(v); }
    if let Some(v) = enabled { query = query.bind(if v { 1i64 } else { 0i64 }); }
    if let Some(v) = auto_connect { query = query.bind(if v { 1i64 } else { 0i64 }); }
    let result = query.bind(id).execute(pool).await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("mcp server {id}"))).map_err(Into::into);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Agents
// ---------------------------------------------------------------------------

pub async fn create_agent(
    pool: &SqlitePool,
    id: &str,
    name: &str,
    mode: &str,
    description: Option<&str>,
    system_prompt: Option<&str>,
    max_iterations: i64,
    permission: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO agents (id, name, mode, description, system_prompt, max_iterations, permission)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(name)
    .bind(mode)
    .bind(description)
    .bind(system_prompt)
    .bind(max_iterations)
    .bind(permission)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_agents(pool: &SqlitePool) -> AppResult<Vec<Agent>> {
    let rows = sqlx::query_as::<_, Agent>("SELECT * FROM agents ORDER BY enabled DESC, name")
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub async fn get_agent(pool: &SqlitePool, id: &str) -> AppResult<Agent> {
    sqlx::query_as::<_, Agent>("SELECT * FROM agents WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| DatabaseError::NotFound(format!("agent {id}")))
        .map_err(Into::into)
}

pub async fn delete_agent(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM agents WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("agent {id}"))).map_err(Into::into);
    }
    Ok(())
}

pub async fn set_agent_enabled(pool: &SqlitePool, id: &str, enabled: bool) -> AppResult<()> {
    let result = sqlx::query("UPDATE agents SET enabled = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?")
        .bind(enabled as i64)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("agent {id}"))).map_err(Into::into);
    }
    Ok(())
}

/// Set the agent's config JSON (used to store the avatar icon key).
pub async fn set_agent_config(pool: &SqlitePool, id: &str, config: Option<&str>) -> AppResult<()> {
    let result = sqlx::query("UPDATE agents SET config = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?")
        .bind(config)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("agent {id}"))).map_err(Into::into);
    }
    Ok(())
}

/// Update an agent's editable fields. Only provided fields are changed.
#[allow(clippy::too_many_arguments)]
pub async fn update_agent(
    pool: &SqlitePool,
    id: &str,
    name: Option<&str>,
    mode: Option<&str>,
    description: Option<&str>,
    system_prompt: Option<&str>,
    max_iterations: Option<i64>,
    max_tokens: Option<i64>,
    temperature: Option<f64>,
    permission: Option<&str>,
    tools: Option<&str>,
    enabled: Option<bool>,
) -> AppResult<()> {
    let mut q = String::from("UPDATE agents SET updated_at = CURRENT_TIMESTAMP");
    let mut pieces: Vec<&str> = Vec::new();
    if name.is_some() {
        pieces.push("name = ?");
    }
    if mode.is_some() {
        pieces.push("mode = ?");
    }
    if description.is_some() {
        pieces.push("description = ?");
    }
    if system_prompt.is_some() {
        pieces.push("system_prompt = ?");
    }
    if max_iterations.is_some() {
        pieces.push("max_iterations = ?");
    }
    if max_tokens.is_some() {
        pieces.push("max_tokens = ?");
    }
    if temperature.is_some() {
        pieces.push("temperature = ?");
    }
    if permission.is_some() {
        pieces.push("permission = ?");
    }
    if tools.is_some() {
        pieces.push("tools = ?");
    }
    if enabled.is_some() {
        pieces.push("enabled = ?");
    }

    if pieces.is_empty() {
        q.push_str(" WHERE id = ?");
        sqlx::query(&q).bind(id).execute(pool).await?;
        return Ok(());
    }
    q.push_str(", ");
    q.push_str(&pieces.join(", "));
    q.push_str(" WHERE id = ?");

    let mut query = sqlx::query(&q);
    if let Some(v) = name {
        query = query.bind(v);
    }
    if let Some(v) = mode {
        query = query.bind(v);
    }
    if let Some(v) = description {
        query = query.bind(v);
    }
    if let Some(v) = system_prompt {
        query = query.bind(v);
    }
    if let Some(v) = max_iterations {
        query = query.bind(v);
    }
    if let Some(v) = max_tokens {
        query = query.bind(v);
    }
    if let Some(v) = temperature {
        query = query.bind(v);
    }
    if let Some(v) = permission {
        query = query.bind(v);
    }
    if let Some(v) = tools {
        query = query.bind(v);
    }
    if let Some(v) = enabled {
        query = query.bind(if v { 1i64 } else { 0i64 });
    }
    let result = query.bind(id).execute(pool).await?;
    if result.rows_affected() == 0 {
        return Err(DatabaseError::NotFound(format!("agent {id}"))).map_err(Into::into);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Tool executions
// ---------------------------------------------------------------------------

pub async fn record_tool_execution(
    pool: &SqlitePool,
    id: &str,
    conversation_id: Option<&str>,
    message_id: Option<&str>,
    tool_name: &str,
    server_id: Option<&str>,
    args: Option<&str>,
    status: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO tool_executions (id, conversation_id, message_id, tool_name, server_id, args, status)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(conversation_id)
    .bind(message_id)
    .bind(tool_name)
    .bind(server_id)
    .bind(args)
    .bind(status)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_tool_executions(pool: &SqlitePool, limit: i64) -> AppResult<Vec<ToolExecution>> {
    let rows = sqlx::query_as::<_, ToolExecution>(
        "SELECT * FROM tool_executions ORDER BY started_at DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

// ---------------------------------------------------------------------------
// Usage statistics
// ---------------------------------------------------------------------------

pub async fn record_usage(
    pool: &SqlitePool,
    id: &str,
    provider_id: Option<&str>,
    model_id: Option<&str>,
    prompt_tokens: i64,
    completion_tokens: i64,
    date: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO usage_statistics (id, provider_id, model_id, prompt_tokens, completion_tokens, total_tokens, date)
         VALUES (?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(provider_id, model_id, date) DO UPDATE SET
            prompt_tokens = usage_statistics.prompt_tokens + excluded.prompt_tokens,
            completion_tokens = usage_statistics.completion_tokens + excluded.completion_tokens,
            total_tokens = usage_statistics.total_tokens + excluded.total_tokens,
            requests = usage_statistics.requests + 1",
    )
    .bind(id)
    .bind(provider_id)
    .bind(model_id)
    .bind(prompt_tokens)
    .bind(completion_tokens)
    .bind(prompt_tokens + completion_tokens)
    .bind(date)
    .execute(pool)
    .await?;
    Ok(())
}