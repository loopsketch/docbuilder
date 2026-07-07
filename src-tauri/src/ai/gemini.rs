use std::fs;
use std::path::PathBuf;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::models::{CapturedImage, RecordedStep};
use crate::settings::Language;

const DEFAULT_GEMINI_MODEL: &str = "gemini-3.5-flash";
const GEMINI_API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta/models";

#[derive(Serialize)]
struct GenerateContentRequest {
    contents: Vec<Content>,
    #[serde(rename = "generationConfig")]
    generation_config: GenerationConfig,
}

#[derive(Serialize)]
struct Content {
    parts: Vec<RequestPart>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum RequestPart {
    Text { text: String },
    InlineData {
        #[serde(rename = "inlineData")]
        inline_data: InlineData,
    },
}

#[derive(Serialize)]
struct InlineData {
    #[serde(rename = "mimeType")]
    mime_type: String,
    data: String,
}

#[derive(Serialize)]
struct GenerationConfig {
    temperature: f32,
}

#[derive(Deserialize)]
struct GenerateContentResponse {
    candidates: Option<Vec<Candidate>>,
}

#[derive(Deserialize)]
struct Candidate {
    content: Option<ResponseContent>,
}

#[derive(Deserialize)]
struct ResponseContent {
    parts: Option<Vec<ResponsePart>>,
}

#[derive(Deserialize)]
struct ResponsePart {
    text: Option<String>,
}

fn build_prompt(language: &Language, steps: &[RecordedStep], images: &[CapturedImage]) -> String {
    let mut lines: Vec<String> = match language {
        Language::En => vec![
            "Create a beginner-friendly step-by-step guide in Markdown from the web action log and screenshot information below.".to_string(),
            "Each step should include the goal and expected result.".to_string(),
            "When screenshots exist, weave captions naturally into the body using Markdown image syntax `![caption](image-file-name)`.".to_string(),
            "Describe popup window actions so their relationship to the main window is clear.".to_string(),
        ],
        Language::Ja => vec![
            "以下のWeb操作ログとスクリーンショット情報から、初心者向けの操作手順書をMarkdown形式で作成してください。".to_string(),
            "各ステップには目的と期待される結果を含めてください。".to_string(),
            "スクリーンショットがある操作では、キャプションを本文に自然に組み込み、Markdownの画像記法 `![キャプション](画像ファイル名)` を使ってください。".to_string(),
            "ポップアップウィンドウでの操作は、メインウィンドウとの関係が分かるように記述してください。".to_string(),
        ],
    };

    lines.push(String::new());
    lines.push(match language {
        Language::En => "## Action log".to_string(),
        Language::Ja => "## 操作ログ".to_string(),
    });

    for (index, step) in steps.iter().enumerate() {
        let target_desc = step
            .target
            .as_ref()
            .map(|t| {
                format!(
                    "{} ({})",
                    t.text.as_deref().unwrap_or(""),
                    t.selector.as_deref().unwrap_or("")
                )
            })
            .unwrap_or_default();

        let related_images: Vec<String> = images
            .iter()
            .filter(|image| image.step_id.as_deref() == Some(step.id.as_str()))
            .map(|image| {
                format!(
                    "{} | {}",
                    PathBuf::from(&image.file_path)
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or("screenshot.png"),
                    image.caption
                )
            })
            .collect();

        lines.push(format!(
            "{}. [{}][window:{}] {} | url: {} | title: {} | target: {} | value: {} | images: {}",
            index + 1,
            step.action,
            step.window_id,
            step.timestamp,
            step.url,
            step.title,
            target_desc,
            step.value.as_deref().unwrap_or(""),
            if related_images.is_empty() {
                "-".to_string()
            } else {
                related_images.join("; ")
            }
        ));
    }

    if !images.is_empty() {
        lines.push(String::new());
        lines.push(match language {
            Language::En => "## Screenshots".to_string(),
            Language::Ja => "## スクリーンショット一覧".to_string(),
        });
        for image in images {
            let file_name = PathBuf::from(&image.file_path)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("screenshot.png")
                .to_string();
            lines.push(format!(
                "- {} | source: {} | caption: {}",
                file_name, image.source, image.caption
            ));
        }
    }

    lines.join("\n")
}

async fn generate_text(
    api_key: &str,
    parts: Vec<RequestPart>,
    temperature: f32,
) -> Result<String, String> {
    let client = Client::new();
    let model = std::env::var("GEMINI_MODEL").unwrap_or_else(|_| DEFAULT_GEMINI_MODEL.to_string());
    let url = format!("{GEMINI_API_BASE}/{model}:generateContent?key={api_key}");

    let body = GenerateContentRequest {
        contents: vec![Content { parts }],
        generation_config: GenerationConfig { temperature },
    };

    let response = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Gemini API request failed: {e}"))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Gemini API error ({status}): {body}"));
    }

    let parsed: GenerateContentResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse Gemini response: {e}"))?;

    parsed
        .candidates
        .and_then(|c| c.into_iter().next())
        .and_then(|c| c.content)
        .and_then(|c| c.parts)
        .and_then(|p| p.into_iter().next())
        .and_then(|p| p.text)
        .ok_or_else(|| "Gemini returned empty content".to_string())
}

pub async fn caption_image(
    file_path: &str,
    api_key: &str,
    language: &Language,
) -> Result<String, String> {
    let bytes = fs::read(file_path).map_err(|e| format!("Failed to read image: {e}"))?;
    let data = STANDARD.encode(bytes);

    let prompt = match language {
        Language::En => "Write one short English caption for this screenshot for use in an operation guide. Describe what is shown on the screen.".to_string(),
        Language::Ja => "この画面のスクリーンショットを説明する短いキャプションを日本語で1文作成してください。操作手順書に使う説明文として、何が表示されているかが分かるようにしてください。".to_string(),
    };

    let text = generate_text(
        api_key,
        vec![
            RequestPart::Text { text: prompt },
            RequestPart::InlineData {
                inline_data: InlineData {
                    mime_type: "image/png".to_string(),
                    data,
                },
            },
        ],
        0.3,
    )
    .await?;

    Ok(text.trim().to_string())
}

pub async fn generate_document(
    steps: &[RecordedStep],
    images: &[CapturedImage],
    api_key: &str,
    language: &Language,
) -> Result<String, String> {
    if steps.is_empty() {
        return Err(crate::i18n::user_message(language, crate::i18n::UserMessage::NoSteps)
            .to_string());
    }

    generate_text(
        api_key,
        vec![RequestPart::Text {
            text: build_prompt(language, steps, images),
        }],
        0.4,
    )
    .await
}
