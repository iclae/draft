mod app_menu;
mod archive;
mod config;
mod font_size;
mod launch_location;
mod store;

use std::sync::Mutex;

use serde::Serialize;
use tauri::{
    menu::{CheckMenuItem, MenuBuilder, MenuItem, Submenu, SubmenuBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, WindowEvent,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_opener::OpenerExt;

use store::DraftState;

struct ArchiveMenu {
    set: MenuItem<tauri::Wry>,
    reset: MenuItem<tauri::Wry>,
}

struct FontMenu {
    submenu: Submenu<tauri::Wry>,
    bigger: MenuItem<tauri::Wry>,
    smaller: MenuItem<tauri::Wry>,
    reset: MenuItem<tauri::Wry>,
}

struct AppState {
    draft: Mutex<DraftState>,
    hotkey_set_item: Mutex<Option<MenuItem<tauri::Wry>>>,
    archive_menu: Mutex<Option<ArchiveMenu>>,
    font_menu: Mutex<Option<FontMenu>>,
}

fn store_path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("操作失败：{e}"))?;
    Ok(store::file_path(dir))
}

fn persist(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let draft = state.draft.lock().map_err(|e| format!("操作失败：{e}"))?;
    store::save_to(&store_path(app)?, &draft)
}

fn resolve_archive_dir(app: &AppHandle, custom: &str) -> Result<archive::ArchiveDir, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("操作失败：{e}"))?;
    Ok(archive::resolve(custom, &dir))
}

fn set_archive_menu(app: &AppHandle, custom: &str, failed: bool) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Ok(guard) = state.archive_menu.lock() else {
        return;
    };
    let Some(menu) = guard.as_ref() else {
        return;
    };
    let _ = menu.set.set_text(archive::set_menu_label(custom, failed));
    let _ = menu.reset.set_enabled(!custom.trim().is_empty());
}

fn current_archive_dir(app: &AppHandle) -> String {
    app.state::<AppState>()
        .draft
        .lock()
        .map(|draft| draft.archive_dir.clone())
        .unwrap_or_default()
}

fn set_archive_dir(app: &AppHandle, dir: String) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut draft = state.draft.lock().map_err(|e| format!("操作失败：{e}"))?;
    let mut next = draft.clone();
    next.archive_dir = dir;
    store::save_to(&store_path(app)?, &next)?;
    *draft = next;
    set_archive_menu(app, &draft.archive_dir, false);
    Ok(())
}

fn change_archive_dir(app: &AppHandle, dir: String) {
    if let Err(error) = set_archive_dir(app, dir) {
        eprintln!("设置归档文件夹失败：{error}");
        set_archive_menu(app, &current_archive_dir(app), true);
    }
}

fn pick_archive_folder(app: &AppHandle) {
    let handle = app.clone();
    let dialog = app.dialog().file();
    // macOS 的 NSOpenPanel 默认没有说明文字；Windows 保持系统默认标题。
    #[cfg(target_os = "macos")]
    let dialog = dialog.set_title("选择归档文件夹");
    dialog.pick_folder(move |picked| {
        let Some(picked) = picked else {
            return;
        };
        match picked.into_path() {
            Ok(path) => change_archive_dir(&handle, path.display().to_string()),
            Err(error) => {
                eprintln!("设置归档文件夹失败：{error}");
                set_archive_menu(&handle, &current_archive_dir(&handle), true);
            }
        }
    });
}

fn open_archive_folder(app: &AppHandle) {
    let result = resolve_archive_dir(app, &current_archive_dir(app)).and_then(|target| {
        let dir = target.prepare()?;
        app.opener()
            .open_path(dir.display().to_string(), None::<&str>)
            .map_err(|e| format!("{e}"))
    });
    if let Err(error) = result {
        eprintln!("打开归档文件夹失败：{error}");
    }
}

fn set_font_menu(app: &AppHandle, size: u16) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Ok(guard) = state.font_menu.lock() else {
        return;
    };
    let Some(menu) = guard.as_ref() else {
        return;
    };
    let _ = menu.submenu.set_text(font_size::menu_label(size));
    let _ = menu.bigger.set_enabled(size < font_size::FONT_SIZE_MAX);
    let _ = menu.smaller.set_enabled(size > font_size::FONT_SIZE_MIN);
    let _ = menu.reset.set_enabled(size != font_size::FONT_SIZE_DEFAULT);
}

