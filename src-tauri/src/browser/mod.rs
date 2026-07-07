use std::collections::HashMap;
use std::path::Path;

use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Theme, WebviewBuilder, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, Window,
};
use tauri::utils::config::Color;
use tauri::webview::PageLoadEvent;
use url::Url;
use uuid::Uuid;

use crate::models::{BrowserWindowInfo, CapturedImage, RecordedStep};
use crate::recorder;
use crate::screenshot::browser_window_title;
use crate::settings::ThemePreference;
use crate::AppState;

const BROWSER_START_PAGE: &str = "browser-start.html";
const DOC_PREVIEW_PAGE: &str = "doc-preview.html";
const POPUP_DEFAULT_URL: &str = "https://example.com";
pub const SIDEBAR_WIDTH: f64 = 380.0;

pub struct BrowserManager {
    windows: HashMap<String, BrowserWindowInfo>,
    doc_preview_active: bool,
    url_before_doc_preview: Option<String>,
    app_page_origin: Option<Url>,
    pending_doc_preview_markdown: Option<String>,
}

impl BrowserManager {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
            doc_preview_active: false,
            url_before_doc_preview: None,
            app_page_origin: None,
            pending_doc_preview_markdown: None,
        }
    }

    pub fn is_doc_preview_active(&self) -> bool {
        self.doc_preview_active
    }

    pub fn list(&self) -> Vec<BrowserWindowInfo> {
        self.windows.values().cloned().collect()
    }

    pub fn main_shell_window(app: &AppHandle) -> Result<Window, String> {
        app.get_webview("main")
            .ok_or_else(|| "Main window not found".to_string())
            .map(|webview| webview.window())
    }

    pub fn create_embedded_main_browser(app: &AppHandle) -> Result<(), String> {
        let window_id = "main".to_string();
        let label = browser_label(&window_id);

        if app.get_webview(&label).is_some() {
            return Self::layout_main_window(app);
        }

        let shell = Self::main_shell_window(app)?;
        let theme = crate::settings::load(app)?.theme;
        let dark = resolve_dark_mode(app, &theme)?;
        let script = recorder::recorder_script(&window_id, None);

        let (browser_width, browser_height) = browser_bounds(&shell)?;

        let app_handle = app.clone();
        let webview_builder = WebviewBuilder::new(&label, browser_start_url(app, dark)?)
            .initialization_script(&script)
            .background_color(browser_background_color(dark))
            .on_page_load(move |webview, payload| {
                if payload.event() != PageLoadEvent::Finished {
                    return;
                }
                if !is_doc_preview_url(payload.url().as_str()) {
                    return;
                }
                if let Some(markdown) = take_pending_preview_markdown(&app_handle) {
                    inject_doc_preview_markdown(&webview, &markdown);
                }
            });

        shell
            .add_child(
                webview_builder,
                LogicalPosition::new(SIDEBAR_WIDTH, 0.0),
                LogicalSize::new(browser_width, browser_height),
            )
            .map_err(|e| e.to_string())?;

        let info = BrowserWindowInfo {
            id: window_id.clone(),
            label: label.clone(),
            parent_id: None,
            url: BROWSER_START_PAGE.to_string(),
        };

        if let Some(state) = app.try_state::<AppState>() {
            if let Ok(mut app_state) = state.inner.lock() {
                app_state.browser.windows.insert(window_id, info);
            }
        }

        Self::layout_main_window(app)?;

        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            BrowserManager::capture_app_page_origin(&handle);
        });

        Ok(())
    }

    fn capture_app_page_origin(app: &AppHandle) {
        let Some(state) = app.try_state::<AppState>() else {
            return;
        };
        let Ok(mut app_state) = state.inner.lock() else {
            return;
        };
        if app_state.browser.app_page_origin.is_some() {
            return;
        }
        let label = browser_label("main");
        let Some(webview) = app.get_webview(&label) else {
            return;
        };
        let Ok(current) = webview.url() else {
            return;
        };
        if is_browser_start_url(&current) {
            app_state.browser.app_page_origin = Some(origin_url(&current));
        }
    }

    pub fn sync_browser_theme(app: &AppHandle, theme: &ThemePreference) -> Result<(), String> {
        let dark = resolve_dark_mode(app, theme)?;
        let label = browser_label("main");
        let Some(browser) = app.get_webview(&label) else {
            return Ok(());
        };

        let bg = browser_background_color(dark);
        browser
            .set_background_color(Some(bg))
            .map_err(|e| e.to_string())?;

        if let Ok(current) = browser.url() {
            if is_browser_start_url(&current) || is_doc_preview_url(current.as_str()) {
                let mode = if dark { "dark" } else { "light" };
                browser
                    .eval(format!(
                        "document.documentElement.dataset.mode='{mode}';document.documentElement.style.colorScheme='{mode}';"
                    ))
                    .map_err(|e| e.to_string())?;
            }
        }

        Ok(())
    }

    pub fn layout_main_window(app: &AppHandle) -> Result<(), String> {
        let shell = Self::main_shell_window(app)?;
        let (browser_width, browser_height) = browser_bounds(&shell)?;

        if let Some(sidebar) = app.get_webview("main") {
            sidebar
                .set_position(LogicalPosition::new(0.0, 0.0))
                .map_err(|e| e.to_string())?;
            sidebar
                .set_size(LogicalSize::new(SIDEBAR_WIDTH, browser_height))
                .map_err(|e| e.to_string())?;
        }

        if let Some(browser) = app.get_webview(&browser_label("main")) {
            browser
                .set_position(LogicalPosition::new(SIDEBAR_WIDTH, 0.0))
                .map_err(|e| e.to_string())?;
            browser
                .set_size(LogicalSize::new(browser_width, browser_height))
                .map_err(|e| e.to_string())?;
        }

        Ok(())
    }

    pub fn create_popup(
        app: &AppHandle,
        url: &str,
        parent_id: &str,
        _window_name: &str,
    ) -> Result<BrowserWindowInfo, String> {
        let id = Uuid::new_v4().to_string();
        create_popup_window(app, &id, Some(parent_id), url)?;
        app.state::<AppState>()
            .inner
            .lock()
            .map_err(|e| e.to_string())?
            .browser
            .windows
            .get(&id)
            .cloned()
            .ok_or_else(|| "Failed to track popup window".to_string())
    }

    pub fn navigate(app: &AppHandle, window_id: &str, url: &str) -> Result<(), String> {
        if window_id == "main" {
            if let Some(state) = app.try_state::<AppState>() {
                if let Ok(mut app_state) = state.inner.lock() {
                    if app_state.browser.doc_preview_active {
                        app_state.browser.doc_preview_active = false;
                        app_state.browser.url_before_doc_preview = None;
                    }
                }
            }
        }

        let label = browser_label(window_id);
        let parsed: Url = url
            .parse()
            .map_err(|_| format!("Invalid URL: {url}"))?;

        if let Some(webview) = app.get_webview(&label) {
            webview.navigate(parsed).map_err(|e| e.to_string())?;
        } else if let Some(window) = app.get_webview_window(&label) {
            window.navigate(parsed).map_err(|e| e.to_string())?;
        } else {
            return Err(format!("Browser window not found: {window_id}"));
        }

        if let Some(state) = app.try_state::<AppState>() {
            if let Ok(mut app_state) = state.inner.lock() {
                if let Some(info) = app_state.browser.windows.get_mut(window_id) {
                    info.url = url.to_string();
                }
            }
        }

        Ok(())
    }

    pub fn show_doc_preview(
        app: &AppHandle,
        markdown: &str,
        is_recording: bool,
    ) -> Result<(), String> {
        if is_recording {
            let language = crate::settings::current_language(app);
            return Err(crate::i18n::user_message(
                &language,
                crate::i18n::UserMessage::PreviewWhileRecording,
            )
            .to_string());
        }

        if markdown.trim().is_empty() {
            let language = crate::settings::current_language(app);
            return Err(crate::i18n::user_message(
                &language,
                crate::i18n::UserMessage::PreviewNoDocument,
            )
            .to_string());
        }

        let label = browser_label("main");
        let webview = app
            .get_webview(&label)
            .ok_or_else(|| "Browser window not found: main".to_string())?;

        let current_url = webview.url().ok().map(|url| url.to_string());
        let theme = crate::settings::load(app)?.theme;
        let dark = resolve_dark_mode(app, &theme)?;
        let preview_url = build_doc_preview_url(app, dark)?;

        let images = session_images(app)?;
        let preview_markdown = rewrite_markdown_image_urls(markdown, &images);

        {
            let Some(state) = app.try_state::<AppState>() else {
                return Err("App state not found".to_string());
            };
            let mut app_state = state.inner.lock().map_err(|e| e.to_string())?;
            if !app_state.browser.doc_preview_active {
                app_state.browser.url_before_doc_preview = current_url;
            }
            app_state.browser.doc_preview_active = true;
            app_state.browser.pending_doc_preview_markdown = Some(preview_markdown.clone());
        }

        webview.navigate(preview_url).map_err(|e| e.to_string())?;
        schedule_doc_preview_injection(webview.clone(), preview_markdown);

        Ok(())
    }

    pub fn refresh_doc_preview(app: &AppHandle, markdown: &str) -> Result<(), String> {
        let is_active = {
            let Some(state) = app.try_state::<AppState>() else {
                return Ok(());
            };
            let app_state = state.inner.lock().map_err(|e| e.to_string())?;
            app_state.browser.is_doc_preview_active()
        };

        if !is_active {
            return Ok(());
        }

        let label = browser_label("main");
        let webview = app
            .get_webview(&label)
            .ok_or_else(|| "Browser window not found: main".to_string())?;

        let images = session_images(app).unwrap_or_default();
        let preview_markdown = rewrite_markdown_image_urls(markdown, &images);

        set_pending_preview_markdown(app, preview_markdown.clone());
        inject_doc_preview_markdown(&webview, &preview_markdown);
        Ok(())
    }

    pub fn hide_doc_preview(app: &AppHandle) -> Result<(), String> {
        let (was_active, restore_url) = {
            let Some(state) = app.try_state::<AppState>() else {
                return Ok(());
            };
            let mut app_state = state.inner.lock().map_err(|e| e.to_string())?;
            if !app_state.browser.doc_preview_active {
                return Ok(());
            }
            app_state.browser.doc_preview_active = false;
            app_state.browser.pending_doc_preview_markdown = None;
            let restore_url = app_state
                .browser
                .url_before_doc_preview
                .take()
                .filter(|url| !is_doc_preview_url(url))
                .or_else(|| {
                    crate::settings::load(app)
                        .ok()
                        .map(|settings| settings.last_url)
                        .filter(|url| !url.is_empty())
                })
                .unwrap_or_else(|| POPUP_DEFAULT_URL.to_string());
            (true, restore_url)
        };

        if was_active {
            Self::navigate(app, "main", &restore_url)?;
        }

        Ok(())
    }
}

