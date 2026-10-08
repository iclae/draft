//! macOS 应用菜单：只有应用子菜单和「编辑」子菜单，没有文件/显示/窗口菜单。
//!
//! macOS 上 WKWebView 的 ⌘X/⌘C/⌘V/⌘Z/⌘A 等编辑快捷键通过应用主菜单（NSApp.mainMenu）里
//! 「编辑」菜单项的快捷键分发（cut:/copy:/paste:/undo:/selectAll: 沿响应链发给 WebView）。
//! 之前 `enable_macos_default_menu(false)` 且不设菜单，主菜单为空，这些快捷键在编辑区全部失效。
//! Windows/Linux 不设置应用菜单：WebView2 / WebKitGTK 自己处理 Ctrl 系列编辑快捷键，窗口也不出现菜单栏。
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditAction {
    Undo,
    Redo,
    Separator,
    Cut,
    Copy,
    Paste,
    SelectAll,
}

pub const EDIT_MENU_TITLE: &str = "编辑";

/// 「编辑」子菜单内容，全部为系统预定义菜单项（自带 ⌘ 快捷键），文字用中文。
pub const EDIT_MENU: &[(EditAction, &str)] = &[
    (EditAction::Undo, "撤销"),
    (EditAction::Redo, "重做"),
    (EditAction::Separator, ""),
    (EditAction::Cut, "剪切"),
    (EditAction::Copy, "拷贝"),
    (EditAction::Paste, "粘贴"),
    (EditAction::SelectAll, "全选"),
];

/// 构建 macOS 主菜单。应用子菜单的标题由系统替换为应用名。
/// 「退出 draft」(⌘Q) 是系统 terminate:，与托盘「退出」一样走 Tauri 的正常退出流程（本应用没有自定义退出处理）。
#[cfg(target_os = "macos")]
pub fn build<R: tauri::Runtime>(
    handle: &tauri::AppHandle<R>,
) -> tauri::Result<tauri::menu::Menu<R>> {
    use tauri::menu::{MenuBuilder, SubmenuBuilder};

    let app_menu = SubmenuBuilder::new(handle, "draft")
        .about_with_text("关于 draft", None)
        .separator()
        .hide_with_text("隐藏 draft")
        .separator()
        .quit_with_text("退出 draft")
        .build()?;

    let mut edit = SubmenuBuilder::new(handle, EDIT_MENU_TITLE);
    for &(action, label) in EDIT_MENU {
        edit = match action {
            EditAction::Undo => edit.undo_with_text(label),
            EditAction::Redo => edit.redo_with_text(label),
            EditAction::Separator => edit.separator(),
            EditAction::Cut => edit.cut_with_text(label),
            EditAction::Copy => edit.copy_with_text(label),
            EditAction::Paste => edit.paste_with_text(label),
            EditAction::SelectAll => edit.select_all_with_text(label),
        };
    }
    let edit = edit.build()?;

    MenuBuilder::new(handle).items(&[&app_menu, &edit]).build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_menu_has_all_clipboard_and_undo_actions_in_order() {
        let actions: Vec<EditAction> = EDIT_MENU.iter().map(|(a, _)| *a).collect();
        assert_eq!(
            actions,
            vec![
                EditAction::Undo,
                EditAction::Redo,
                EditAction::Separator,
                EditAction::Cut,
                EditAction::Copy,
                EditAction::Paste,
                EditAction::SelectAll,
            ]
        );
    }

    #[test]
    fn edit_menu_labels_are_chinese() {
        assert_eq!(EDIT_MENU_TITLE, "编辑");
        let labels: Vec<&str> = EDIT_MENU
            .iter()
            .filter(|(a, _)| *a != EditAction::Separator)
            .map(|(_, l)| *l)
            .collect();
        assert_eq!(labels, vec!["撤销", "重做", "剪切", "拷贝", "粘贴", "全选"]);
    }
}
