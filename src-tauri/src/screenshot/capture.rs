use std::fs;
use std::path::PathBuf;

use tauri::{AppHandle, Manager};
use xcap::Window;

use crate::browser::{BrowserManager, SIDEBAR_WIDTH};
use crate::models::StepTarget;
use crate::settings::Language;

pub fn session_screenshots_dir(app: &AppHandle, session_id: &str) -> Result<PathBuf, String> {
    let mut dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;
    dir.push("docbuilder");
    dir.push("sessions");
    dir.push(session_id);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

pub fn browser_window_title(window_id: &str) -> String {
    format!("DocBuilder [{window_id}]")
}

pub fn click_caption_from_target(language: &Language, target: &Option<StepTarget>) -> String {
    let Some(target) = target else {
        return crate::i18n::bare_click_label(language).to_string();
    };

    let label = target
        .text
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .or_else(|| {
            target
                .aria_label
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty())
        })
        .or_else(|| {
            target
                .selector
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty())
        })
        .unwrap_or_else(|| crate::i18n::default_click_label(language));

    let tag = target.tag_name.as_deref().unwrap_or("");
    let role = target.role.as_deref().unwrap_or("");
    let kind = crate::i18n::click_kind(language, tag, role);

    crate::i18n::click_caption(language, label, kind)
}

pub fn capture_browser_window(
    app: &AppHandle,
    session_id: &str,
    window_id: &str,
    image_id: &str,
) -> Result<PathBuf, String> {
    if window_id == "main" {
        return capture_embedded_browser(app, session_id, image_id);
    }

    let title_marker = browser_window_title(window_id);
    let windows = Window::all().map_err(|e| format!("ウィンドウ一覧の取得に失敗: {e}"))?;

    let window = windows
        .into_iter()
        .find(|window| {
            window
                .title()
                .map(|title| title.contains(&title_marker))
                .unwrap_or(false)
        })
        .ok_or_else(|| format!("ブラウザウィンドウが見つかりません: {window_id}"))?;

    save_window_capture(&window, app, session_id, image_id)
}

fn capture_embedded_browser(
    app: &AppHandle,
    session_id: &str,
    image_id: &str,
) -> Result<PathBuf, String> {
    let shell = BrowserManager::main_shell_window(app)?;
    let scale = shell.scale_factor().map_err(|e| e.to_string())?;
    let sidebar_px = (SIDEBAR_WIDTH * scale).round() as u32;

    let windows = Window::all().map_err(|e| format!("ウィンドウ一覧の取得に失敗: {e}"))?;
    let window = windows
        .into_iter()
        .find(|window| window.title().map(|title| title == "docbuilder").unwrap_or(false))
        .ok_or_else(|| "メインウィンドウが見つかりません".to_string())?;

    let image = window
        .capture_image()
        .map_err(|e| format!("スクリーンショットの取得に失敗: {e}"))?;

    let width = image.width();
    let height = image.height();
    if sidebar_px >= width {
        return Err("ブラウザ領域の幅を取得できません".to_string());
    }

    let cropped =
        image::imageops::crop_imm(&image, sidebar_px, 0, width - sidebar_px, height).to_image();

    save_image_to_session(&cropped, app, session_id, image_id)
}

fn save_window_capture(
    window: &Window,
    app: &AppHandle,
    session_id: &str,
    image_id: &str,
) -> Result<PathBuf, String> {
    let image = window
        .capture_image()
        .map_err(|e| format!("スクリーンショットの取得に失敗: {e}"))?;

    save_image_to_session(&image, app, session_id, image_id)
}

fn save_image_to_session(
    image: &image::RgbaImage,
    app: &AppHandle,
    session_id: &str,
    image_id: &str,
) -> Result<PathBuf, String> {
    let mut path = session_screenshots_dir(app, session_id)?;
    path.push(format!("{image_id}.png"));
    image
        .save(&path)
        .map_err(|e| format!("スクリーンショットの保存に失敗: {e}"))?;

    Ok(path)
}
