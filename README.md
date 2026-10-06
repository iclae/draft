# draft

Minimal desktop scratchpad (Tot / Drafts-inspired **v0**). One floating note, always-on-top, global hotkey, local persistence. **No sync.**

## Stack

**Tauri 2** + plain HTML/CSS/JS (no UI framework).

Locked to Tauri 2 (not Electron) so **macOS 12 Monterey** is supported. Current Electron requires macOS 13+; Tauri 2’s default floor is macOS 10.13, and this app sets `bundle.macOS.minimumSystemVersion` to **12.0**. Same codebase targets Windows (and Linux for smoke tests).

Change the default shortcut in [`src-tauri/src/config.rs`](src-tauri/src/config.rs).

## Prerequisites

- **Node.js 20+** (npm)
- **Rust stable** (1.90+ recommended; this repo has `rust-toolchain.toml` → `stable`)
- **macOS 12+** (Monterey or newer), **Windows 10/11**, or Linux with WebKitGTK 4.1

Linux packages (Debian/Ubuntu):

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev patchelf libssl-dev libayatana-appindicator3-dev
```

## Run

```bash
npm install
npm start
```

Same commands on **macOS 12+**, **Windows**, and **Linux**. First `tauri dev` compiles Rust (slow); later runs are faster.

On launch a small window appears, focused, with the caret in the editor.

Verify persistence without a GUI: `npm test`. Window smoke (Linux): `npm run smoke`.

## What works (v0)

| Behavior | Default |
| --- | --- |
| Always on top | **On** at first launch. Toggle in the chrome bar or **View → Always on Top**. Preference is saved. |
| Global shortcut | **Ctrl+Shift+Space** (Windows/Linux) / **Cmd+Shift+Space** (macOS). Toggles show/hide; if visible but unfocused, focuses the window. |
| Persistence | Draft text + pin + autostart preferences in `scratch.json` under the OS app-data dir. Survives restarts. Older files default autostart to **Off**. |
| Close button | Hides the window (app stays running so the hotkey still works). Quit via **File → Quit** / Cmd+Q / Ctrl+Q. Escape hides. |
| System tray | Uses the existing app icon. Open its menu and choose **Show** to show/unminimize/focus the editor, or **Quit** to exit the process. |
| Start at login | Toggle **开机自启** in the chrome bar. **Off** by default. Uses `tauri-plugin-autostart` and saves `autostart` in `scratch.json`. Registration is restored from the saved preference on launch; errors appear below the bar. |

Typical store path:

- macOS: `~/Library/Application Support/com.iclae.draft/scratch.json`
- Windows: `%APPDATA%\com.iclae.draft\scratch.json`
- Linux: `~/.local/share/com.iclae.draft/scratch.json`

## Verify tray and autostart

1. Run `npm start` in a desktop session. Find the draft icon in the macOS menu bar, Windows notification area (possibly under hidden icons), or Linux tray. Close the window: it must hide while the app keeps running. Open the tray menu (**right-click on Linux**) and choose **Show**: the editor must appear and receive focus. Repeat while the window is visible: **Show** must keep it visible.
2. Enter text and wait at least 250 ms for saving. Toggle always-on-top, then enable **开机自启**. Check that `scratch.json` contains the text, `alwaysOnTop`, and `"autostart": true`, with no error shown. Toggle it off and verify `"autostart": false` and removal of the OS registration; the draft and pin preference must survive both changes.
3. Enable it again and choose tray **Quit**. The tray icon must disappear, the process must exit, and the global shortcut must stop working. Relaunch: the draft, pin, and autostart checkbox must be restored. Close to hide and verify **Cmd+Shift+Space** (macOS) / **Ctrl+Shift+Space** (Windows/Linux) still shows/focuses the window and toggles hide when focused.
4. For the login check, use `npm run build` and install/place the app at a stable path first. Enable autostart from that copy, quit it, then sign out and sign back in: draft must launch. Disable autostart, quit, and repeat: draft must not launch. Autostart means **user login**, not boot before login. Development mode registers the development executable; moving/deleting it invalidates that entry. Disable the setting before removing or relocating that copy.

OS registrations to inspect while toggling:

- **macOS 12+:** `~/Library/LaunchAgents/draft.plist`. The plugin is pinned to **2.5.1** (`auto-launch` 0.5) and explicitly uses **LaunchAgent** to avoid the newer SMAppService dependency. The app keeps `minimumSystemVersion` at **12.0**. This is a per-user LaunchAgent; do not expect an AppleScript login item or require the macOS 13+ login-item API. System policy may block background launches.
- **Windows:** Inspect the `draft` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` with `reg query HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v draft`. When running elevated, also inspect `HKLM\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run`: the underlying library can select a machine registration when permitted. Verify enable/disable using the same privilege level. Task Manager startup controls or administrator policy can affect launching; the checkbox records the app preference.
- **Linux:** the `draft.desktop` entry in the user's XDG autostart directory (normally `~/.config/autostart`). Login launching requires a desktop session that processes XDG autostart; headless shells, containers, or sessions that ignore it cannot verify login launch.

Run `npm test` for persistence tests (default off, old-file loading, and on/off round trips retaining text and pin). These tests do not exercise a desktop tray or an actual login. Both tray and autostart are controlled in Rust; the frontend calls `set_autostart` so the OS change and preference write stay together, without direct plugin IPC permissions.

## Platform caveats

- **macOS 12+** is the supported floor. Older 10.13–11 may still build if you lower `minimumSystemVersion`; this slice does not target them.
- **Global shortcut collision:** If the accelerator is taken, registration fails (chrome bar says so). Change `GLOBAL_SHORTCUT` in `src-tauri/src/config.rs`.
- **Windows:** Full-screen exclusive games and some elevated windows ignore always-on-top and hotkeys.
- **Linux:** Shortcut and stacking depend on the compositor. Wayland often restricts global hotkeys and always-on-top; X11 is more reliable for this demo. `tauri dev` needs WebKitGTK 4.1.
- **Linux tray:** Requires an AppIndicator library (for example `libayatana-appindicator3-dev`) and a desktop panel/extension that displays AppIndicator icons. Some GNOME setups need an AppIndicator extension. Linux does not deliver Tauri tray click events or support its left-click menu setting; use the context menu's **Show / Quit**. A headless smoke run cannot prove that a tray icon is visible.
- **Not packaged/signed:** `npm start` runs from source. No auto-update or signed installers in v0; packaged login behavior still needs verification on each target OS.

## Out of scope (this slice)

Cloud sync, accounts, formatting toolbar, folders/tags, iOS, plugin system, multi-note workspace.

## Next steps

- User-facing shortcut recorder (instead of editing `config.rs`)
- `npm run build` packaging (unsigned dmg/msi/appimage)
- Multiple named pads if one surface is not enough
