//! macOS 运行位置检查：从临时位置运行时不能注册开机自启。
//!
//! 未放行的应用会被系统随机挪到 `…/AppTranslocation/<UUID>/d/draft.app` 运行（App Translocation），
//! 直接在 dmg 里打开时路径是 `/Volumes/<卷名>/draft.app`。这两种路径重启后都会失效，
//! LaunchAgent 指向它们会让开机自启悄悄失效。函数都是纯字符串处理，所有平台都编译以便单元测试。
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

/// 从临时位置运行、拒绝开启开机自启时显示的提示。
pub const TEMPORARY_LOCATION_MESSAGE: &str =
    "当前从临时位置运行，无法开启开机自启。请把 draft 拖到「应用程序」后从那里重新打开。";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemporaryLocation {
    /// 系统 App Translocation 的随机只读路径。
    Translocated,
    /// 直接在挂载的 dmg 卷根目录里运行。
    DiskImage,
}

/// 根据可执行文件路径判断是否在临时位置运行。
pub fn temporary_location(exe: &str) -> Option<TemporaryLocation> {
    if exe.contains("/AppTranslocation/") {
        return Some(TemporaryLocation::Translocated);
    }
    // 只认卷根目录下的 .app（dmg 的布局），安装在外接盘 /Volumes/X/Applications/ 里的不算。
    if let Some(rest) = exe.strip_prefix("/Volumes/") {
        let mut parts = rest.split('/');
        let _volume = parts.next();
        if parts.next().is_some_and(|bundle| bundle.ends_with(".app")) {
            return Some(TemporaryLocation::DiskImage);
        }
    }
    None
}

/// 取 LaunchAgent plist 中 ProgramArguments 的第一个参数，即注册的可执行文件路径。
/// 只解析 auto-launch 0.5 自己写出的格式，解析不了返回 None。
pub fn launch_agent_program(plist: &str) -> Option<String> {
    let after_key = plist.split("<key>ProgramArguments</key>").nth(1)?;
    let array = after_key.split("<array>").nth(1)?.split("</array>").next()?;
    let value = array.split("<string>").nth(1)?.split("</string>").next()?;
    Some(unescape_xml(value.trim()))
}

fn unescape_xml(value: &str) -> String {
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// 已注册的 LaunchAgent 是否需要改指向当前可执行文件：
/// 当前不在临时位置，且注册的路径缺失或与当前路径不同。
pub fn launch_agent_needs_update(registered: Option<&str>, current_exe: &str) -> bool {
    temporary_location(current_exe).is_none() && registered != Some(current_exe)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INSTALLED: &str = "/Applications/draft.app/Contents/MacOS/draft";
    const TRANSLOCATED: &str =
        "/private/var/folders/x1/abc/T/AppTranslocation/0F1E2D3C-AAAA-BBBB-CCCC-111122223333/d/draft.app/Contents/MacOS/draft";

    #[test]
    fn installed_app_is_not_temporary() {
        assert_eq!(temporary_location(INSTALLED), None);
        assert_eq!(
            temporary_location("/Users/ivory/Applications/draft.app/Contents/MacOS/draft"),
            None
        );
    }

    #[test]
    fn translocated_path_is_temporary() {
        assert_eq!(temporary_location(TRANSLOCATED), Some(TemporaryLocation::Translocated));
    }

    #[test]
    fn app_at_volume_root_is_disk_image() {
        assert_eq!(
            temporary_location("/Volumes/draft/draft.app/Contents/MacOS/draft"),
            Some(TemporaryLocation::DiskImage)
        );
        assert_eq!(
            temporary_location("/Volumes/draft 1/draft.app/Contents/MacOS/draft"),
            Some(TemporaryLocation::DiskImage)
        );
    }

    #[test]
    fn app_installed_on_external_volume_is_not_disk_image() {
        assert_eq!(
            temporary_location("/Volumes/Data/Applications/draft.app/Contents/MacOS/draft"),
            None
        );
    }

    #[test]
    fn dev_build_is_not_temporary() {
        assert_eq!(
            temporary_location("/Users/ivory/Code/github.com/iclae/draft/src-tauri/target/debug/draft"),
            None
        );
    }

    fn plist(program: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n  <dict>\n  <key>Label</key>\n  <string>draft</string>\n  <key>ProgramArguments</key>\n  <array><string>{program}</string></array>\n  <key>RunAtLoad</key>\n  <true/>\n  </dict>\n</plist>"
        )
    }

    #[test]
    fn reads_program_from_auto_launch_plist() {
        assert_eq!(launch_agent_program(&plist(INSTALLED)).as_deref(), Some(INSTALLED));
        assert_eq!(launch_agent_program(&plist(TRANSLOCATED)).as_deref(), Some(TRANSLOCATED));
    }

    #[test]
    fn program_is_not_confused_with_label() {
        // Label 的 <string> 在 ProgramArguments 之前，不能被当成路径。
        assert_ne!(launch_agent_program(&plist(INSTALLED)).as_deref(), Some("draft"));
    }

    #[test]
    fn unreadable_plist_has_no_program() {
        assert_eq!(launch_agent_program(""), None);
        assert_eq!(launch_agent_program("<plist><dict></dict></plist>"), None);
        assert_eq!(launch_agent_program("<key>ProgramArguments</key><array></array>"), None);
    }

    #[test]
    fn escaped_path_is_unescaped() {
        assert_eq!(
            launch_agent_program(&plist("/Applications/A &amp; B/draft.app/Contents/MacOS/draft")).as_deref(),
            Some("/Applications/A & B/draft.app/Contents/MacOS/draft")
        );
    }

    #[test]
    fn stale_translocated_registration_is_updated_from_installed_app() {
        assert!(launch_agent_needs_update(Some(TRANSLOCATED), INSTALLED));
        assert!(launch_agent_needs_update(None, INSTALLED));
    }

    #[test]
    fn matching_registration_is_left_alone() {
        assert!(!launch_agent_needs_update(Some(INSTALLED), INSTALLED));
    }

    #[test]
    fn never_rewrites_registration_from_temporary_location() {
        assert!(!launch_agent_needs_update(Some(INSTALLED), TRANSLOCATED));
        assert!(!launch_agent_needs_update(
            Some(INSTALLED),
            "/Volumes/draft/draft.app/Contents/MacOS/draft"
        ));
    }
}
