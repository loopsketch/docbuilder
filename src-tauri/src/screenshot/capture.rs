use std::fs;
use std::path::PathBuf;

use tauri::{AppHandle, Manager};
use xcap::Monitor;

use crate::browser::SIDEBAR_WIDTH;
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

    let label = browser_window_label(window_id);
    let window = app
        .get_webview_window(&label)
        .ok_or_else(|| format!("ブラウザウィンドウが見つかりません: {window_id}"))?;

    let (x, y, width, height) = window_capture_bounds(window.outer_position(), window.outer_size())?;
    let image = capture_region_from_monitor(x, y, width, height)?;

    save_image_to_session(&image, app, session_id, image_id)
}

fn capture_embedded_browser(
    app: &AppHandle,
    session_id: &str,
    image_id: &str,
) -> Result<PathBuf, String> {
    let shell = app
        .get_webview("main")
        .ok_or_else(|| "Main window not found".to_string())?
        .window();
    let scale = shell.scale_factor().map_err(|e| e.to_string())?;
    let sidebar_px = (SIDEBAR_WIDTH * scale).round() as u32;

    let (x, y, width, height) = window_capture_bounds(shell.outer_position(), shell.outer_size())?;
    let image = capture_region_from_monitor(x, y, width, height)?;

    let width = image.width();
    let height = image.height();
    if sidebar_px >= width {
        return Err("ブラウザ領域の幅を取得できません".to_string());
    }

    let cropped =
        image::imageops::crop_imm(&image, sidebar_px, 0, width - sidebar_px, height).to_image();

    save_image_to_session(&cropped, app, session_id, image_id)
}

fn browser_window_label(window_id: &str) -> String {
    format!("browser-{window_id}")
}

fn window_capture_bounds<E1, E2>(
    outer_position: Result<tauri::PhysicalPosition<i32>, E1>,
    outer_size: Result<tauri::PhysicalSize<u32>, E2>,
) -> Result<(i32, i32, u32, u32), String>
where
    E1: ToString,
    E2: ToString,
{
    let pos = outer_position.map_err(|e| e.to_string())?;
    let size = outer_size.map_err(|e| e.to_string())?;
    Ok((pos.x, pos.y, size.width, size.height))
}

fn capture_region_from_monitor(x: i32, y: i32, width: u32, height: u32) -> Result<image::RgbaImage, String> {
    let monitor = Monitor::from_point(x + 1, y + 1)
        .map_err(|e| format!("モニター情報の取得に失敗: {e}"))?;

    let mx = monitor.x().map_err(|e| e.to_string())?;
    let my = monitor.y().map_err(|e| e.to_string())?;
    let mw = monitor.width().map_err(|e| e.to_string())?;
    let mh = monitor.height().map_err(|e| e.to_string())?;

    let rel_x = (x - mx).max(0) as u32;
    let rel_y = (y - my).max(0) as u32;

    let capture_width = width.min(mw.saturating_sub(rel_x));
    let capture_height = height.min(mh.saturating_sub(rel_y));

    if capture_width == 0 || capture_height == 0 {
        return Err("キャプチャ領域が画面外です".to_string());
    }

    monitor
        .capture_region(rel_x, rel_y, capture_width, capture_height)
        .map_err(|e| format!("スクリーンショットの取得に失敗: {e}"))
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
