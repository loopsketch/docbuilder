use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::browser::BrowserManager;
use crate::models::Session;
use crate::settings;
use crate::AppState;

use super::docb::{self, DocbPackage, APP_NAME, FORMAT_VERSION};

#[derive(Debug, Clone, Default)]
pub struct WorkspaceMeta {
    pub file_path: Option<PathBuf>,
    pub dirty: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceInfo {
    pub file_path: Option<String>,
    pub file_name: Option<String>,
    pub dirty: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DocumentSnapshot {
    pub session: Session,
    pub last_url: String,
    pub markdown: Option<String>,
    pub workspace: WorkspaceInfo,
}

pub fn mark_dirty(state: &State<'_, AppState>) {
    if let Ok(mut app) = state.inner.lock() {
        app.workspace.dirty = true;
    }
}

pub fn autosave_path(app: &AppHandle) -> Result<PathBuf, String> {
    let mut path = app.path().app_data_dir().map_err(|e| e.to_string())?;
    path.push("docbuilder");
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    path.push("autosave.docb");
    Ok(path)
}

fn workspace_info(meta: &WorkspaceMeta) -> WorkspaceInfo {
    let file_path = meta
        .file_path
        .as_ref()
        .map(|path| path.to_string_lossy().to_string());
    let file_name = meta
        .file_path
        .as_ref()
        .and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().to_string())
        });
    WorkspaceInfo {
        file_path,
        file_name,
        dirty: meta.dirty,
    }
}

fn snapshot_from_state(app: &AppHandle, state: &AppState) -> Result<DocumentSnapshot, String> {
    let app_state = state.inner.lock().map_err(|e| e.to_string())?;
    let session = app_state.current_session()?.clone();
    let settings = settings::load(app).unwrap_or_default();
    Ok(DocumentSnapshot {
        markdown: session.generated_markdown.clone(),
        last_url: settings.last_url,
        workspace: workspace_info(&app_state.workspace),
        session,
    })
}

fn apply_package(
    app: &AppHandle,
    state: &State<'_, AppState>,
    package: DocbPackage,
    file_path: Option<PathBuf>,
) -> Result<DocumentSnapshot, String> {
    let last_url = package.last_url.clone();
    let mut session = package.session;
    if let Some(name) = file_path
        .as_ref()
        .and_then(|path| path.file_stem())
        .and_then(|stem| stem.to_str())
    {
        session.name = name.to_string();
    }

    {
        let mut app_state = state.inner.lock().map_err(|e| e.to_string())?;
        app_state.sessions = vec![session.clone()];
        app_state.current_session_id = session.id.clone();
        app_state.workspace.file_path = file_path;
        app_state.workspace.dirty = false;
    }

    if let Ok(mut settings) = settings::load(app) {
        settings.last_url = last_url.clone();
        let _ = settings::save(app, &settings);
    }

    let _ = BrowserManager::hide_doc_preview(app);
    let _ = BrowserManager::navigate(app, "main", &last_url);

    snapshot_from_state(app, state)
}

pub fn save_current(
    app: &AppHandle,
    state: &State<'_, AppState>,
    path: &Path,
) -> Result<DocumentSnapshot, String> {
    let (session, last_url) = {
        let app_state = state.inner.lock().map_err(|e| e.to_string())?;
        let session = app_state.current_session()?.clone();
        let last_url = settings::load(app)
            .map(|settings| settings.last_url)
            .unwrap_or_default();
        (session, last_url)
    };

    let packaged_session = docb::build_package(&session, &last_url);
    let package = DocbPackage {
        format_version: FORMAT_VERSION,
        app: APP_NAME.to_string(),
        saved_at: Utc::now().timestamp_millis(),
        last_url: last_url.clone(),
        session: packaged_session,
    };

    docb::write_package(path, &package, &session, app)?;

    {
        let mut app_state = state.inner.lock().map_err(|e| e.to_string())?;
        app_state.workspace.file_path = Some(path.to_path_buf());
        app_state.workspace.dirty = false;
        if let Ok(session_mut) = app_state.current_session_mut() {
            session_mut.is_recording = false;
        }
    }

    snapshot_from_state(app, state)
}

pub fn autosave(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let path = autosave_path(app)?;
    let _ = save_current(app, &state, &path)?;
    Ok(())
}

