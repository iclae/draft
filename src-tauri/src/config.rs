//! Demo defaults — change here (or later: a user-facing settings UI).
//!
//! Shortcut syntax matches the global-shortcut plugin / Electron-style accelerators:
//! https://v2.tauri.app/plugin/global-shortcut/

/// Default global shortcut. Cmd on macOS, Ctrl on Windows/Linux.
pub const GLOBAL_SHORTCUT: &str = "CommandOrControl+Shift+Space";

/// Window is always-on-top on first launch. User can toggle in the chrome bar.
pub const ALWAYS_ON_TOP_DEFAULT: bool = true;
