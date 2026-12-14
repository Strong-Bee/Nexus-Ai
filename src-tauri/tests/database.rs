//! Integration tests for the database layer (migrations + repositories).
//!
//! Each test uses a fresh temporary SQLite database so tests are isolated.

use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use std::path::PathBuf;

use nexus_ai_lib::database::repo;
use nexus_ai_lib::database::{migrate, set_setting};

fn tmp_db_path(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("nexus-ai-tests");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(format!("{name}_{}.db", uuid::Uuid::new_v4()))
}

async fn pool_for(name: &str) -> SqlitePool {
    let path = tmp_db_path(name);
    let opts = SqliteConnectOptions::new()
        .filename(&path)
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(2)
        .connect_with(opts)
        .await
        .unwrap();
    migrate(&pool).await.expect("migrations must succeed");
    pool
}

#[tokio::test]
async fn migrations_create_all_tables() {
    let pool = pool_for("migration_check").await;

    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name",
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    for expected in [
        "agents",
        "conversations",
        "mcp_servers",
        "messages",
        "models",
        "project_files",
        "projects",
        "providers",
        "tool_executions",
        "usage_statistics",
        "user_settings",
    ] {
        assert!(tables.contains(&expected.to_string()), "missing table: {expected}");
    }
}

#[tokio::test]
async fn migrations_seed_default_settings() {
    let pool = pool_for("seed_check").await;

    // Verify a seeded key exists
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT key, value FROM user_settings WHERE key = ?")
            .bind("llama.server.port")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].1, "8080");
}

#[tokio::test]
async fn conversation_crud_roundtrip() {
    let pool = pool_for("conv_crud").await;

    // Create
    repo::create_conversation(
        &pool, "c1", "Test conv", None, "chat", None, None, None,
    )
    .await
    .unwrap();

    // List
    let all = repo::list_conversations(&pool).await.unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].title, "Test conv");

    // Get
    let conv = repo::get_conversation(&pool, "c1").await.unwrap();
    assert_eq!(conv.id, "c1");

    // Update
    repo::update_conversation(&pool, "c1", Some("Updated"), None, None, None)
        .await
        .unwrap();
    let conv = repo::get_conversation(&pool, "c1").await.unwrap();
    assert_eq!(conv.title, "Updated");

    // Messages inside conversation
    repo::create_message(&pool, "m1", "c1", "user", "hello", None, None, None, None, None, None)
        .await
        .unwrap();
    repo::create_message(&pool, "m2", "c1", "assistant", "hi", None, None, None, None, None, None)
        .await
        .unwrap();
    let msgs = repo::list_messages(&pool, "c1").await.unwrap();
    assert_eq!(msgs.len(), 2);
    assert_eq!(msgs[0].role, "user");
    assert_eq!(msgs[1].role, "assistant");

    // Cascade delete conversation -> messages
    repo::delete_conversation(&pool, "c1").await.unwrap();
    let msgs = repo::list_messages(&pool, "c1").await.unwrap();
    assert!(msgs.is_empty());
}

#[tokio::test]
async fn message_edit_and_delete() {
    let pool = pool_for("msg_edit").await;

    repo::create_conversation(&pool, "c1", "Chat", None, "chat", None, None, None)
        .await
        .unwrap();
    repo::create_message(&pool, "m1", "c1", "user", "hello", None, None, None, None, None, None)
        .await
        .unwrap();

    // Edit updates the stored content.
    repo::update_message(&pool, "m1", "hello, edited").await.unwrap();
    let msgs = repo::list_messages(&pool, "c1").await.unwrap();
    assert_eq!(msgs[0].content, "hello, edited");

    // Delete removes only that message.
    repo::delete_message(&pool, "m1").await.unwrap();
    assert!(repo::list_messages(&pool, "c1").await.unwrap().is_empty());

    // Unknown ids are reported as not found.
    assert!(repo::update_message(&pool, "missing", "x").await.is_err());
    assert!(repo::delete_message(&pool, "missing").await.is_err());
}

#[tokio::test]
async fn project_crud_and_files() {
    let pool = pool_for("project_crud").await;

    repo::create_project(&pool, "p1", "Demo", Some("desc"), None, Some("C:\\demo"), None, None)
        .await
        .unwrap();

    let projects = repo::list_projects(&pool).await.unwrap();
    assert_eq!(projects.len(), 1);

    repo::attach_project_file(&pool, "f1", "p1", "C:\\demo\\main.rs", Some("text/x-rust"), Some(1024))
        .await
        .unwrap();
    let files = repo::list_project_files(&pool, "p1").await.unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "C:\\demo\\main.rs");

    // Deleting project cascades files
    repo::delete_project(&pool, "p1").await.unwrap();
    let files = repo::list_project_files(&pool, "p1").await.unwrap();
    assert!(files.is_empty());
}