pub fn restore_autosave(app: &AppHandle) -> Result<Option<DocumentSnapshot>, String> {
    let path = autosave_path(app)?;
    if !path.exists() {
        return Ok(None);
    }

    let state = app.state::<AppState>();
    let (package, _) = docb::read_package(&path, app)?;
    let snapshot = apply_package(app, &state, package, None)?;
    Ok(Some(snapshot))
}

fn pick_open_path(app: &AppHandle) -> Result<PathBuf, String> {
    let strings = crate::i18n::dialog_strings(&crate::settings::current_language(app));
    let picked = app
        .dialog()
        .file()
        .set_title(strings.open_title)
        .add_filter(strings.file_filter, &["docb"])
        .blocking_pick_file()
        .ok_or_else(|| strings.no_file_selected.to_string())?;
    picked.into_path().map_err(|e| e.to_string())
}

fn pick_save_path(app: &AppHandle, default_name: &str) -> Result<PathBuf, String> {
    let strings = crate::i18n::dialog_strings(&crate::settings::current_language(app));
    let picked = app
        .dialog()
        .file()
        .set_title(strings.save_title)
        .add_filter(strings.file_filter, &["docb"])
        .set_file_name(default_name)
        .blocking_save_file()
        .ok_or_else(|| strings.no_save_path.to_string())?;
    let mut path = picked.into_path().map_err(|e| e.to_string())?;

    if path.extension().is_none() {
        path.set_extension("docb");
    }

    Ok(path)
}

fn default_save_name(state: &State<'_, AppState>) -> String {
    let app_state = state.inner.lock().ok();
    if let Some(app_state) = app_state {
        if let Some(path) = &app_state.workspace.file_path {
            if let Some(name) = path.file_name().and_then(|value| value.to_str()) {
                return name.to_string();
            }
        }
        if let Ok(session) = app_state.current_session() {
            let stem = session
                .name
                .chars()
                .map(|ch| if ch.is_whitespace() { '_' } else { ch })
                .collect::<String>();
            if !stem.is_empty() {
                return format!("{stem}.docb");
            }
        }
    }
    "Untitled.docb".to_string()
}

#[tauri::command]
pub fn get_workspace_info(state: State<'_, AppState>) -> Result<WorkspaceInfo, String> {
    let app_state = state.inner.lock().map_err(|e| e.to_string())?;
    Ok(workspace_info(&app_state.workspace))
}

#[tauri::command]
pub fn new_document(app: AppHandle, state: State<'_, AppState>) -> Result<DocumentSnapshot, String> {
    let last_url = settings::load(&app)
        .map(|settings| settings.last_url)
        .unwrap_or_else(|_| "https://example.com".to_string());

    let _session = {
        let mut app_state = state.inner.lock().map_err(|e| e.to_string())?;
        let session = crate::AppStateInner::build_session(None);
        app_state.sessions = vec![session.clone()];
        app_state.current_session_id = session.id.clone();
        app_state.workspace.file_path = None;
        app_state.workspace.dirty = false;
        session
    };

    let _ = BrowserManager::hide_doc_preview(&app);
    let _ = BrowserManager::navigate(&app, "main", &last_url);

    let snapshot = snapshot_from_state(&app, &state)?;
    emit_document_snapshot(&app, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub fn open_document(
    app: AppHandle,
    state: State<'_, AppState>,
    path: Option<String>,
) -> Result<DocumentSnapshot, String> {
    let path = match path {
        Some(value) => PathBuf::from(value),
        None => pick_open_path(&app)?,
    };

    let (package, _) = docb::read_package(&path, &app)?;
    let snapshot = apply_package(&app, &state, package, Some(path))?;
    emit_document_snapshot(&app, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub fn save_document(
    app: AppHandle,
    state: State<'_, AppState>,
    path: Option<String>,
) -> Result<DocumentSnapshot, String> {
    let target = match path {
        Some(value) => {
            let mut path = PathBuf::from(value);
            if path.extension().is_none() {
                path.set_extension("docb");
            }
            path
        }
        None => {
            let existing = {
                let app_state = state.inner.lock().map_err(|e| e.to_string())?;
                app_state.workspace.file_path.clone()
            };
            if let Some(path) = existing {
                path
            } else {
                pick_save_path(&app, &default_save_name(&state))?
            }
        }
    };

    let snapshot = save_current(&app, &state, &target)?;
    emit_document_snapshot(&app, &snapshot);
    Ok(snapshot)
}

pub fn emit_document_snapshot(app: &AppHandle, snapshot: &DocumentSnapshot) {
    let _ = app.emit("document-changed", snapshot);
}
