use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct StepTarget {
    pub selector: Option<String>,
    pub tag_name: Option<String>,
    pub text: Option<String>,
    pub role: Option<String>,
    pub aria_label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordedStep {
    pub id: String,
    pub session_id: String,
    pub window_id: String,
    pub parent_window_id: Option<String>,
    pub timestamp: i64,
    pub action: String,
    pub url: String,
    pub title: String,
    pub target: Option<StepTarget>,
    pub value: Option<String>,
    pub screenshot_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncomingStep {
    pub window_id: String,
    pub parent_window_id: Option<String>,
    pub action: String,
    pub url: String,
    pub title: String,
    pub target: Option<StepTarget>,
    pub value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CapturedImage {
    pub id: String,
    pub session_id: String,
    pub step_id: Option<String>,
    pub timestamp: i64,
    pub file_path: String,
    pub caption: String,
    pub source: String,
    pub window_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub name: String,
    pub started_at: i64,
    pub is_recording: bool,
    pub steps: Vec<RecordedStep>,
    pub images: Vec<CapturedImage>,
    pub generated_markdown: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserWindowInfo {
    pub id: String,
    pub label: String,
    pub parent_id: Option<String>,
    pub url: String,
}
