use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

const SETTINGS_FILE: &str = "settings.json";

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Ja,
}

impl Language {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ja => "ja",
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "en" => Ok(Self::En),
            "ja" => Ok(Self::Ja),
            _ => Err(crate::i18n::user_message(
                &Self::default(),
                crate::i18n::UserMessage::InvalidLanguage,
            )
            .to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    Light,
    Dark,
    #[default]
    System,
}

impl ThemePreference {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            "system" => Ok(Self::System),
            _ => Err(crate::i18n::user_message(
                &Language::default(),
                crate::i18n::UserMessage::InvalidTheme,
            )
            .to_string()),
        }
    }
}

fn default_last_url() -> String {
    "https://example.com".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gemini_api_key: Option<String>,
    #[serde(default)]
    pub theme: ThemePreference,
    #[serde(default)]
    pub language: Language,
    #[serde(default = "default_last_url")]
    pub last_url: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            gemini_api_key: std::env::var("GEMINI_API_KEY").ok(),
            theme: ThemePreference::default(),
            language: Language::default(),
            last_url: default_last_url(),
        }
    }
}

#[derive(Serialize)]
pub struct SettingsView {
    pub gemini_api_key_configured: bool,
    pub gemini_api_key_masked: Option<String>,
    pub theme: String,
    pub language: String,
    pub last_url: String,
}

fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let mut path = app
        .path()
        .app_config_dir()
        .map_err(|e| e.to_string())?;
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    path.push(SETTINGS_FILE);
    Ok(path)
}

pub fn load(app: &AppHandle) -> Result<AppSettings, String> {
    let path = settings_path(app)?;
    if !path.exists() {
        return Ok(AppSettings::default());
    }

    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&content).map_err(|e| e.to_string())
}

pub fn save(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let path = settings_path(app)?;
    let content = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(&path, content).map_err(|e| e.to_string())
}

pub fn get_gemini_api_key(app: &AppHandle) -> Result<Option<String>, String> {
    let settings = load(app)?;
    Ok(settings
        .gemini_api_key
        .filter(|k| !k.is_empty())
        .or_else(|| std::env::var("GEMINI_API_KEY").ok()))
}

fn mask_api_key(key: &str) -> String {
    const VISIBLE: usize = 4;

    if key.len() <= VISIBLE {
        return "*".repeat(key.len());
    }

    if key.len() <= VISIBLE * 2 {
        return format!("{}...{}", &key[..VISIBLE], "*".repeat(key.len() - VISIBLE));
    }

    format!(
        "{}...{}",
        &key[..VISIBLE],
        &key[key.len() - VISIBLE..]
    )
}

fn to_settings_view(settings: &AppSettings) -> SettingsView {
    let key = settings.gemini_api_key.as_deref().filter(|k| !k.is_empty());

    SettingsView {
        gemini_api_key_configured: key.is_some(),
        gemini_api_key_masked: key.map(mask_api_key),
        theme: settings.theme.as_str().to_string(),
        language: settings.language.as_str().to_string(),
        last_url: settings.last_url.clone(),
    }
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Result<SettingsView, String> {
    let settings = load(&app)?;
    Ok(to_settings_view(&settings))
}

#[tauri::command]
pub fn save_gemini_api_key(app: AppHandle, api_key: String) -> Result<SettingsView, String> {
    let api_key = api_key.trim().to_string();
    if api_key.is_empty() {
        let language = load(&app).map(|s| s.language).unwrap_or_default();
        return Err(crate::i18n::user_message(&language, crate::i18n::UserMessage::ApiKeyRequired)
            .to_string());
    }

    let mut settings = load(&app).unwrap_or_default();
    settings.gemini_api_key = Some(api_key);
    save(&app, &settings)?;

    Ok(to_settings_view(&settings))
}

#[tauri::command]
pub fn clear_gemini_api_key(app: AppHandle) -> Result<SettingsView, String> {
    let mut settings = load(&app).unwrap_or_default();
    settings.gemini_api_key = None;
    save(&app, &settings)?;

    Ok(to_settings_view(&settings))
}

#[tauri::command]
pub fn save_theme(app: AppHandle, theme: String) -> Result<SettingsView, String> {
    let theme = ThemePreference::parse(theme.trim())?;
    let mut settings = load(&app).unwrap_or_default();
    settings.theme = theme;
    save(&app, &settings)?;

    Ok(to_settings_view(&settings))
}

#[tauri::command]
pub fn save_language(app: AppHandle, language: String) -> Result<SettingsView, String> {
    let language = Language::parse(language.trim())?;
    let mut settings = load(&app).unwrap_or_default();
    settings.language = language;
    save(&app, &settings)?;
    crate::menu::rebuild_menu(&app)?;
    let _ = app.emit("locale-changed", settings.language.as_str());

    Ok(to_settings_view(&settings))
}

pub fn current_language(app: &AppHandle) -> Language {
    load(app).map(|settings| settings.language).unwrap_or_default()
}
