//! 默认配置，可在这里修改全局热键。
//!
//! 快捷键语法遵循全局热键插件的加速键格式：
//! https://v2.tauri.app/plugin/global-shortcut/

/// 默认全局热键：macOS 使用 Cmd，Windows/Linux 使用 Ctrl。
pub const GLOBAL_SHORTCUT: &str = "CommandOrControl+Shift+Space";

/// 首次启动默认置顶，可通过窗口右下角按钮切换。
pub const ALWAYS_ON_TOP_DEFAULT: bool = true;