fn browser_bounds(shell: &Window) -> Result<(f64, f64), String> {
    let size = shell.inner_size().map_err(|e| e.to_string())?;
    let scale = shell.scale_factor().map_err(|e| e.to_string())?;
    let logical_width = size.width as f64 / scale;
    let logical_height = size.height as f64 / scale;
    Ok((
        (logical_width - SIDEBAR_WIDTH).max(1.0),
        logical_height,
    ))
}

fn browser_label(window_id: &str) -> String {
    format!("browser-{window_id}")
}

fn browser_start_url(app: &AppHandle, dark: bool) -> Result<WebviewUrl, String> {
    let mode = if dark { "dark" } else { "light" };
    let lang = crate::settings::current_language(app).as_str();
    Ok(WebviewUrl::App(
        format!("{BROWSER_START_PAGE}?mode={mode}&lang={lang}").into(),
    ))
}

fn origin_url(url: &Url) -> Url {
    let mut origin = url.clone();
    origin.set_path("/");
    origin.set_query(None);
    origin.set_fragment(None);
    origin
}

fn get_app_page_origin(app: &AppHandle) -> Result<Option<Url>, String> {
    let Some(state) = app.try_state::<AppState>() else {
        return Ok(None);
    };
    let app_state = state.inner.lock().map_err(|e| e.to_string())?;
    Ok(app_state.browser.app_page_origin.clone())
}

