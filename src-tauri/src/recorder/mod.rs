pub mod script;

use chrono::Utc;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::models::{IncomingStep, RecordedStep, Session};
use crate::screenshot;
use crate::storage::mark_dirty;
use crate::AppState;

pub fn recorder_script(window_id: &str, parent_window_id: Option<&str>) -> String {
    script::build_recorder_script(window_id, parent_window_id)
}

#[tauri::command]
pub fn start_recording(state: State<'_, AppState>) -> Result<(), String> {
    let mut app = state.inner.lock().map_err(|e| e.to_string())?;
    let session = app.current_session_mut()?;
    session.is_recording = true;
    Ok(())
}

#[tauri::command]
pub fn stop_recording(state: State<'_, AppState>) -> Result<(), String> {
    let mut app = state.inner.lock().map_err(|e| e.to_string())?;
    let session = app.current_session_mut()?;
    session.is_recording = false;
    Ok(())
}

#[tauri::command]
pub fn record_step(
    app: AppHandle,
    state: State<'_, AppState>,
    step: IncomingStep,
) -> Result<(), String> {
    let (recorded, should_capture) = {
        let mut app_state = state.inner.lock().map_err(|e| e.to_string())?;
        let session = app_state.current_session_mut()?;
        if !session.is_recording {
            return Ok(());
        }

        let recorded = RecordedStep {
            id: Uuid::new_v4().to_string(),
            session_id: session.id.clone(),
            window_id: step.window_id.clone(),
            parent_window_id: step.parent_window_id,
            timestamp: Utc::now().timestamp_millis(),
            action: step.action.clone(),
            url: step.url,
            title: step.title,
            target: step.target.clone(),
            value: step.value,
            screenshot_path: None,
        };
        session.steps.push(recorded.clone());
        let should_capture = step.action == "click";
        (recorded, should_capture)
    };

    if should_capture {
        screenshot::spawn_click_capture(
            app.clone(),
            recorded.session_id.clone(),
            recorded.id.clone(),
            recorded.window_id.clone(),
            recorded.target.clone(),
        );
    }

    mark_dirty(&state);

    app.emit("step-recorded", &recorded)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_steps(state: State<'_, AppState>) -> Result<Vec<RecordedStep>, String> {
    let app = state.inner.lock().map_err(|e| e.to_string())?;
    let session = app.current_session()?;
    Ok(session.steps.clone())
}

#[tauri::command]
pub fn get_session(state: State<'_, AppState>) -> Result<Session, String> {
    let app = state.inner.lock().map_err(|e| e.to_string())?;
    Ok(app.current_session()?.clone())
}

#[tauri::command]
pub fn new_session(state: State<'_, AppState>, name: Option<String>) -> Result<Session, String> {
    let mut app = state.inner.lock().map_err(|e| e.to_string())?;
    let session = app.create_session(name);
    app.workspace.file_path = None;
    app.workspace.dirty = false;
    Ok(session)
}

#[tauri::command]
pub fn recorder_ready(app: AppHandle, window_id: String) -> Result<(), String> {
    app.emit("recorder-ready", window_id)
        .map_err(|e| e.to_string())?;
    Ok(())
}
