const RECORDER_SCRIPT: &str = include_str!("../../scripts/recorder.js");

pub fn build_recorder_script(window_id: &str, parent_window_id: Option<&str>) -> String {
    RECORDER_SCRIPT
        .replace("__WINDOW_ID__", window_id)
        .replace(
            "__PARENT_WINDOW_ID__",
            parent_window_id.unwrap_or(""),
        )
}
