//! File assistant commands: sandboxed read/write/list within project folders.
//!
//! All filesystem access is restricted to configured project roots
//! (`projects.path` and the `files.roots` setting). Paths are canonicalized and
//! must resolve inside an allowed root.

use std::path::{Path, PathBuf};

use tauri::State;

use crate::core::{AppError, AppResult, AppState};
use crate::database;

async fn allowed_roots(state: &AppState) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(projects) = database::repo::list_projects(&state.db).await {
        for p in projects {
            if let Some(path) = p.path {
                let pb = PathBuf::from(path);
                if pb.is_dir() {
                    roots.push(pb);
                }
            }
        }
    }
    if let Some(extra) = state.get_setting("files.roots").await {
        for line in extra.split([';', '\n']) {
            let t = line.trim();
            if t.is_empty() {
                continue;
            }
            let pb = PathBuf::from(t);
            if pb.is_dir() {
                roots.push(pb);
            }
        }
    }
    roots
}

/// Canonicalize a target and ensure it lives under one of the allowed roots.
fn ensure_allowed(roots: &[PathBuf], target: &Path) -> AppResult<PathBuf> {
    if roots.is_empty() {
        return Err(AppError::invalid(
            "no allowed folders configured. Set a project folder or files.roots.",
        ));
    }
    let canonical = if target.exists() {
        std::fs::canonicalize(target)
    } else {
        let parent = target.parent().unwrap_or_else(|| Path::new("."));
        std::fs::canonicalize(parent).map(|p| p.join(target.file_name().unwrap_or_default()))
    }
    .map_err(|e| AppError::invalid(format!("cannot resolve path: {e}")))?;

    for root in roots {
        if let Ok(canon_root) = std::fs::canonicalize(root) {
            if canonical.starts_with(&canon_root) {
                return Ok(canonical);
            }
        }
    }
    Err(AppError::invalid(
        "path is outside the allowed project folders",
    ))
}

/// Strip the Windows extended-length prefix (`\\?\`) for display.
fn display_path(p: &Path) -> String {
    let s = p.display().to_string();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

#[tauri::command]
pub async fn fs_allowed_roots(state: State<'_, AppState>) -> AppResult<Vec<String>> {
    Ok(allowed_roots(&state)
        .await
        .iter()
        .map(|p| p.display().to_string())
        .collect())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileContent {
    pub path: String,
    pub content: String,
    pub size_bytes: u64,
    pub truncated: bool,
}

#[tauri::command]
pub async fn fs_read(
    state: State<'_, AppState>,
    path: String,
    max_bytes: Option<u64>,
) -> AppResult<FileContent> {
    let roots = allowed_roots(&state).await;
    let target = ensure_allowed(&roots, Path::new(&path))?;
    if !target.is_file() {
        return Err(AppError::invalid("not a file"));
    }
    let limit = max_bytes.unwrap_or(2 * 1024 * 1024) as usize;
    let bytes = std::fs::read(&target)?;
    let truncated = bytes.len() > limit;
    let slice = if truncated {
        &bytes[..limit]
    } else {
        &bytes[..]
    };
    Ok(FileContent {
        path: display_path(&target),
        content: String::from_utf8_lossy(slice).into_owned(),
        size_bytes: bytes.len() as u64,
        truncated,
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteResult {
    pub path: String,
    pub size_bytes: u64,
}

#[tauri::command]
pub async fn fs_write(
    state: State<'_, AppState>,
    path: String,
    content: String,
) -> AppResult<WriteResult> {
    let roots = allowed_roots(&state).await;
    let target = ensure_allowed(&roots, Path::new(&path))?;
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&target, content.as_bytes())?;
    Ok(WriteResult {
        path: display_path(&target),
        size_bytes: content.len() as u64,
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirEntryInfo {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size_bytes: u64,
}

#[tauri::command]
pub async fn fs_list(state: State<'_, AppState>, dir: String) -> AppResult<Vec<DirEntryInfo>> {
    let roots = allowed_roots(&state).await;
    let target = ensure_allowed(&roots, Path::new(&dir))?;
    if !target.is_dir() {
        return Err(AppError::invalid("not a directory"));
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&target)? {
        let entry = entry?;
        let path = entry.path();
        let meta = entry.metadata().ok();
        out.push(DirEntryInfo {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: display_path(&path),
            is_dir: meta.as_ref().map(|m| m.is_dir()).unwrap_or(false),
            size_bytes: meta.map(|m| m.len()).unwrap_or(0),
        });
    }
    out.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.cmp(&b.name)));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sandbox_allows_inside_and_blocks_outside() {
        let base = std::env::temp_dir().join(format!("nexus-fs-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&base).unwrap();
        let inside = base.join("a.txt");
        std::fs::write(&inside, b"hi").unwrap();

        let roots = vec![base.clone()];
        assert!(ensure_allowed(&roots, &inside).is_ok());

        let outside = std::env::temp_dir().join(format!("nexus-out-{}.txt", uuid::Uuid::new_v4()));
        std::fs::write(&outside, b"x").unwrap();
        assert!(ensure_allowed(&roots, &outside).is_err());

        let _ = std::fs::remove_dir_all(&base);
        let _ = std::fs::remove_file(&outside);
    }

    #[test]
    fn empty_roots_rejects_everything() {
        assert!(ensure_allowed(&[], &std::env::temp_dir()).is_err());
    }
}