/// 保存新字号，刷新托盘菜单，并通知窗口更新编辑区。
fn change_font_size(app: &AppHandle, next_size: impl FnOnce(u16) -> u16) -> Result<u16, String> {
    let state = app.state::<AppState>();
    let mut draft = state.draft.lock().map_err(|e| format!("操作失败：{e}"))?;
    let size = next_size(draft.font_size);
    if size != draft.font_size {
        let mut next = draft.clone();
        next.font_size = size;
        store::save_to(&store_path(app)?, &next)?;
        *draft = next;
    }
    drop(draft);
    set_font_menu(app, size);
    let _ = app.emit("font-size", size);
    Ok(size)
}

fn tray_change_font_size(app: &AppHandle, next_size: impl FnOnce(u16) -> u16) {
    if let Err(error) = change_font_size(app, next_size) {
        eprintln!("设置字体大小失败：{error}");
    }
}

fn toggle_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let visible = window.is_visible().unwrap_or(false);
    let focused = window.is_focused().unwrap_or(false);
    if visible && focused {
        let _ = window.hide();
        return;
    }
    show_window(app);
}

fn show_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let visible = window.is_visible().unwrap_or(false);
    let focused = window.is_focused().unwrap_or(false);
    // 点窗外后窗口仍可见、WKWebView 仍是非 key window 的 first responder；
    // 只 show/set_focus 不会重置响应链。Escape 的 hide→show 可以，所以先藏再显示。
    if should_reset_webview_before_show(visible, focused) {
        let _ = window.hide();
    }
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
    restore_editor_focus(&window);
}

fn should_reset_webview_before_show(visible: bool, focused: bool) -> bool {
    visible && !focused
}

/// 窗口 `set_focus` 只让 NSWindow 成为前台；macOS 上 WKWebView 仍可能不是 first responder，
/// 前端此时 `textarea.focus()` 会把 DOM 标成已聚焦，但系统不显示插入符、点击也不再触发 focus。
fn restore_editor_focus(window: &tauri::WebviewWindow) {
    let _ = window.as_ref().set_focus();
    let _ = window.emit("focus-editor", ());
}

fn restore_main_editor_focus(window: &tauri::Window) {
    if window.label() != "main" {
        return;
    }
    let Some(main) = window.app_handle().get_webview_window("main") else {
        return;
    };
    restore_editor_focus(&main);
}

fn release_main_editor_focus(window: &tauri::Window) {
    if window.label() != "main" {
        return;
    }
    let _ = window.emit("release-editor", ());
}

