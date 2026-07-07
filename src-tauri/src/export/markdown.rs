use std::fs;
use std::path::{Path, PathBuf};

use tauri::State;

use crate::settings;
use crate::AppState;

#[tauri::command]
pub fn export_markdown(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    path: Option<String>,
) -> Result<String, String> {
    let language = settings::current_language(&app);
    let (markdown, images) = {
        let app = state.inner.lock().map_err(|e| e.to_string())?;
        let session = app.current_session()?;
        (
            session
                .generated_markdown
                .clone()
                .ok_or_else(|| {
                    crate::i18n::user_message(&language, crate::i18n::UserMessage::NoGeneratedDocument)
                        .to_string()
                })?,
            session.images.clone(),
        )
    };

    let export_path = if let Some(path) = path {
        PathBuf::from(path)
    } else {
        let mut dir = dirs::document_dir().unwrap_or_else(std::env::temp_dir);
        dir.push("docbuilder");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        dir.push(format!(
            "document-{}.md",
            chrono::Utc::now().format("%Y%m%d-%H%M%S")
        ));
        dir
    };

    let export_dir = export_path
        .parent()
        .ok_or_else(|| "エクスポート先のディレクトリを取得できません".to_string())?;

    for image in &images {
        let source = Path::new(&image.file_path);
        if !source.exists() {
            continue;
        }
        let file_name = source
            .file_name()
            .ok_or_else(|| "画像ファイル名を取得できません".to_string())?;
        let destination = export_dir.join(file_name);
        fs::copy(source, destination).map_err(|e| e.to_string())?;
    }

    fs::write(&export_path, &markdown).map_err(|e| e.to_string())?;
    Ok(export_path.to_string_lossy().to_string())
}
