mod ai;
mod browser;
mod export;
mod i18n;
mod menu;
mod models;
mod recorder;
mod screenshot;
mod settings;
mod storage;

use std::sync::Mutex;

use chrono::Utc;
use tauri::{Emitter, Manager, RunEvent};
use models::Session;
use browser::BrowserManager;
use storage::{autosave, restore_autosave, WorkspaceMeta};
use uuid::Uuid;

pub struct AppStateInner {
    pub sessions: Vec<Session>,
    pub current_session_id: String,
    pub browser: BrowserManager,
    pub workspace: WorkspaceMeta,
}

impl AppStateInner {
    pub fn new() -> Self {
        let session = Self::build_session(None);
        let current_session_id = session.id.clone();
        Self {
            sessions: vec![session],
            current_session_id,
            browser: BrowserManager::new(),
            workspace: WorkspaceMeta::default(),
        }
    }

    pub fn build_session(name: Option<String>) -> Session {
        Session {
            id: Uuid::new_v4().to_string(),
            name: name.unwrap_or_else(|| "Untitled Session".to_string()),
            started_at: Utc::now().timestamp_millis(),
            is_recording: false,
            steps: Vec::new(),
            images: Vec::new(),
            generated_markdown: None,
        }
    }

    pub fn create_session(&mut self, name: Option<String>) -> Session {
        let session = Self::build_session(name);
        self.current_session_id = session.id.clone();
        self.sessions.push(session.clone());
        session
    }

    pub fn current_session(&self) -> Result<&Session, String> {
        self.sessions
            .iter()
            .find(|s| s.id == self.current_session_id)
            .ok_or_else(|| "Current session not found".to_string())
    }

    pub fn current_session_mut(&mut self) -> Result<&mut Session, String> {
        let id = self.current_session_id.clone();
        self.sessions
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or_else(|| "Current session not found".to_string())
    }
}

pub struct AppState {
    pub inner: Mutex<AppStateInner>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    dotenvy::dotenv().ok();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .menu(|app| menu::build_menu(app, settings::Language::default()))
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            if menu::is_settings_menu_event(id) {
                let _ = app.emit_to("main", "navigate-settings", ());
            } else if menu::is_file_new_event(id) {
                let _ = app.emit_to("main", "file-new-request", ());
            } else if menu::is_file_open_event(id) {
                let _ = app.emit_to("main", "file-open-request", ());
            } else if menu::is_file_save_event(id) {
                let _ = app.emit_to("main", "file-save-request", ());
            }
        })
        .manage(AppState {
            inner: Mutex::new(AppStateInner::new()),
        })
        .setup(|app| {
            let handle = app.handle().clone();

            if let Some(sidebar) = app.get_webview("main") {
                let shell = sidebar.window();
                let _ = shell.set_size(tauri::Size::Logical(tauri::LogicalSize {
                    width: 1280.0,
                    height: 800.0,
                }));

                let resize_handle = handle.clone();
                shell.on_window_event(move |event| {
                    if matches!(event, tauri::WindowEvent::Resized(_)) {
                        let _ = BrowserManager::layout_main_window(&resize_handle);
                    }
                    if matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                        let _ = autosave(&resize_handle);
                    }
                });
            }

            BrowserManager::create_embedded_main_browser(&handle)
                .map_err(|e| tauri::Error::from(std::io::Error::new(std::io::ErrorKind::Other, e)))?;

            if let Ok(settings) = settings::load(&handle) {
                let _ = BrowserManager::sync_browser_theme(&handle, &settings.theme);
            }

            let _ = menu::rebuild_menu(&handle);

            if let Ok(Some(snapshot)) = restore_autosave(&handle) {
                let _ = handle.emit("document-changed", snapshot);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            recorder::start_recording,
            recorder::stop_recording,
            recorder::record_step,
            recorder::get_steps,
            recorder::get_session,
            recorder::new_session,
            recorder::recorder_ready,
            browser::navigate_browser,
            browser::sync_browser_theme,
            browser::show_doc_preview,
            browser::hide_doc_preview,
            browser::refresh_doc_preview,
            browser::is_doc_preview_active,
            browser::open_popup_window,
            browser::list_browser_windows,
            ai::generate_document,
            ai::get_generated_markdown,
            ai::update_generated_markdown,
            export::markdown::export_markdown,
            settings::get_settings,
            settings::save_gemini_api_key,
            settings::clear_gemini_api_key,
            settings::save_theme,
            settings::save_language,
            screenshot::capture_screenshot_manual,
            screenshot::get_images,
            screenshot::update_image_caption,
            storage::workspace::get_workspace_info,
            storage::workspace::new_document,
            storage::workspace::open_document,
            storage::workspace::save_document,
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|app_handle, event| {
            if matches!(event, RunEvent::ExitRequested { .. } | RunEvent::Exit) {
                let _ = autosave(app_handle);
            }
        });
}
