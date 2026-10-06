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
| Persistence | Draft text + pin preference in `scratch.json` under the OS app-data dir. Survives restarts. |
| Close button | Hides the window (app stays running so the hotkey still works). Quit via **File → Quit** / Cmd+Q / Ctrl+Q. Escape hides. |

Typical store path:

- macOS: `~/Library/Application Support/com.iclae.draft/scratch.json`
- Windows: `%APPDATA%\com.iclae.draft\scratch.json`
- Linux: `~/.local/share/com.iclae.draft/scratch.json`

## Platform caveats

- **macOS 12+** is the supported floor. Older 10.13–11 may still build if you lower `minimumSystemVersion`; this slice does not target them.
- **Global shortcut collision:** If the accelerator is taken, registration fails (chrome bar says so). Change `GLOBAL_SHORTCUT` in `src-tauri/src/config.rs`.
- **Windows:** Full-screen exclusive games and some elevated windows ignore always-on-top and hotkeys.
- **Linux:** Shortcut and stacking depend on the compositor. Wayland often restricts global hotkeys and always-on-top; X11 is more reliable for this demo. `tauri dev` needs WebKitGTK 4.1.
- **Not packaged/signed:** `npm start` runs from source. No auto-update, tray icon, or signed installers in v0.

## Out of scope (this slice)

Cloud sync, accounts, formatting toolbar, folders/tags, iOS, plugin system, multi-note workspace.

## Next steps

- User-facing shortcut recorder (instead of editing `config.rs`)
- Optional tray icon + start at login
- `npm run build` packaging (unsigned dmg/msi/appimage)
- Multiple named pads if one surface is not enough
