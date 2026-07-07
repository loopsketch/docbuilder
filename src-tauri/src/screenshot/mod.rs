use chrono::Utc;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

use crate::models::{CapturedImage, StepTarget};
use crate::storage::mark_dirty;
use crate::AppState;

pub use capture::{browser_window_title, capture_browser_window, click_caption_from_target, session_screenshots_dir};

mod capture;

pub fn add_image_to_session(
    state: &AppState,
    image: CapturedImage,
) -> Result<CapturedImage, String> {
    let mut app = state.inner.lock().map_err(|e| e.to_string())?;
    let session = app.current_session_mut()?;
    session.images.push(image.clone());
    Ok(image)
}

pub fn link_step_screenshot(
    app: &AppHandle,
    step_id: &str,
    file_path: &str,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut app_state = state.inner.lock().map_err(|e| e.to_string())?;
    let session = app_state.current_session_mut()?;
    if let Some(step) = session.steps.iter_mut().find(|s| s.id == step_id) {
        step.screenshot_path = Some(file_path.to_string());
    }
    Ok(())
}

pub fn create_click_capture(
    app: &AppHandle,
    session_id: &str,
    step_id: &str,
    window_id: &str,
    target: &Option<StepTarget>,
) -> Result<CapturedImage, String> {
    let image_id = Uuid::new_v4().to_string();
    let file_path = capture_browser_window(app, session_id, window_id, &image_id)?;
    let language = crate::settings::current_language(app);
    let caption = click_caption_from_target(&language, target);

    let image = CapturedImage {
        id: image_id,
        session_id: session_id.to_string(),
        step_id: Some(step_id.to_string()),
        timestamp: Utc::now().timestamp_millis(),
        file_path: file_path.to_string_lossy().to_string(),
        caption,
        source: "click".to_string(),
        window_id: Some(window_id.to_string()),
    };

    link_step_screenshot(app, step_id, &image.file_path)?;
    Ok(image)
}

pub fn create_manual_capture(
    app: &AppHandle,
    session_id: &str,
    window_id: &str,
    caption: String,
) -> Result<CapturedImage, String> {
    let image_id = Uuid::new_v4().to_string();
    let file_path = capture_browser_window(app, session_id, window_id, &image_id)?;

    Ok(CapturedImage {
        id: image_id,
        session_id: session_id.to_string(),
        step_id: None,
        timestamp: Utc::now().timestamp_millis(),
        file_path: file_path.to_string_lossy().to_string(),
        caption,
        source: "manual".to_string(),
        window_id: Some(window_id.to_string()),
    })
}

pub fn spawn_click_capture(
    app: AppHandle,
    session_id: String,
    step_id: String,
    window_id: String,
    target: Option<StepTarget>,
) {
    tauri::async_runtime::spawn(async move {
        let result = (|| {
            let state = app.state::<AppState>();
            let image = create_click_capture(&app, &session_id, &step_id, &window_id, &target)?;
            add_image_to_session(&state, image.clone())?;
            Ok::<CapturedImage, String>(image)
        })();

        match result {
            Ok(image) => {
                let _ = app.emit("image-captured", &image);
                mark_dirty(&app.state::<AppState>());
            }
            Err(error) => {
                let _ = app.emit("capture-error", error);
            }
        }
    });
}

#[tauri::command]
pub async fn capture_screenshot_manual(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    window_id: Option<String>,
) -> Result<CapturedImage, String> {
    let api_key = crate::settings::get_gemini_api_key(&app).ok().flatten();

    let window_id = window_id.unwrap_or_else(|| "main".to_string());
    let session_id = {
        let app_state = state.inner.lock().map_err(|e| e.to_string())?;
        app_state.current_session()?.id.clone()
    };

    let mut image = create_manual_capture(&app, &session_id, &window_id, String::new())?;
    let language = crate::settings::current_language(&app);
    let fallback = crate::i18n::user_message(&language, crate::i18n::UserMessage::ManualCapture)
        .to_string();
    image.caption = if let Some(api_key) = api_key {
        crate::ai::gemini::caption_image(&image.file_path, &api_key, &language)
            .await
            .unwrap_or(fallback)
    } else {
        fallback
    };

    add_image_to_session(&state, image.clone())?;
    app.emit("image-captured", &image)
        .map_err(|e| e.to_string())?;

    mark_dirty(&state);

    Ok(image)
}

#[tauri::command]
pub fn get_images(state: tauri::State<'_, AppState>) -> Result<Vec<CapturedImage>, String> {
    let app = state.inner.lock().map_err(|e| e.to_string())?;
    Ok(app.current_session()?.images.clone())
}

#[tauri::command]
pub fn update_image_caption(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    image_id: String,
    caption: String,
) -> Result<CapturedImage, String> {
    let image = {
        let mut app_state = state.inner.lock().map_err(|e| e.to_string())?;
        let session = app_state.current_session_mut()?;
        let image = session
            .images
            .iter_mut()
            .find(|image| image.id == image_id)
            .ok_or_else(|| {
                crate::i18n::user_message(
                    &crate::settings::current_language(&app),
                    crate::i18n::UserMessage::ImageNotFound,
                )
                .to_string()
            })?;
        image.caption = caption.trim().to_string();
        image.clone()
    };

    app.emit("image-updated", &image)
        .map_err(|e| e.to_string())?;
    mark_dirty(&state);
    Ok(image)
}
