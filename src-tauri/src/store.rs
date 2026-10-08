use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Deserializer, Serialize};

use crate::config;
use crate::font_size;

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
    /// 空字符串表示使用默认归档目录。
    #[serde(default)]
    pub archive_dir: String,
    /// 编辑区字号（px），读取时吸附到档位。
    #[serde(default = "default_font_size", deserialize_with = "lenient_font_size")]
    pub font_size: u16,
}

fn default_always_on_top() -> bool {
    config::ALWAYS_ON_TOP_DEFAULT
}

fn default_font_size() -> u16 {
    font_size::FONT_SIZE_DEFAULT
}

// 手改出的非法字号（负数、小数、字符串）不应让整个草稿文件被当成损坏。
fn lenient_font_size<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value
        .as_f64()
        .map(|v| v.round().clamp(0.0, f64::from(u16::MAX)) as u16)
        .unwrap_or(font_size::FONT_SIZE_DEFAULT))
}

impl Default for DraftState {
    fn default() -> Self {
        Self {
            text: String::new(),
            always_on_top: config::ALWAYS_ON_TOP_DEFAULT,
            autostart: false,
            global_shortcut: String::new(),
            archive_dir: String::new(),
            font_size: font_size::FONT_SIZE_DEFAULT,
        }
    }
}

pub fn file_path(app_data_dir: PathBuf) -> PathBuf {
    app_data_dir.join("scratch.json")
}

pub fn load_from(path: &Path) -> DraftState {
    let Ok(raw) = fs::read_to_string(path) else {
        return DraftState::default();
    };
    match serde_json::from_str::<DraftState>(&raw) {
        Ok(mut state) => {
            state.font_size = font_size::normalize_font_size(state.font_size);
            state
        }
        Err(error) => {
            // 保留损坏文件，否则下一次保存会覆盖用户的草稿。
            let millis = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let mut name = path.as_os_str().to_owned();
            name.push(format!(".corrupt-{millis}"));
            let backup = PathBuf::from(name);
            match fs::rename(path, &backup) {
                Ok(()) => eprintln!(
                    "草稿文件解析失败（{error}），已备份到 {}，本次使用空草稿。",
                    backup.display()
                ),
                Err(e) => eprintln!("草稿文件解析失败（{error}），备份失败：{e}"),
            }
            DraftState::default()
        }
    }
}

pub fn save_to(path: &Path, state: &DraftState) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("创建草稿目录失败：{e}"))?;
    }
    let json = serde_json::to_string_pretty(state).map_err(|e| format!("生成草稿数据失败：{e}"))?;
    let mut tmp_name = path.as_os_str().to_owned();
    tmp_name.push(".tmp");
    let tmp = PathBuf::from(tmp_name);
    fs::write(&tmp, json).map_err(|e| format!("写入草稿文件失败：{e}"))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("替换草稿文件失败：{e}")
    })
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
                archive_dir: "D:\\Notes".into(),
                font_size: 20,
            },
        )
        .unwrap();

        let loaded = load_from(&path);
        assert_eq!(loaded.text, "hello\nworld");
        assert!(!loaded.always_on_top);
        assert!(loaded.autostart);
        assert_eq!(loaded.global_shortcut, "CommandOrControl+Shift+D");
        assert_eq!(loaded.archive_dir, "D:\\Notes");
        assert_eq!(loaded.font_size, 20);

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

    fn unique_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "draft-{tag}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn corrupt_file_is_preserved_and_default_returned() {
        let dir = unique_dir("corrupt");
        let path = dir.join("scratch.json");
        let original = "{\"text\":\"重要草稿\", broken";
        fs::write(&path, original).unwrap();

        let loaded = load_from(&path);
        assert_eq!(loaded.text, "");
        assert!(loaded.always_on_top);

        assert!(!path.exists());
        let backups: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(backups.len(), 1);
        assert!(backups[0].starts_with("scratch.json.corrupt-"));
        assert_eq!(
            fs::read(dir.join(&backups[0])).unwrap(),
            original.as_bytes()
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_leaves_no_temp_file_and_roundtrips() {
        let dir = unique_dir("atomic");
        let path = dir.join("scratch.json");
        fs::write(&path, "旧内容").unwrap();

        let state = DraftState {
            text: "新草稿".into(),
            ..DraftState::default()
        };
        save_to(&path, &state).unwrap();

        let names: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(names, vec!["scratch.json".to_string()]);
        assert_eq!(load_from(&path).text, "新草稿");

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

    #[test]
    fn legacy_draft_defaults_archive_dir_to_default() {
        let draft: DraftState =
            serde_json::from_str(r#"{"text":"已有草稿","alwaysOnTop":false,"autostart":true,"globalShortcut":"Ctrl+D"}"#)
                .unwrap();
        assert_eq!(draft.archive_dir, "");
        assert_eq!(draft.global_shortcut, "Ctrl+D");
    }

    #[test]
    fn legacy_draft_defaults_font_size_to_15() {
        let draft: DraftState = serde_json::from_str(
            r#"{"text":"已有草稿","alwaysOnTop":true,"autostart":false,"globalShortcut":"","archiveDir":""}"#,
        )
        .unwrap();
        assert_eq!(draft.font_size, 15);
        assert_eq!(DraftState::default().font_size, 15);
    }

    #[test]
    fn font_size_serializes_as_camel_case() {
        let json = serde_json::to_value(DraftState {
            font_size: 18,
            ..DraftState::default()
        })
        .unwrap();
        assert_eq!(json["fontSize"], 18);
    }

    #[test]
    fn invalid_font_size_falls_back_without_losing_draft() {
        for raw in [
            r#"{"text":"草稿","fontSize":"大"}"#,
            r#"{"text":"草稿","fontSize":null}"#,
        ] {
            let draft: DraftState = serde_json::from_str(raw).unwrap();
            assert_eq!(draft.text, "草稿");
            assert_eq!(draft.font_size, 15);
        }
        let draft: DraftState = serde_json::from_str(r#"{"text":"草稿","fontSize":-3}"#).unwrap();
        assert_eq!(draft.font_size, 0);
        let draft: DraftState =
            serde_json::from_str(r#"{"text":"草稿","fontSize":99999}"#).unwrap();
        assert_eq!(draft.font_size, u16::MAX);
    }

    #[test]
    fn load_normalizes_off_table_font_size() {
        let dir = unique_dir("font");
        let path = dir.join("scratch.json");
        for (stored, expected) in [
            ("17", 16),
            ("23", 24),
            ("9", 12),
            ("99999", 32),
            ("-3", 12),
            ("15.6", 16),
        ] {
            fs::write(&path, format!(r#"{{"text":"草稿","fontSize":{stored}}}"#)).unwrap();
            let loaded = load_from(&path);
            assert_eq!(loaded.text, "草稿");
            assert_eq!(loaded.font_size, expected, "fontSize {stored}");
            assert!(path.exists());
        }
        fs::write(&path, r#"{"text":"草稿"}"#).unwrap();
        assert_eq!(load_from(&path).font_size, 15);
        let _ = fs::remove_dir_all(&dir);
    }
}
