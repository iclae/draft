mod config;
mod store;

use std::sync::Mutex;

use serde::Serialize;
use tauri::{
    menu::{CheckMenuItem, MenuBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, WindowEvent,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use store::DraftState;

struct AppState {
    draft: Mutex<DraftState>,
    shortcut_registered: bool,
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
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
    let _ = window.emit("focus-editor", ());
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LoadPayload {
    text: String,
    always_on_top: bool,
    shortcut: String,
    shortcut_registered: bool,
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
        shortcut: config::GLOBAL_SHORTCUT.to_string(),
        shortcut_registered: state.shortcut_registered,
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

fn apply_autostart(app: &AppHandle, on: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    if manager.is_enabled().map_err(|e| format!("操作失败：{e}"))? != on {
        if on {
            manager.enable().map_err(|e| format!("操作失败：{e}"))?;
        } else {
            manager.disable().map_err(|e| format!("操作失败：{e}"))?;
        }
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
fn hide_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

fn build_tray(app: &tauri::App, autostart_failed: bool) -> tauri::Result<()> {
    let on = app.state::<AppState>().draft.lock().unwrap().autostart;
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
    let menu = MenuBuilder::new(app)
        .text("tray-show", "显示")
        .item(&autostart)
        .separator()
        .text("tray-quit", "退出")
        .build()?;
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
            "tray-autostart" => {
                let previous = app.state::<AppState>().draft.lock().unwrap().autostart;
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
    tauri::Builder::default()
        .enable_macos_default_menu(false)
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            let path = store_path(app.handle())
                .unwrap_or_else(|_| std::path::PathBuf::from("scratch.json"));
            let draft = store::load_from(&path);
            let autostart_error = apply_autostart(app.handle(), draft.autostart).err();
            if let Some(error) = &autostart_error {
                eprintln!("恢复开机自启设置失败：{error}");
            }

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_always_on_top(draft.always_on_top);
                let _ = window.set_focus();
                let _ = window.emit("focus-editor", ());
            }

            #[cfg(desktop)]
            app.handle().plugin(
                tauri_plugin_global_shortcut::Builder::new()
                    .with_handler(|app, _shortcut, event| {
                        if event.state() == ShortcutState::Pressed {
                            toggle_window(app);
                        }
                    })
                    .build(),
            )?;

            let shortcut_ok = {
                #[cfg(desktop)]
                {
                    match app.global_shortcut().register(config::GLOBAL_SHORTCUT) {
                        Ok(()) => true,
                        Err(_) => {
                            eprintln!(
                                "注册全局热键 \"{}\" 失败，可能已被占用。",
                                config::GLOBAL_SHORTCUT
                            );
                            false
                        }
                    }
                }
                #[cfg(not(desktop))]
                {
                    false
                }
            };

            app.manage(AppState {
                draft: Mutex::new(draft),
                shortcut_registered: shortcut_ok,
            });
            build_tray(app, autostart_error.is_some())?;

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
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            load_draft,
            save_text,
            set_always_on_top,
            hide_window
        ])
        .run(tauri::generate_context!())
        .expect("运行草稿应用失败");
}
