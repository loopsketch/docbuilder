pub mod gemini;

use tauri::{AppHandle, State};

use crate::storage::mark_dirty;
use crate::AppState;

#[tauri::command]
pub async fn generate_document(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let api_key = crate::settings::get_gemini_api_key(&app)?
        .ok_or_else(|| {
            let language = crate::settings::current_language(&app);
            crate::i18n::user_message(
                &language,
                crate::i18n::UserMessage::ApiKeyMissingConfigured,
            )
            .to_string()
        })?;

    let language = crate::settings::current_language(&app);
    let (steps, images, session_id) = {
        let app = state.inner.lock().map_err(|e| e.to_string())?;
        let session = app.current_session()?;
        (
            session.steps.clone(),
            session.images.clone(),
            session.id.clone(),
        )
    };

    let markdown = gemini::generate_document(&steps, &images, &api_key, &language).await?;

    {
        let mut app = state.inner.lock().map_err(|e| e.to_string())?;
        if let Some(session) = app.sessions.iter_mut().find(|s| s.id == session_id) {
            session.generated_markdown = Some(markdown.clone());
        }
    }

    mark_dirty(&state);

    Ok(markdown)
}

#[tauri::command]
pub fn get_generated_markdown(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let app = state.inner.lock().map_err(|e| e.to_string())?;
    Ok(app.current_session()?.generated_markdown.clone())
}

#[tauri::command]
pub fn update_generated_markdown(
    app: AppHandle,
    state: State<'_, AppState>,
    markdown: String,
) -> Result<(), String> {
    let preview_active = {
        let mut app_state = state.inner.lock().map_err(|e| e.to_string())?;
        let session = app_state.current_session_mut()?;
        session.generated_markdown = Some(markdown.clone());
        app_state.browser.is_doc_preview_active()
    };

    mark_dirty(&state);

    if preview_active {
        crate::browser::BrowserManager::refresh_doc_preview(&app, &markdown)?;
    }

    Ok(())
}
