use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub recording_fps: u32,
    pub gif_fps: u32,
    pub gif_width: u32,
    pub scroll_delay_ms: u64,
    pub scroll_step_ticks: i32,
    pub max_scroll_height: u32,
    /// Automatically remove library entries older than this many days (0 = off).
    pub auto_delete_days: u32,
    /// What happens to a finished image capture: "editor" (save and open it),
    /// "clipboard" (put it on the clipboard, keep nothing) or "clipboardKeep"
    /// (clipboard and a library copy) — the last two stay hidden.
    pub after_capture: String,
    /// Global shortcuts, as accepted by the shortcut plugin's parser
    /// ("Cmd+Shift+6", "Ctrl+Alt+S", "PrintScreen", "F9", ...). Empty disables.
    pub hotkey_image: String,
    pub hotkey_scroll: String,
    pub hotkey_record: String,
    pub hotkey_stop: String,
    pub theme: String,
}

/// The built-in shortcuts, per platform.
pub fn default_hotkeys() -> [(&'static str, &'static str); 4] {
    #[cfg(target_os = "macos")]
    {
        [
            ("image", "Cmd+Shift+6"),
            ("scroll", "Cmd+Alt+S"),
            ("record", "Cmd+Alt+V"),
            ("stop", "Cmd+Alt+X"),
        ]
    }
    #[cfg(not(target_os = "macos"))]
    {
        [
            ("image", "PrintScreen"),
            ("scroll", "Ctrl+Alt+S"),
            ("record", "Ctrl+Alt+V"),
            ("stop", "Ctrl+Alt+X"),
        ]
    }
}

impl Default for Settings {
    fn default() -> Self {
        let defaults = default_hotkeys();
        let hotkey = |action: &str| -> String {
            defaults
                .iter()
                .find(|(a, _)| *a == action)
                .map(|(_, v)| v.to_string())
                .unwrap_or_default()
        };
        Self {
            recording_fps: 30,
            gif_fps: 12,
            gif_width: 800,
            scroll_delay_ms: 350,
            scroll_step_ticks: 5,
            max_scroll_height: 20_000,
            auto_delete_days: 0,
            after_capture: "editor".to_string(),
            hotkey_image: hotkey("image"),
            hotkey_scroll: hotkey("scroll"),
            hotkey_record: hotkey("record"),
            hotkey_stop: hotkey("stop"),
            theme: "dark".to_string(),
        }
    }
}

impl Settings {
    /// True when a capture should not bring the app window up: both
    /// clipboard modes (the editor mode opens it on purpose).
    pub fn window_stays_hidden(&self) -> bool {
        self.after_capture == "clipboard" || self.after_capture == "clipboardKeep"
    }

    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    /// Clamp user-provided values into safe ranges.
    pub fn sanitize(&mut self) {
        self.recording_fps = self.recording_fps.clamp(1, 60);
        self.gif_fps = self.gif_fps.clamp(1, 30);
        self.gif_width = self.gif_width.clamp(160, 1920);
        self.scroll_delay_ms = self.scroll_delay_ms.clamp(80, 5000);
        self.scroll_step_ticks = self.scroll_step_ticks.clamp(1, 15);
        self.max_scroll_height = self.max_scroll_height.clamp(1_000, 100_000);
        self.auto_delete_days = self.auto_delete_days.min(365);
        if !matches!(self.after_capture.as_str(), "clipboard" | "clipboardKeep") {
            self.after_capture = "editor".to_string();
        }
        self.hotkey_image = self.hotkey_image.trim().to_string();
        self.hotkey_scroll = self.hotkey_scroll.trim().to_string();
        self.hotkey_record = self.hotkey_record.trim().to_string();
        self.hotkey_stop = self.hotkey_stop.trim().to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::Settings;

    #[test]
    fn after_capture_only_accepts_clipboard_or_editor() {
        let mut s = Settings::default();
        assert_eq!(s.after_capture, "editor");

        s.after_capture = "clipboard".into();
        s.sanitize();
        assert_eq!(s.after_capture, "clipboard");

        s.after_capture = "clipboardKeep".into();
        s.sanitize();
        assert_eq!(s.after_capture, "clipboardKeep");

        for junk in ["nonsense", "", "Editor", "librar", "clipboardkeep"] {
            s.after_capture = junk.into();
            s.sanitize();
            assert_eq!(s.after_capture, "editor", "{junk} must fall back to editor");
        }
    }

    #[test]
    fn old_settings_files_without_the_field_default_to_editor() {
        let parsed: Settings = serde_json::from_str("{}").expect("parse empty json");
        assert_eq!(parsed.after_capture, "editor");
        assert!(!parsed.window_stays_hidden());
    }
}

#[cfg(test)]
mod window_tests {
    use super::Settings;

    #[test]
    fn only_editor_mode_brings_the_window_up() {
        let mut s = Settings::default();
        assert!(!s.window_stays_hidden(), "editor mode shows the window");

        s.after_capture = "clipboard".into();
        assert!(s.window_stays_hidden());
        s.after_capture = "clipboardKeep".into();
        assert!(s.window_stays_hidden());
    }
}
