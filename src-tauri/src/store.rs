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

        save_to(
            &path,
            &DraftState {
                text: "hello\nworld".into(),
                always_on_top: false,
                autostart: true,
            },
        )
        .unwrap();

        let loaded = load_from(&path);
        assert_eq!(loaded.text, "hello\nworld");
        assert!(!loaded.always_on_top);
        assert!(loaded.autostart);

        let mut disabled = loaded;
        disabled.autostart = false;
        save_to(&path, &disabled).unwrap();
        let loaded = load_from(&path);
        assert!(!loaded.autostart);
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
    }
}