fn should_restore_editor_on_focus(window_label: &str, focused: bool) -> bool {
    window_label == "main" && focused
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShortcutPlatform {
    /// macOS：Apple 菜单风格，修饰键符号按 ⌃⌥⇧⌘ 排序，不用加号，例如 ⇧⌘D。
    Mac,
    /// Windows/Linux：加号连接，例如 Ctrl+Shift+D。
    Other,
}

const CURRENT_SHORTCUT_PLATFORM: ShortcutPlatform = if cfg!(target_os = "macos") {
    ShortcutPlatform::Mac
} else {
    ShortcutPlatform::Other
};

/// 把保存的组合（如 `CommandOrControl+Shift+D`）转成菜单里显示的文字；只影响显示，不改保存格式。
fn display_shortcut(chord: &str, platform: ShortcutPlatform) -> String {
    match platform {
        ShortcutPlatform::Other => chord
            .replace("CommandOrControl", "Ctrl")
            .replace("Command", "Cmd")
            .replace("Control", "Ctrl"),
        ShortcutPlatform::Mac => mac_shortcut_label(chord),
    }
}

fn mac_shortcut_label(chord: &str) -> String {
    let (mut ctrl, mut alt, mut shift, mut cmd) = (false, false, false, false);
    let mut keys = Vec::new();
    for part in chord.split('+').map(str::trim).filter(|p| !p.is_empty()) {
        match part.to_ascii_lowercase().as_str() {
            "commandorcontrol" | "commandorctrl" | "cmdorctrl" | "cmdorcontrol" | "command"
            | "cmd" | "super" | "meta" => cmd = true,
            "shift" => shift = true,
            "alt" | "option" => alt = true,
            "control" | "ctrl" => ctrl = true,
            _ => keys.push(mac_key_label(part)),
        }
    }
    let mut label = String::new();
    for (on, symbol) in [(ctrl, "⌃"), (alt, "⌥"), (shift, "⇧"), (cmd, "⌘")] {
        if on {
            label.push_str(symbol);
        }
    }
    label.push_str(&keys.join(""));
    label
}

fn mac_key_label(key: &str) -> String {
    match key {
        "Enter" | "Return" => "↩",
        "Tab" => "⇥",
        "Backspace" => "⌫",
        "Delete" => "⌦",
        "Up" | "ArrowUp" => "↑",
        "Down" | "ArrowDown" => "↓",
        "Left" | "ArrowLeft" => "←",
        "Right" | "ArrowRight" => "→",
        "Escape" | "Esc" => "⎋",
        other => return other.to_string(),
    }
    .to_string()
}

fn hotkey_set_menu_label(chord: &str, failed: bool) -> String {
    hotkey_set_menu_label_for(chord, failed, CURRENT_SHORTCUT_PLATFORM)
}

fn hotkey_set_menu_label_for(chord: &str, failed: bool, platform: ShortcutPlatform) -> String {
    let display = display_shortcut(chord, platform);
    if failed {
        if display.is_empty() {
            "设置召唤热键（注册失败，请重试）".into()
        } else {
            format!("设置召唤热键（{display}）（注册失败，请重试）")
        }
    } else if display.is_empty() {
        "设置召唤热键".into()
    } else {
        format!("设置召唤热键（{display}）")
    }
}

fn set_hotkey_menu_text(app: &AppHandle, chord: &str, failed: bool) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Ok(guard) = state.hotkey_set_item.lock() else {
        return;
    };
    let Some(item) = guard.as_ref() else {
        return;
    };
    let _ = item.set_text(hotkey_set_menu_label(chord, failed));
}

fn register_shortcut(app: &AppHandle, chord: &str) -> Result<(), String> {
    if chord.is_empty() {
        return Ok(());
    }
    app.global_shortcut().register(chord).map_err(|error| {
        eprintln!("注册全局热键 \"{chord}\" 失败：{error}");
        "热键注册失败，可能已被占用。请重试。".to_string()
    })
}

fn unregister_shortcut(app: &AppHandle, chord: &str) {
    if chord.is_empty() {
        return;
    }
    if let Err(error) = app.global_shortcut().unregister(chord) {
        eprintln!("取消全局热键 \"{chord}\" 失败：{error}");
    }
}

fn set_global_shortcut(app: AppHandle, shortcut: String) -> Result<(), String> {
    let shortcut = shortcut.trim().to_string();
    let state = app.state::<AppState>();
    let mut draft = state.draft.lock().map_err(|e| format!("操作失败：{e}"))?;
    let previous = draft.global_shortcut.clone();
    if shortcut == previous {
        if !shortcut.is_empty() {
            register_shortcut(&app, &shortcut)?;
        }
        set_hotkey_menu_text(&app, &shortcut, false);
        return Ok(());
    }

    register_shortcut(&app, &shortcut).map_err(|error| {
        set_hotkey_menu_text(&app, &previous, true);
        error
    })?;
    unregister_shortcut(&app, &previous);

    let path = store_path(&app)?;
    let mut next = draft.clone();
    next.global_shortcut = shortcut.clone();
    if let Err(error) = store::save_to(&path, &next) {
        unregister_shortcut(&app, &shortcut);
        if let Err(rollback) = register_shortcut(&app, &previous) {
            set_hotkey_menu_text(&app, &previous, true);
            return Err(format!("{error}；恢复热键失败：{rollback}"));
        }
        set_hotkey_menu_text(&app, &previous, true);
        return Err(error);
    }
    *draft = next;
    set_hotkey_menu_text(&app, &shortcut, false);
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LoadPayload {
    text: String,
    always_on_top: bool,
    font_size: u16,
    store_path: String,
}

#[tauri::command]
fn load_draft(app: AppHandle) -> Result<LoadPayload, String> {
    let state = app.state::<AppState>();
    let draft = state
        .draft
        .lock()
        .map_err(|e| format!("操作失败：{e}"))?
        .clone();
    Ok(LoadPayload {
        text: draft.text,
        always_on_top: draft.always_on_top,
        font_size: draft.font_size,
        store_path: store_path(&app)?.display().to_string(),
    })
}

#[tauri::command]
fn save_text(app: AppHandle, text: String) -> Result<(), String> {
    {
        let state = app.state::<AppState>();
        let mut draft = state.draft.lock().map_err(|e| format!("操作失败：{e}"))?;
        draft.text = text;
    }
    persist(&app)
}

// 先写归档再清空草稿：清空失败时可能留下重复归档，但不会丢文字。
// 托盘触发时窗口可能是隐藏的，失败要先显示窗口，错误提示才看得到。
#[tauri::command]
fn archive_draft(app: AppHandle, text: String) -> Result<(), String> {
    if text.trim().is_empty() {
        return Ok(());
    }
    archive_and_clear(&app, &text).map_err(|error| {
        show_window(&app);
        error
    })
}

fn archive_and_clear(app: &AppHandle, text: &str) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut draft = state.draft.lock().map_err(|e| format!("操作失败：{e}"))?;
    let target = resolve_archive_dir(app, &draft.archive_dir)?;
    archive::write_entry(target.prepare()?, &archive::timestamp_now(), text)?;
    let mut next = draft.clone();
    next.text.clear();
    store::save_to(&store_path(app)?, &next)?;
    *draft = next;
    Ok(())
}

