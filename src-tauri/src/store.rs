use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftState {
    #[serde(default)]
    pub text: String,
    #[serde(default = "default_always_on_top")]
    pub always_on_top: bool,
    #[serde(default)]
    pub autostart: bool,
    #[serde(default)]
    pub global_shortcut: String,
}

fn default_always_on_top() -> bool {
    config::ALWAYS_ON_TOP_DEFAULT
}

impl Default for DraftState {
    fn default() -> Self {
        Self {
            text: String::new(),
            always_on_top: config::ALWAYS_ON_TOP_DEFAULT,
            autostart: false,
            global_shortcut: String::new(),
        }
    }
}

pub fn file_path(app_data_dir: PathBuf) -> PathBuf {
    app_data_dir.join("scratch.json")
}

pub fn load_from(path: &Path) -> DraftState {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => DraftState::default(),
    }
}

pub fn save_to(path: &Path, state: &DraftState) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("创建草稿目录失败：{e}"))?;
    }
    let json = serde_json::to_string_pretty(state).map_err(|e| format!("生成草稿数据失败：{e}"))?;
    fs::write(path, json).map_err(|e| format!("写入草稿文件失败：{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_text_pin_and_autostart() {
        let dir = std::env::temp_dir().join(format!("draft-store-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("scratch.json");
        let _ = fs::remove_file(&path);

        let missing = load_from(&path);
        assert_eq!(missing.text, "");
        assert!(missing.always_on_top);
        assert!(!missing.autostart);
        assert_eq!(missing.global_shortcut, "");

        save_to(
            &path,
            &DraftState {
                text: "hello\nworld".into(),
                always_on_top: false,
                autostart: true,
                global_shortcut: "CommandOrControl+Shift+D".into(),
            },
        )
        .unwrap();

        let loaded = load_from(&path);
        assert_eq!(loaded.text, "hello\nworld");
        assert!(!loaded.always_on_top);
        assert!(loaded.autostart);
        assert_eq!(loaded.global_shortcut, "CommandOrControl+Shift+D");

        let mut disabled = loaded;
        disabled.autostart = false;
        disabled.global_shortcut = String::new();
        save_to(&path, &disabled).unwrap();
        let loaded = load_from(&path);
        assert!(!loaded.autostart);
        assert_eq!(loaded.global_shortcut, "");
        assert_eq!(loaded.text, "hello\nworld");
        assert!(!loaded.always_on_top);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_draft_defaults_autostart_to_off() {
        let draft: DraftState =
            serde_json::from_str(r#"{"text":"已有草稿","alwaysOnTop":false}"#).unwrap();
        assert_eq!(draft.text, "已有草稿");
        assert!(!draft.always_on_top);
        assert!(!draft.autostart);
        assert_eq!(draft.global_shortcut, "");
    }

    #[test]
    fn empty_and_nonempty_shortcut_roundtrip() {
        let dir = std::env::temp_dir().join(format!("draft-hotkey-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("scratch.json");
        let _ = fs::remove_file(&path);

        let empty = DraftState::default();
        save_to(&path, &empty).unwrap();
        let loaded = load_from(&path);
        assert_eq!(loaded.global_shortcut, "");

        let mut with_chord = loaded;
        with_chord.global_shortcut = "CommandOrControl+Alt+D".into();
        save_to(&path, &with_chord).unwrap();
        assert_eq!(load_from(&path).global_shortcut, "CommandOrControl+Alt+D");

        with_chord.global_shortcut.clear();
        save_to(&path, &with_chord).unwrap();
        assert_eq!(load_from(&path).global_shortcut, "");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_draft_defaults_shortcut_to_disabled() {
        let draft: DraftState =
            serde_json::from_str(r#"{"text":"已有草稿","alwaysOnTop":false,"autostart":true}"#)
                .unwrap();
        assert_eq!(draft.text, "已有草稿");
        assert!(draft.autostart);
        assert_eq!(draft.global_shortcut, "");
    }
}
