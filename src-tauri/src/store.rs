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
}

fn default_always_on_top() -> bool {
    config::ALWAYS_ON_TOP_DEFAULT
}

impl Default for DraftState {
    fn default() -> Self {
        Self {
            text: String::new(),
            always_on_top: config::ALWAYS_ON_TOP_DEFAULT,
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
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_text_and_pin() {
        let dir = std::env::temp_dir().join(format!("draft-store-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("scratch.json");
        let _ = fs::remove_file(&path);

        let missing = load_from(&path);
        assert_eq!(missing.text, "");
        assert!(missing.always_on_top);

        save_to(
            &path,
            &DraftState {
                text: "hello\nworld".into(),
                always_on_top: false,
            },
        )
        .unwrap();

        let loaded = load_from(&path);
        assert_eq!(loaded.text, "hello\nworld");
        assert!(!loaded.always_on_top);

        let _ = fs::remove_dir_all(&dir);
    }
}