#[tauri::command]
fn set_always_on_top(app: AppHandle, on: bool) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window
            .set_always_on_top(on)
            .map_err(|e| format!("操作失败：{e}"))?;
    }
    {
        let state = app.state::<AppState>();
        let mut draft = state.draft.lock().map_err(|e| format!("操作失败：{e}"))?;
        draft.always_on_top = on;
    }
    persist(&app)
}

/// macOS 从临时位置（App Translocation 或 dmg）运行时返回拒绝开启开机自启的提示；其他平台总是 None。
fn autostart_blocked_reason() -> Option<&'static str> {
    #[cfg(target_os = "macos")]
    {
        let exe = std::env::current_exe().ok()?;
        let canonical = exe.canonicalize().unwrap_or_else(|_| exe.clone());
        [exe, canonical]
            .iter()
            .any(|path| launch_location::temporary_location(&path.to_string_lossy()).is_some())
            .then_some(launch_location::TEMPORARY_LOCATION_MESSAGE)
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

/// macOS 已注册的 LaunchAgent 是否指向别的路径（例如之前从临时位置注册，或应用被移动过）。
/// tauri-plugin-autostart 2.5.1 / auto-launch 0.5 写入 `~/Library/LaunchAgents/<应用名>.plist`，
/// 程序路径为规范化后的 current_exe；enable() 会整份重写该文件，所以过期时再 enable 一次即可修正。
#[cfg(target_os = "macos")]
fn launch_agent_is_stale(app: &AppHandle) -> bool {
    let Some(home) = std::env::var_os("HOME") else {
        return false;
    };
    let Ok(current) = std::env::current_exe().and_then(|exe| exe.canonicalize()) else {
        return false;
    };
    let plist = std::path::Path::new(&home)
        .join("Library/LaunchAgents")
        .join(format!("{}.plist", app.package_info().name));
    let registered = std::fs::read_to_string(plist)
        .ok()
        .and_then(|content| launch_location::launch_agent_program(&content));
    launch_location::launch_agent_needs_update(registered.as_deref(), &current.to_string_lossy())
}

#[cfg(not(target_os = "macos"))]
fn launch_agent_is_stale(_app: &AppHandle) -> bool {
    false
}

fn apply_autostart(app: &AppHandle, on: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    let enabled = manager.is_enabled().map_err(|e| format!("操作失败：{e}"))?;
    if on {
        if let Some(reason) = autostart_blocked_reason() {
            // 从临时位置运行：已有注册保持原样，不改写成临时路径；没有注册则拒绝开启。
            return if enabled { Ok(()) } else { Err(reason.to_string()) };
        }
        if !enabled || launch_agent_is_stale(app) {
            manager.enable().map_err(|e| format!("操作失败：{e}"))?;
        }
    } else if enabled {
        manager.disable().map_err(|e| format!("操作失败：{e}"))?;
    }
    Ok(())
}

fn set_autostart(app: AppHandle, on: bool) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut draft = state.draft.lock().map_err(|e| format!("操作失败：{e}"))?;
    let path = store_path(&app)?;
    let previous = app
        .autolaunch()
        .is_enabled()
        .map_err(|e| format!("操作失败：{e}"))?;
    apply_autostart(&app, on)?;

    let mut next = draft.clone();
    next.autostart = on;
    if let Err(error) = store::save_to(&path, &next) {
        // 写入失败时恢复系统注册，避免偏好与系统状态不一致。
        return match apply_autostart(&app, previous) {
            Ok(()) => Err(error),
            Err(rollback) => Err(format!("{error}；恢复自启状态失败：{rollback}")),
        };
    }
    *draft = next;
    Ok(())
}

