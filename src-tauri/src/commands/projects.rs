//! Project commands: create, list, get, update, delete, and project files.

use tauri::State;

use super::conversation_inputs::UpdateProject;
use crate::core::{AppResult, AppState};
use crate::database::models::{Project, ProjectFile};
use crate::database::repo;

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectCreated {
    pub id: String,
}

/// Create a new project.
#[tauri::command]
pub async fn create_project(
    state: State<'_, AppState>,
    name: String,
    description: Option<String>,
    instructions: Option<String>,
    path: Option<String>,
    model_id: Option<String>,
    provider_id: Option<String>,
) -> AppResult<ProjectCreated> {
    let id = crate::core::next_id();
    repo::create_project(
        &state.db,
        &id,
        &name,
        description.as_deref(),
        instructions.as_deref(),
        path.as_deref(),
        model_id.as_deref(),
        provider_id.as_deref(),
    )
    .await?;
    Ok(ProjectCreated { id })
}

/// List all projects.
#[tauri::command]
pub async fn list_projects(state: State<'_, AppState>) -> AppResult<Vec<Project>> {
    repo::list_projects(&state.db).await
}

/// Get a project by ID.
#[tauri::command]
pub async fn get_project(state: State<'_, AppState>, id: String) -> AppResult<Project> {
    repo::get_project(&state.db, &id).await
}

/// Update project metadata.
#[tauri::command]
pub async fn update_project(
    state: State<'_, AppState>,
    payload: UpdateProject,
) -> AppResult<()> {
    repo::update_project(
        &state.db,
        &payload.id,
        payload.name.as_deref(),
        payload.description.as_deref(),
        payload.instructions.as_deref(),
        payload.path.as_deref(),
    )
    .await
}

/// Delete a project (and cascade its files / orphan conversations).
#[tauri::command]
pub async fn delete_project(state: State<'_, AppState>, id: String) -> AppResult<()> {
    repo::delete_project(&state.db, &id).await
}

/// Attach a reference file to a project.
#[tauri::command]
pub async fn attach_project_file(
    state: State<'_, AppState>,
    project_id: String,
    path: String,
    mime_type: Option<String>,
    size_bytes: Option<i64>,
) -> AppResult<()> {
    let id = crate::core::next_id();
    repo::attach_project_file(
        &state.db,
        &id,
        &project_id,
        &path,
        mime_type.as_deref(),
        size_bytes,
    )
    .await
}

/// List files attached to a project.
#[tauri::command]
pub async fn list_project_files(
    state: State<'_, AppState>,
    project_id: String,
) -> AppResult<Vec<ProjectFile>> {
    repo::list_project_files(&state.db, &project_id).await
}

/// Remove a reference file from a project.
#[tauri::command]
pub async fn remove_project_file(state: State<'_, AppState>, id: String) -> AppResult<()> {
    repo::remove_project_file(&state.db, &id).await
}