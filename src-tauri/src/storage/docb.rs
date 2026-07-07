use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::models::{CapturedImage, Session};
use crate::screenshot::session_screenshots_dir;

pub const FORMAT_VERSION: u32 = 1;
pub const MANIFEST_NAME: &str = "docb.json";
pub const APP_NAME: &str = "docbuilder";
const IMAGE_DIR: &str = "images";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocbPackage {
    pub format_version: u32,
    pub app: String,
    pub saved_at: i64,
    pub last_url: String,
    pub session: Session,
}

pub fn image_archive_path(image_id: &str) -> String {
    format!("{IMAGE_DIR}/{image_id}.png")
}

pub fn write_package(
    path: &Path,
    package: &DocbPackage,
    source_session: &Session,
    app: &AppHandle,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let file = File::create(path).map_err(|e| format!("ファイルの作成に失敗: {e}"))?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();

    let manifest = serde_json::to_string_pretty(package).map_err(|e| e.to_string())?;
    zip.start_file(MANIFEST_NAME, options)
        .map_err(|e| e.to_string())?;
    zip.write_all(manifest.as_bytes())
        .map_err(|e| e.to_string())?;

    if let Some(markdown) = &package.session.generated_markdown {
        zip.start_file("document.md", options)
            .map_err(|e| e.to_string())?;
        zip.write_all(markdown.as_bytes())
            .map_err(|e| e.to_string())?;
    }

    for image in &package.session.images {
        let source_image = source_session
            .images
            .iter()
            .find(|candidate| candidate.id == image.id)
            .unwrap_or(image);
        let source = resolve_image_source(app, &package.session.id, source_image)?;
        if !source.exists() {
            continue;
        }
        let archive_path = image_archive_path(&image.id);
        zip.start_file(&archive_path, options)
            .map_err(|e| e.to_string())?;
        let bytes = fs::read(&source).map_err(|e| e.to_string())?;
        zip.write_all(&bytes).map_err(|e| e.to_string())?;
    }

    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn read_package(path: &Path, app: &AppHandle) -> Result<(DocbPackage, PathBuf), String> {
    let file = File::open(path).map_err(|e| format!("ファイルを開けません: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("ZIP の読み込みに失敗: {e}"))?;

    let mut manifest_raw = String::new();
    {
        let mut manifest = archive
            .by_name(MANIFEST_NAME)
            .map_err(|_| format!("{MANIFEST_NAME} が見つかりません"))?;
        manifest
            .read_to_string(&mut manifest_raw)
            .map_err(|e| e.to_string())?;
    }

    let mut package: DocbPackage =
        serde_json::from_str(&manifest_raw).map_err(|e| format!("マニフェストの解析に失敗: {e}"))?;

    if package.format_version != FORMAT_VERSION {
        let language = crate::settings::current_language(app);
        return Err(format!(
            "{} (version {})",
            crate::i18n::user_message(&language, crate::i18n::UserMessage::UnsupportedFormat),
            package.format_version
        ));
    }

    if package.app != APP_NAME {
        let language = crate::settings::current_language(app);
        return Err(
            crate::i18n::user_message(&language, crate::i18n::UserMessage::InvalidDocb).to_string(),
        );
    }

    let session_dir = session_screenshots_dir(app, &package.session.id)?;
    fs::create_dir_all(&session_dir).map_err(|e| e.to_string())?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = file.name().to_string();
        if !name.starts_with(&format!("{IMAGE_DIR}/")) || name.ends_with('/') {
            continue;
        }

        let file_name = name
            .trim_start_matches(&format!("{IMAGE_DIR}/"))
            .to_string();
        let destination = session_dir.join(file_name);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer).map_err(|e| e.to_string())?;
        fs::write(&destination, buffer).map_err(|e| e.to_string())?;
    }

    remap_session_paths(&mut package.session, &session_dir);
    package.session.is_recording = false;

    Ok((package, session_dir))
}

pub fn build_package(session: &Session, _last_url: &str) -> Session {
    let mut packaged = session.clone();
    packaged.is_recording = false;

    for image in &mut packaged.images {
        image.file_path = image_archive_path(&image.id);
    }

    for step in &mut packaged.steps {
        if let Some(path) = &step.screenshot_path {
            if let Some(file_name) = Path::new(path).file_name().and_then(|name| name.to_str()) {
                step.screenshot_path = Some(format!("{IMAGE_DIR}/{file_name}"));
            }
        }
    }

    packaged
}

fn resolve_image_source(
    app: &AppHandle,
    session_id: &str,
    image: &CapturedImage,
) -> Result<PathBuf, String> {
    let path = Path::new(&image.file_path);
    if path.is_absolute() && path.exists() {
        return Ok(path.to_path_buf());
    }

    let session_dir = session_screenshots_dir(app, session_id)?;
    if let Some(file_name) = path.file_name() {
        let candidate = session_dir.join(file_name);
        if candidate.exists() {
            return Ok(candidate);
        }
    }

    let candidate = session_dir.join(format!("{}.png", image.id));
    if candidate.exists() {
        return Ok(candidate);
    }

    Ok(path.to_path_buf())
}

fn remap_session_paths(session: &mut Session, session_dir: &Path) {
    for image in &mut session.images {
        let file_name = Path::new(&image.file_path)
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{}.png", image.id));
        image.file_path = session_dir.join(file_name).to_string_lossy().to_string();
    }

    for step in &mut session.steps {
        if let Some(path) = &step.screenshot_path {
            let file_name = Path::new(path)
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default();
            if !file_name.is_empty() {
                step.screenshot_path =
                    Some(session_dir.join(file_name).to_string_lossy().to_string());
            }
        }
    }
}