#[tauri::command]
fn step_font_size(app: AppHandle, delta: i8) -> Result<u16, String> {
    change_font_size(&app, |current| font_size::step_font_size(current, delta))
}

#[tauri::command]
fn reset_font_size(app: AppHandle) -> Result<u16, String> {
    change_font_size(&app, |_| font_size::FONT_SIZE_DEFAULT)
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

#[tauri::command]
fn set_summon_hotkey(app: AppHandle, shortcut: String) -> Result<(), String> {
    set_global_shortcut(app, shortcut)
}

fn begin_hotkey_capture(app: &AppHandle) {
    show_window(app);
    let _ = app.emit("hotkey-capture", ());
}

fn build_tray(app: &tauri::App, autostart_failed: bool, hotkey_failed: bool) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let (on, hotkey_label, archive_custom, size) = {
        let draft = state.draft.lock().unwrap();
        (
            draft.autostart,
            hotkey_set_menu_label(&draft.global_shortcut, hotkey_failed),
            draft.archive_dir.clone(),
            draft.font_size,
        )
    };
    let autostart = CheckMenuItem::with_id(
        app,
        "tray-autostart",
        if autostart_failed {
            "开机自启（设置失败，请重试）"
        } else {
            "开机自启"
        },
        true,
        on,
        None::<&str>,
    )?;
    let hotkey_set = MenuItem::with_id(
        app,
        "tray-hotkey-set",
        hotkey_label,
        true,
        None::<&str>,
    )?;
    let archive_set = MenuItem::with_id(
        app,
        "tray-archive-set",
        archive::set_menu_label(&archive_custom, false),
        true,
        None::<&str>,
    )?;
    let archive_reset = MenuItem::with_id(
        app,
        "tray-archive-reset",
        "恢复默认归档文件夹",
        !archive_custom.trim().is_empty(),
        None::<&str>,
    )?;
    // 快捷键由窗口内的按键处理，托盘菜单里的组合只作提示，不注册全局热键。
    let font_bigger = MenuItem::with_id(
        app,
        "tray-font-bigger",
        "放大",
        size < font_size::FONT_SIZE_MAX,
        Some("CmdOrCtrl+="),
    )?;
    let font_smaller = MenuItem::with_id(
        app,
        "tray-font-smaller",
        "缩小",
        size > font_size::FONT_SIZE_MIN,
        Some("CmdOrCtrl+-"),
    )?;
    let font_reset = MenuItem::with_id(
        app,
        "tray-font-reset",
        "恢复默认",
        size != font_size::FONT_SIZE_DEFAULT,
        Some("CmdOrCtrl+0"),
    )?;
    let font_menu = SubmenuBuilder::with_id(app, "tray-font", font_size::menu_label(size))
        .item(&font_bigger)
        .item(&font_smaller)
        .separator()
        .item(&font_reset)
        .build()?;
    let menu = MenuBuilder::new(app)
        .text("tray-show", "显示")
        .separator()
        .text("tray-archive", "归档并清空")
        .text("tray-open-archive", "打开归档文件夹")
        .item(&archive_set)
        .item(&archive_reset)
        .separator()
        .item(&font_menu)
        .separator()
        .item(&autostart)
        .item(&hotkey_set)
        .text("tray-hotkey-clear", "清除召唤热键")
        .separator()
        .text("tray-quit", "退出")
        .build()?;
    *app.state::<AppState>().hotkey_set_item.lock().unwrap() = Some(hotkey_set.clone());
    *app.state::<AppState>().archive_menu.lock().unwrap() = Some(ArchiveMenu {
        set: archive_set,
        reset: archive_reset,
    });
    *app.state::<AppState>().font_menu.lock().unwrap() = Some(FontMenu {
        submenu: font_menu,
        bigger: font_bigger,
        smaller: font_smaller,
        reset: font_reset,
    });
    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "缺少托盘图标"))?;
    TrayIconBuilder::with_id("draft-tray")
        .icon(icon)
        .tooltip("草稿")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "tray-show" => show_window(app),
            "tray-archive" => {
                let _ = app.emit("archive-request", ());
            }
            "tray-open-archive" => open_archive_folder(app),
            "tray-archive-set" => pick_archive_folder(app),
            "tray-archive-reset" => change_archive_dir(app, String::new()),
            "tray-font-bigger" => tray_change_font_size(app, |s| font_size::step_font_size(s, 1)),
            "tray-font-smaller" => tray_change_font_size(app, |s| font_size::step_font_size(s, -1)),
            "tray-font-reset" => tray_change_font_size(app, |_| font_size::FONT_SIZE_DEFAULT),
            "tray-autostart" => {
                let previous = app.state::<AppState>().draft.lock().unwrap().autostart;
                if !previous {
                    if let Some(reason) = autostart_blocked_reason() {
                        // 不注册临时路径：保持未勾选，弹出窗口说明原因。
                        let _ = autostart.set_checked(false);
                        let _ = autostart.set_text("开机自启");
                        show_window(app);
                        let _ = app.emit("autostart-blocked", reason);
                        eprintln!("开机自启未开启：{reason}");
                        return;
                    }
                }
                match set_autostart(app.clone(), !previous) {
                    Ok(()) => {
                        let _ = autostart.set_checked(!previous);
                        let _ = autostart.set_text("开机自启");
                    }
                    Err(error) => {
                        let _ = autostart.set_checked(previous);
                        let _ = autostart.set_text("开机自启（设置失败，请重试）");
                        eprintln!("开机自启设置失败：{error}");
                    }
                }
            }
            "tray-hotkey-set" => begin_hotkey_capture(app),
            "tray-hotkey-clear" => {
                if let Err(error) = set_global_shortcut(app.clone(), String::new()) {
                    eprintln!("清除召唤热键失败：{error}");
                }
            }
            "tray-quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 不用 Tauri 默认菜单（含文件/显示/窗口）。macOS 只装应用 +「编辑」菜单，编辑快捷键才能生效；
    // Windows/Linux 不设应用菜单，窗口没有菜单栏。
    let builder = tauri::Builder::default().enable_macos_default_menu(false);
    #[cfg(target_os = "macos")]
    let builder = builder.menu(app_menu::build);
    builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_window(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let path = store_path(app.handle())
                .unwrap_or_else(|_| std::path::PathBuf::from("scratch.json"));
            let draft = store::load_from(&path);
            let autostart_error = apply_autostart(app.handle(), draft.autostart).err();
            if let Some(error) = &autostart_error {
                eprintln!("恢复开机自启设置失败：{error}");
            }
            let hotkey_error = register_shortcut(app.handle(), &draft.global_shortcut).err();
            if let Some(error) = &hotkey_error {
                eprintln!("启动时注册召唤热键失败：{error}");
            }

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_always_on_top(draft.always_on_top);
                let _ = window.set_focus();
                restore_editor_focus(&window);
            }

            app.manage(AppState {
                draft: Mutex::new(draft),
                hotkey_set_item: Mutex::new(None),
                archive_menu: Mutex::new(None),
                font_menu: Mutex::new(None),
            });
            build_tray(app, autostart_error.is_some(), hotkey_error.is_some())?;

            if std::env::var("DRAFT_SMOKE").ok().as_deref() == Some("1") {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(1200));
                    let ok = handle
                        .get_webview_window("main")
                        .and_then(|w| w.is_visible().ok())
                        .unwrap_or(false);
                    eprintln!(
                        "{}",
                        if ok {
                            "冒烟检查：窗口可见"
                        } else {
                            "冒烟检查：窗口不可见"
                        }
                    );
                    handle.exit(if ok { 0 } else { 1 });
                });
            }

            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::Focused(focused) => {
                if should_restore_editor_on_focus(window.label(), *focused) {
                    restore_main_editor_focus(window);
                } else if window.label() == "main" && !*focused {
                    release_main_editor_focus(window);
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            load_draft,
            save_text,
            archive_draft,
            set_always_on_top,
            hide_window,
            set_summon_hotkey,
            step_font_size,
            reset_font_size
        ])
        .build(tauri::generate_context!())
        .expect("运行草稿应用失败")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                show_window(_app);
            }
        });
}

