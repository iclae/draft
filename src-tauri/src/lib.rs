mod config;
mod store;

use std::sync::Mutex;

use serde::Serialize;
use tauri::{
    menu::{MenuBuilder, SubmenuBuilder},
    AppHandle, Emitter, Manager, WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use store::DraftState;

struct AppState {
    draft: Mutex<DraftState>,
    shortcut_registered: bool,
}

fn store_path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(store::file_path(dir))
}

fn persist(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let draft = state.draft.lock().map_err(|e| e.to_string())?.clone();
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
    let draft = state.draft.lock().map_err(|e| e.to_string())?.clone();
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
        let mut draft = state.draft.lock().map_err(|e| e.to_string())?;
        draft.text = text;
    }
    persist(&app)
}

#[tauri::command]
fn set_always_on_top(app: AppHandle, on: bool) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.set_always_on_top(on).map_err(|e| e.to_string())?;
    }
    {
        let state = app.state::<AppState>();
        let mut draft = state.draft.lock().map_err(|e| e.to_string())?;
        draft.always_on_top = on;
    }
    persist(&app)
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

fn build_menu(app: &tauri::App) -> tauri::Result<()> {
    let file = SubmenuBuilder::new(app, "File")
        .text("hide", "Hide Window")
        .separator()
        .quit()
        .build()?;
    let edit = SubmenuBuilder::new(app, "Edit")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .build()?;
    let view = SubmenuBuilder::new(app, "View")
        .text("always-on-top", "Always on Top")
        .build()?;
    let menu = MenuBuilder::new(app).items(&[&file, &edit, &view]).build()?;
    app.set_menu(menu)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let path = store_path(app.handle()).unwrap_or_else(|_| std::path::PathBuf::from("scratch.json"));
            let draft = store::load_from(&path);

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
                                "Failed to register global shortcut \"{}\". It may already be in use.",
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

            let _ = build_menu(app);

            app.manage(AppState {
                draft: Mutex::new(draft),
                shortcut_registered: shortcut_ok,
            });

            app.on_menu_event(|app, event| match event.id().as_ref() {
                "hide" => hide_window(app.clone()),
                "always-on-top" => {
                    let next = {
                        let state = app.state::<AppState>();
                        state
                            .draft
                            .lock()
                            .map(|d| !d.always_on_top)
                            .unwrap_or(true)
                    };
                    let _ = set_always_on_top(app.clone(), next);
                    let _ = app.emit("always-on-top", next);
                }
                _ => {}
            });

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
                            "SMOKE: window visible"
                        } else {
                            "SMOKE: window not visible"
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
        .expect("error while running tauri application");
}