fn set_app_page_origin(app: &AppHandle, origin: Url) -> Result<(), String> {
    let Some(state) = app.try_state::<AppState>() else {
        return Ok(());
    };
    let mut app_state = state.inner.lock().map_err(|e| e.to_string())?;
    app_state.browser.app_page_origin = Some(origin);
    Ok(())
}

fn take_pending_preview_markdown(app: &AppHandle) -> Option<String> {
    let state = app.try_state::<AppState>()?;
    let mut app_state = state.inner.lock().ok()?;
    app_state.browser.pending_doc_preview_markdown.take()
}

fn set_pending_preview_markdown(app: &AppHandle, markdown: String) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Ok(mut app_state) = state.inner.lock() else {
        return;
    };
    app_state.browser.pending_doc_preview_markdown = Some(markdown);
}

fn app_asset_preview_url(base: &Url, dark: bool) -> Result<Url, String> {
    let query = if dark { "mode=dark" } else { "mode=light" };
    let mut url = origin_url(base);
    url.set_path(&format!("/{DOC_PREVIEW_PAGE}"));
    url.set_query(Some(query));
    Ok(url)
}

fn default_app_base_url(app: &AppHandle) -> Result<Url, String> {
    #[cfg(dev)]
    if let Some(dev_url) = &app.config().build.dev_url {
        return Ok(dev_url.clone());
    }

    #[cfg(target_os = "windows")]
    {
        return Url::parse("http://tauri.localhost").map_err(|e| e.to_string());
    }

    #[cfg(not(target_os = "windows"))]
    {
        return Url::parse("tauri://localhost").map_err(|e| e.to_string());
    }
}