#[tokio::test]
async fn provider_and_model_crud() {
    let pool = pool_for("provider_model").await;

    repo::create_provider(&pool, "pr1", "Local llama.cpp", "local", "llamacpp", Some("http://127.0.0.1:8080/v1"), None, None)
        .await
        .unwrap();

    repo::set_default_provider(&pool, "pr1").await.unwrap();
    let providers = repo::list_providers(&pool).await.unwrap();
    // Migration 0008 seeds default providers, so find ours instead of counting.
    let ours = providers.iter().find(|p| p.id == "pr1").expect("pr1 present");
    assert_eq!(ours.is_default, 1);
    // Only one provider should be the default after set_default_provider.
    assert_eq!(providers.iter().filter(|p| p.is_default == 1).count(), 1);

    repo::update_provider(
        &pool, "pr1", Some("Local llama.cpp (renamed)"), None, None,
        Some("http://127.0.0.1:8080/v1"), None, Some(false),
    )
    .await
    .unwrap();
    let ours = repo::get_provider(&pool, "pr1").await.unwrap();
    assert_eq!(ours.name, "Local llama.cpp (renamed)");
    assert_eq!(ours.enabled, 0);
    repo::set_provider_enabled(&pool, "pr1", true).await.unwrap();
    assert_eq!(repo::get_provider(&pool, "pr1").await.unwrap().enabled, 1);

    repo::create_model(
        &pool, "mo1", Some("pr1"), "llama-3.2-1b", Some("Llama 3.2 1B"),
        "local", Some("C:\\models\\q4.gguf"), Some(1024 * 1024), Some("Q4_K_M"),
        4096, Some(0.7), Some(0.9), Some(40), Some(1.1), Some(99), Some(8), Some(512), None,
    )
    .await
    .unwrap();

    let models = repo::list_models(&pool).await.unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0].quantization.as_deref(), Some("Q4_K_M"));
    assert_eq!(models[0].context_size, 4096);
}

#[tokio::test]
async fn mcp_server_and_agent_crud() {
    let pool = pool_for("mcp_agent").await;

    repo::create_mcp_server(
        &pool,
        "s1",
        "filesystem",
        "stdio",
        Some("npx"),
        Some(r#"["-y", "@modelcontextprotocol/server-filesystem", "C:\\Docs"]"#),
        None,
        None,
        None,
        "ask",
    )
    .await
    .unwrap();

    repo::set_mcp_server_enabled(&pool, "s1", true).await.unwrap();
    let servers = repo::list_mcp_servers(&pool).await.unwrap();
    assert_eq!(servers.len(), 1);
    assert_eq!(servers[0].command.as_deref(), Some("npx"));

    repo::create_agent(&pool, "a1", "Research", "research", None, Some("You are a researcher"), 10, "ask")
        .await
        .unwrap();
    // Preset agents are seeded by migration 0005, so the table is not empty;
    // assert our created agent is present rather than counting rows.
    let agents = repo::list_agents(&pool).await.unwrap();
    let created = agents.iter().find(|a| a.id == "a1").expect("a1 present");
    assert_eq!(created.mode, "research");
    assert!(agents.len() >= 1);
}

#[tokio::test]
async fn agent_update_toggle_and_delete() {
    let pool = pool_for("agent_update").await;

    repo::create_agent(&pool, "u1", "Writer", "chat", Some("desc"), Some("You write"), 8, "ask")
        .await
        .unwrap();

    // Partial update: change name + temperature + disable.
    repo::update_agent(
        &pool,
        "u1",
        Some("Senior Writer"),
        None,
        None,
        Some("You write professionally"),
        None,
        Some(2048),
        Some(0.9),
        Some("allow"),
        Some("web_search"),
        Some(false),
    )
    .await
    .unwrap();

    let a = repo::get_agent(&pool, "u1").await.unwrap();
    assert_eq!(a.name, "Senior Writer");
    assert_eq!(a.system_prompt.as_deref(), Some("You write professionally"));
    assert_eq!(a.temperature, Some(0.9));
    assert_eq!(a.max_tokens, Some(2048));
    assert_eq!(a.permission, "allow");
    assert_eq!(a.tools.as_deref(), Some("web_search"));
    assert_eq!(a.enabled, 0);

    // Re-enable.
    repo::set_agent_enabled(&pool, "u1", true).await.unwrap();
    let a = repo::get_agent(&pool, "u1").await.unwrap();
    assert_eq!(a.enabled, 1);

    // Delete.
    repo::delete_agent(&pool, "u1").await.unwrap();
    assert!(repo::get_agent(&pool, "u1").await.is_err());
}

#[tokio::test]
async fn preset_agents_are_seeded() {
    let pool = pool_for("agent_seed").await;
    let agents = repo::list_agents(&pool).await.unwrap();
    let ids: Vec<&str> = agents.iter().map(|a| a.id.as_str()).collect();
    for expected in [
        "preset-general",
        "preset-code-reviewer",
        "preset-research",
        "preset-writer",
        "preset-tutor",
    ] {
        assert!(ids.contains(&expected), "missing preset agent: {expected}");
    }
}

#[tokio::test]
async fn usage_statistics_upsert_accumulates() {
    let pool = pool_for("usage_upsert").await;

    repo::record_usage(&pool, "u1", Some("pr1"), Some("mo1"), 10, 5, "2026-12-14")
        .await
        .unwrap();
    repo::record_usage(&pool, "u2", Some("pr1"), Some("mo1"), 20, 10, "2026-12-14")
        .await
        .unwrap();

    let row: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT prompt_tokens, completion_tokens, total_tokens, requests FROM usage_statistics",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(row.0, 30); // prompt accumulated
    assert_eq!(row.1, 15); // completion accumulated
    assert_eq!(row.2, 45); // total
    assert_eq!(row.3, 2); // requests counted
}

#[tokio::test]
async fn settings_upsert_and_delete() {
    let pool = pool_for("settings_upsert").await;

    set_setting(&pool, "theme", "dark").await.unwrap();
    set_setting(&pool, "theme", "light").await.unwrap();

    let value = nexus_ai_lib::database::get_setting(&pool, "theme", "dark")
        .await
        .unwrap();
    assert_eq!(value, "light");

    nexus_ai_lib::database::delete_setting(&pool, "theme").await.unwrap();
    let value = nexus_ai_lib::database::get_setting(&pool, "theme", "dark")
        .await
        .unwrap();
    assert_eq!(value, "dark");
}