#[cfg(test)]
mod hotkey_label_tests {
    use super::*;
    use ShortcutPlatform::{Mac, Other};

    #[test]
    fn empty_menu_is_plain_set_label() {
        assert_eq!(hotkey_set_menu_label_for("", false, ShortcutPlatform::Other), "设置召唤热键");
    }

    #[test]
    fn set_menu_includes_readable_chord() {
        assert_eq!(
            hotkey_set_menu_label_for("CommandOrControl+Shift+D", false, ShortcutPlatform::Other),
            "设置召唤热键（Ctrl+Shift+D）"
        );
    }

    #[test]
    fn failed_menu_keeps_chinese_and_previous_chord() {
        assert_eq!(
            hotkey_set_menu_label_for("CommandOrControl+Shift+D", true, ShortcutPlatform::Other),
            "设置召唤热键（Ctrl+Shift+D）（注册失败，请重试）"
        );
        assert_eq!(
            hotkey_set_menu_label_for("", true, ShortcutPlatform::Other),
            "设置召唤热键（注册失败，请重试）"
        );
    }


    #[test]
    fn windows_labels_keep_plus_style() {
        assert_eq!(display_shortcut("CommandOrControl+Shift+D", Other), "Ctrl+Shift+D");
        assert_eq!(display_shortcut("Alt+Z", Other), "Alt+Z");
        assert_eq!(display_shortcut("Control+Alt+Space", Other), "Ctrl+Alt+Space");
        assert_eq!(display_shortcut("", Other), "");
    }