fn build_doc_preview_url(app: &AppHandle, dark: bool) -> Result<Url, String> {
    if let Some(origin) = get_app_page_origin(app)? {
        return app_asset_preview_url(&origin, dark);
    }

    BrowserManager::capture_app_page_origin(app);

    if let Some(origin) = get_app_page_origin(app)? {
        return app_asset_preview_url(&origin, dark);
    }

    let label = browser_label("main");
    if let Some(webview) = app.get_webview(&label) {
        if let Ok(current) = webview.url() {
            if is_browser_start_url(&current) || is_doc_preview_url(current.as_str()) {
                let origin = origin_url(&current);
                set_app_page_origin(app, origin.clone())?;
                return app_asset_preview_url(&origin, dark);
            }
        }
    }

    app_asset_preview_url(&default_app_base_url(app)?, dark)
}

fn is_doc_preview_url(url: &str) -> bool {
    url.contains(DOC_PREVIEW_PAGE)
}

fn session_images(app: &AppHandle) -> Result<Vec<CapturedImage>, String> {
    let Some(state) = app.try_state::<AppState>() else {
        return Err("App state not found".to_string());
    };
    let app_state = state.inner.lock().map_err(|e| e.to_string())?;
    Ok(app_state.current_session()?.images.clone())
}

fn encode_uri_component(input: &str) -> String {
    let mut encoded = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*'
            | b'\'' | b'(' | b')' => {
                encoded.push(byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

fn convert_file_src(file_path: &str) -> String {
    let encoded = encode_uri_component(file_path);
    #[cfg(any(target_os = "windows", target_os = "android"))]
    {
        format!("https://asset.localhost/{encoded}")
    }
    #[cfg(not(any(target_os = "windows", target_os = "android")))]
    {
        format!("asset://localhost/{encoded}")
    }
}

fn rewrite_markdown_image_urls(markdown: &str, images: &[CapturedImage]) -> String {
    let mut replacements: HashMap<String, String> = HashMap::new();

    for image in images {
        let path = Path::new(&image.file_path);
        if !path.exists() {
            continue;
        }

        let asset_url = convert_file_src(path.to_string_lossy().as_ref());
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_string();

        if file_name.is_empty() {
            continue;
        }

        replacements.insert(file_name.clone(), asset_url.clone());
        replacements.insert(format!("images/{file_name}"), asset_url.clone());
        replacements.insert(format!("{}.png", image.id), asset_url);
    }

    let mut keys: Vec<String> = replacements.keys().cloned().collect();
    keys.sort_by_key(|key| std::cmp::Reverse(key.len()));

    let mut result = markdown.to_string();
    for key in keys {
        let Some(url) = replacements.get(&key) else {
            continue;
        };
        result = result.replace(&format!("]({key})"), &format!("]({url})"));
    }

    result
}

fn inject_doc_preview_markdown(
    webview: &tauri::Webview<tauri::Wry>,
    markdown: &str,
) {
    let payload = serde_json::to_string(markdown).unwrap_or_else(|_| "\"\"".to_string());
    let script = format!(
        "(function(m,r){{function a(n){{if(typeof window.__DOCBUILDER_SET_MARKDOWN__==='function'){{window.__DOCBUILDER_SET_MARKDOWN__(m);return;}}if(n>0)setTimeout(()=>a(n-1),50);}}a(r);}})({payload},40);"
    );
    let _ = webview.eval(&script);
}

fn schedule_doc_preview_injection(webview: tauri::Webview<tauri::Wry>, markdown: String) {
    tauri::async_runtime::spawn(async move {
        for _ in 0..80 {
            let loaded = webview
                .url()
                .ok()
                .map(|url| is_doc_preview_url(url.as_str()))
                .unwrap_or(false);
            if loaded {
                inject_doc_preview_markdown(&webview, &markdown);
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                inject_doc_preview_markdown(&webview, &markdown);
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        inject_doc_preview_markdown(&webview, &markdown);
    });
}

fn browser_background_color(dark: bool) -> Color {
    if dark {
        Color(15, 23, 42, 255)
    } else {
        Color(241, 245, 249, 255)
    }
}

fn resolve_dark_mode(app: &AppHandle, theme: &ThemePreference) -> Result<bool, String> {
    match theme {
        ThemePreference::Dark => Ok(true),
        ThemePreference::Light => Ok(false),
        ThemePreference::System => {
            let shell = BrowserManager::main_shell_window(app)?;
            Ok(matches!(
                shell.theme().map_err(|e| e.to_string())?,
                Theme::Dark
            ))
        }
    }
}

fn is_browser_start_url(url: &Url) -> bool {
    url.as_str().contains(BROWSER_START_PAGE)
}

fn create_popup_window(
    app: &AppHandle,
    window_id: &str,
    parent_id: Option<&str>,
    url: &str,
) -> Result<WebviewWindow, String> {
    let label = browser_label(window_id);
    let parsed_url = url
        .parse()
        .map_err(|_| format!("Invalid URL: {url}"))?;
    let script = recorder::recorder_script(window_id, parent_id);

    let mut builder = WebviewWindowBuilder::new(app, &label, WebviewUrl::External(parsed_url))
        .title(browser_window_title(window_id))
        .initialization_script(&script)
        .inner_size(800.0, 600.0);

    if let Ok(shell) = BrowserManager::main_shell_window(app) {
        if let Ok(pos) = shell.outer_position() {
            if let Ok(size) = shell.outer_size() {
                builder = builder.position(
                    (pos.x + size.width as i32 + 20) as f64,
                    pos.y as f64,
                );
            }
        }
    }

    let window = builder.build().map_err(|e| e.to_string())?;

    let info = BrowserWindowInfo {
        id: window_id.to_string(),
        label: label.clone(),
        parent_id: parent_id.map(str::to_string),
        url: url.to_string(),
    };

    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut app_state) = state.inner.lock() {
            app_state.browser.windows.insert(window_id.to_string(), info);
        }
    }

    let app_handle = app.clone();
    let wid = window_id.to_string();
    let parent = parent_id.map(str::to_string);
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { .. } = event {
            record_popup_close(&app_handle, &wid, parent.as_deref());
        }
    });

    Ok(window)
}

fn record_popup_close(app: &AppHandle, window_id: &str, parent_id: Option<&str>) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };

    let step = {
        let Ok(mut app_state) = state.inner.lock() else {
            return;
        };
        app_state.browser.windows.remove(window_id);
        let Ok(session) = app_state.current_session_mut() else {
            return;
        };
        if !session.is_recording {
            return;
        }

        let step = RecordedStep {
            id: Uuid::new_v4().to_string(),
            session_id: session.id.clone(),
            window_id: window_id.to_string(),
            parent_window_id: parent_id.map(str::to_string),
            timestamp: chrono::Utc::now().timestamp_millis(),
            action: "popup_close".to_string(),
            url: String::new(),
            title: String::new(),
            target: None,
            value: None,
            screenshot_path: None,
        };
        session.steps.push(step.clone());
        step
    };

    let _ = app.emit("step-recorded", &step);
    let _ = app.emit("browser-closed", window_id);
}

