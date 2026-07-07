export interface StepTarget {
  selector?: string;
  tag_name?: string;
  text?: string;
  role?: string;
  aria_label?: string;
}

export interface RecordedStep {
  id: string;
  session_id: string;
  window_id: string;
  parent_window_id?: string | null;
  timestamp: number;
  action: string;
  url: string;
  title: string;
  target?: StepTarget | null;
  value?: string | null;
  screenshot_path?: string | null;
}

export interface CapturedImage {
  id: string;
  session_id: string;
  step_id?: string | null;
  timestamp: number;
  file_path: string;
  caption: string;
  source: "click" | "manual" | string;
  window_id?: string | null;
}

export interface Session {
  id: string;
  name: string;
  started_at: number;
  is_recording: boolean;
  steps: RecordedStep[];
  images: CapturedImage[];
  generated_markdown?: string | null;
}

export interface BrowserWindowInfo {
  id: string;
  label: string;
  parent_id?: string | null;
  url: string;
}

export type ThemePreference = "light" | "dark" | "system";
export type AppLanguage = "en" | "ja";

export interface SettingsView {
  gemini_api_key_configured: boolean;
  gemini_api_key_masked?: string | null;
  theme: ThemePreference;
  language: AppLanguage;
  last_url: string;
}

export interface WorkspaceInfo {
  file_path?: string | null;
  file_name?: string | null;
  dirty: boolean;
}

export interface DocumentSnapshot {
  session: Session;
  last_url: string;
  markdown?: string | null;
  workspace: WorkspaceInfo;
}
