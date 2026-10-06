# draft

Minimal desktop scratchpad (Tot / Drafts-inspired **v0**). One floating note, always-on-top, global hotkey, local persistence. **No sync.**

## Stack

**Electron 33** + plain HTML/CSS/JS (no UI framework).

Why Electron for this slice: `alwaysOnTop` and `globalShortcut` are one-liners, Windows + macOS (and Linux smoke tests) share one codebase, and the UI stays a single textarea. Tauri 2 would also work, but adds a Rust toolchain and plugins for the same two OS features.

## Run

Requires Node.js 20+ (tested with Node 22).

```bash
npm install
npm start
```

Headless smoke (Linux CI / this repo): `npm run smoke` launches the window, writes a test draft, and exits.

Works the same on **macOS**, **Windows**, and **Linux**.

On first launch a small window appears, focused, with the caret in the editor.

## What works (v0)

| Behavior | Default |
| --- | --- |
| Always on top | **On** at first launch. Toggle in the chrome bar or **View → Always on Top**. Preference is saved. |
| Global shortcut | **Ctrl+Shift+Space** (Windows/Linux) / **Cmd+Shift+Space** (macOS). Toggles show/hide; if visible but unfocused, focuses the window. |
| Persistence | Draft text + pin preference in `scratch.json` under Electron `userData` (shown conceptually below). Survives restarts. |
| Close button | Hides the window (app stays running so the hotkey still works). Quit via **File → Quit** / Cmd+Q. Escape hides. |

Change the shortcut in [`src/config.js`](src/config.js) (`globalShortcut`). Use [Electron accelerator](https://www.electronjs.org/docs/latest/api/accelerator) syntax.

Local file (typical):

- macOS: `~/Library/Application Support/draft/scratch.json`
- Windows: `%APPDATA%\draft\scratch.json`
- Linux: `~/.config/draft/scratch.json`

## Platform caveats

- **Global shortcut collision:** If the accelerator is already taken by the OS or another app, registration fails. The chrome bar will say so; pick another string in `src/config.js`.
- **macOS:** Some environments need the app to be a foreground accessory / Accessibility permission for *other* input APIs; Electron `globalShortcut` usually works without that, but it can fail in locked-down MDM setups.
- **Windows:** Full-screen exclusive games and some elevated windows ignore always-on-top and hotkeys.
- **Linux:** Shortcut and stacking depend on the compositor (GNOME/KDE/Wayland). Wayland often restricts global hotkeys and always-on-top; X11 is more reliable for this demo.
- **Not packaged:** `npm start` runs from source. No signed installers, auto-update, or tray icon in v0.

## Out of scope (this slice)

Cloud sync, accounts, formatting toolbar, folders/tags, iOS, plugin system, multi-note workspace.

## Next steps

- User-facing shortcut recorder (instead of editing `config.js`)
- Optional tray icon + start at login
- Packaging (`electron-builder`) for unsigned zip/dmg/nsis
- Multiple named pads if one surface is not enough