    #[test]
    fn mac_labels_use_symbols_in_apple_order() {
        assert_eq!(display_shortcut("CommandOrControl+Shift+D", Mac), "⇧⌘D");
        assert_eq!(display_shortcut("Alt+Z", Mac), "⌥Z");
        assert_eq!(display_shortcut("Shift+Alt+CommandOrControl+K", Mac), "⌥⇧⌘K");
        assert_eq!(display_shortcut("Command+Control+Option+Shift+1", Mac), "⌃⌥⇧⌘1");
        assert_eq!(display_shortcut("Super+F5", Mac), "⌘F5");
        assert_eq!(display_shortcut("Ctrl+Space", Mac), "⌃Space");
        assert_eq!(display_shortcut("F13", Mac), "F13");
        assert_eq!(display_shortcut("CommandOrControl+Up", Mac), "⌘↑");
        assert_eq!(display_shortcut("", Mac), "");
    }

    #[test]
    fn mac_menu_label_wraps_symbols() {
        assert_eq!(
            hotkey_set_menu_label_for("CommandOrControl+Shift+D", false, Mac),
            "设置召唤热键（⇧⌘D）"
        );
        assert_eq!(hotkey_set_menu_label_for("Alt+Z", false, Mac), "设置召唤热键（⌥Z）");
        assert_eq!(
            hotkey_set_menu_label_for("Alt+Z", true, Mac),
            "设置召唤热键（⌥Z）（注册失败，请重试）"
        );
        assert_eq!(hotkey_set_menu_label_for("", false, Mac), "设置召唤热键");
    }

    #[test]
    fn current_platform_matches_target() {
        assert_eq!(CURRENT_SHORTCUT_PLATFORM == Mac, cfg!(target_os = "macos"));
    }

    #[test]
    fn main_window_gaining_focus_restores_editor() {
        assert!(should_restore_editor_on_focus("main", true));
        assert!(!should_restore_editor_on_focus("main", false));
        assert!(!should_restore_editor_on_focus("other", true));
    }

    #[test]
    fn unfocused_visible_window_hides_before_show() {
        assert!(should_reset_webview_before_show(true, false));
        assert!(!should_reset_webview_before_show(true, true));
        assert!(!should_reset_webview_before_show(false, false));
        assert!(!should_reset_webview_before_show(false, true));
    }
}
