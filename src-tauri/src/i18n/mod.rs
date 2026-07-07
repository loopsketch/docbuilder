use crate::settings::Language;

pub struct MenuStrings {
    pub settings: &'static str,
    pub file_menu: &'static str,
    pub file_new: &'static str,
    pub file_open: &'static str,
    pub file_save: &'static str,
    pub edit_menu: &'static str,
}

pub struct DialogStrings {
    pub open_title: &'static str,
    pub save_title: &'static str,
    pub file_filter: &'static str,
    pub no_file_selected: &'static str,
    pub no_save_path: &'static str,
}

pub fn menu_strings(language: &Language) -> MenuStrings {
    match language {
        Language::Ja => MenuStrings {
            settings: "設定...",
            file_menu: "ファイル",
            file_new: "新規",
            file_open: "開く...",
            file_save: "保存...",
            edit_menu: "編集",
        },
        Language::En => MenuStrings {
            settings: "Settings...",
            file_menu: "File",
            file_new: "New",
            file_open: "Open...",
            file_save: "Save...",
            edit_menu: "Edit",
        },
    }
}

pub fn dialog_strings(language: &Language) -> DialogStrings {
    match language {
        Language::Ja => DialogStrings {
            open_title: "ドキュメントを開く",
            save_title: "ドキュメントを保存",
            file_filter: "docbuilder ドキュメント",
            no_file_selected: "ファイルが選択されませんでした",
            no_save_path: "保存先が選択されませんでした",
        },
        Language::En => DialogStrings {
            open_title: "Open Document",
            save_title: "Save Document",
            file_filter: "docbuilder Document",
            no_file_selected: "No file was selected",
            no_save_path: "No save location was selected",
        },
    }
}

pub fn user_message(language: &Language, key: UserMessage) -> &'static str {
    match (language, key) {
        (Language::En, UserMessage::PreviewWhileRecording) => {
            "Cannot preview while recording"
        }
        (Language::Ja, UserMessage::PreviewWhileRecording) => {
            "記録中はプレビューを表示できません"
        }
        (Language::En, UserMessage::PreviewNoDocument) => "No document to preview",
        (Language::Ja, UserMessage::PreviewNoDocument) => {
            "プレビューするドキュメントがありません"
        }
        (Language::En, UserMessage::ApiKeyRequired) => "Enter an API key",
        (Language::Ja, UserMessage::ApiKeyRequired) => "API キーを入力してください",
        (Language::En, UserMessage::InvalidTheme) => {
            "Theme must be light, dark, or system"
        }
        (Language::Ja, UserMessage::InvalidTheme) => {
            "テーマは light / dark / system のいずれかを指定してください"
        }
        (Language::En, UserMessage::InvalidLanguage) => "Language must be en or ja",
        (Language::Ja, UserMessage::InvalidLanguage) => {
            "言語は en または ja を指定してください"
        }
        (Language::En, UserMessage::ManualCapture) => "Manual capture",
        (Language::Ja, UserMessage::ManualCapture) => "手動キャプチャ",
        (Language::En, UserMessage::ImageNotFound) => "Image not found",
        (Language::Ja, UserMessage::ImageNotFound) => "画像が見つかりません",
        (Language::En, UserMessage::NoGeneratedDocument) => {
            "No generated document. Run AI generation first."
        }
        (Language::Ja, UserMessage::NoGeneratedDocument) => {
            "生成されたドキュメントがありません。先に AI 生成を実行してください。"
        }
        (Language::En, UserMessage::NoSteps) => "No recorded steps",
        (Language::Ja, UserMessage::NoSteps) => "記録されたステップがありません",
        (Language::En, UserMessage::InvalidDocb) => "Not a docbuilder document file",
        (Language::Ja, UserMessage::InvalidDocb) => {
            "docbuilder のドキュメントファイルではありません"
        }
        (Language::En, UserMessage::UnsupportedFormat) => "Unsupported file format",
        (Language::Ja, UserMessage::UnsupportedFormat) => "未対応のファイル形式です",
        (Language::En, UserMessage::ApiKeyMissingConfigured) => {
            "Gemini API key is not configured. Set it in Settings."
        }
        (Language::Ja, UserMessage::ApiKeyMissingConfigured) => {
            "Gemini API キーが設定されていません。設定から入力してください。"
        }
    }
}

#[derive(Clone, Copy)]
pub enum UserMessage {
    PreviewWhileRecording,
    PreviewNoDocument,
    ApiKeyRequired,
    InvalidTheme,
    InvalidLanguage,
    ManualCapture,
    ImageNotFound,
    NoGeneratedDocument,
    NoSteps,
    InvalidDocb,
    UnsupportedFormat,
    ApiKeyMissingConfigured,
}

pub fn click_caption(language: &Language, label: &str, kind: &str) -> String {
    match language {
        Language::En => format!("Click the {kind} \"{label}\""),
        Language::Ja => format!("「{label}」{kind}をクリック"),
    }
}

pub fn click_kind(language: &Language, tag: &str, role: &str) -> &'static str {
    match language {
        Language::En => match (tag, role) {
            ("a", _) | (_, "link") => "link",
            ("button", _) | (_, "button") => "button",
            ("input", _) | ("textarea", _) => "field",
            ("select", _) => "option",
            ("label", _) | ("summary", _) => "item",
            _ => "element",
        },
        Language::Ja => match (tag, role) {
            ("a", _) | (_, "link") => "リンク",
            ("button", _) | (_, "button") => "ボタン",
            ("input", _) | ("textarea", _) => "入力欄",
            ("select", _) => "選択肢",
            ("label", _) | ("summary", _) => "項目",
            _ => "要素",
        },
    }
}

pub fn default_click_label(language: &Language) -> &'static str {
    match language {
        Language::En => "element",
        Language::Ja => "要素",
    }
}

pub fn bare_click_label(language: &Language) -> &'static str {
    match language {
        Language::En => "Click",
        Language::Ja => "クリック",
    }
}