#[tauri::command]
pub fn sync_browser_theme(app: AppHandle, theme: String) -> Result<(), String> {
    let theme = ThemePreference::parse(&theme)?;
    BrowserManager::sync_browser_theme(&app, &theme)
}

#[tauri::command]
pub fn navigate_browser(
    app: AppHandle,
    state: tauri::State<'_, crate::AppState>,
    url: String,
) -> Result<(), String> {
    let url = url.trim().to_string();
    BrowserManager::navigate(&app, "main", &url)?;

    if let Ok(mut settings) = crate::settings::load(&app) {
        settings.last_url = url;
        let _ = crate::settings::save(&app, &settings);
    }

    crate::storage::mark_dirty(&state);

    Ok(())
}

#[tauri::command]
pub fn show_doc_preview(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    markdown: String,
) -> Result<(), String> {
    let is_recording = {
        let app_state = state.inner.lock().map_err(|e| e.to_string())?;
        app_state.current_session()?.is_recording
    };
    BrowserManager::show_doc_preview(&app, &markdown, is_recording)
}

#[tauri::command]
pub fn hide_doc_preview(app: AppHandle) -> Result<(), String> {
    BrowserManager::hide_doc_preview(&app)
}

#[tauri::command]
pub fn refresh_doc_preview(app: AppHandle, markdown: String) -> Result<(), String> {
    BrowserManager::refresh_doc_preview(&app, &markdown)
}

#[tauri::command]
pub fn is_doc_preview_active(state: tauri::State<'_, AppState>) -> Result<bool, String> {
    let app_state = state.inner.lock().map_err(|e| e.to_string())?;
    Ok(app_state.browser.is_doc_preview_active())
}

#[tauri::command]
pub fn open_popup_window(
    app: AppHandle,
    url: String,
    parent_window_id: String,
    window_name: Option<String>,
) -> Result<BrowserWindowInfo, String> {
    let target_url = if url.is_empty() {
        POPUP_DEFAULT_URL.to_string()
    } else {
        url
    };

    BrowserManager::create_popup(
        &app,
        &target_url,
        &parent_window_id,
        window_name.as_deref().unwrap_or("_blank"),
    )
}

#[tauri::command]
pub fn list_browser_windows(state: tauri::State<'_, AppState>) -> Result<Vec<BrowserWindowInfo>, String> {
    let app = state.inner.lock().map_err(|e| e.to_string())?;
    Ok(app.browser.list())
}
