/**
 * Demo defaults — change here (or later: a user-facing settings UI).
 *
 * Accelerator syntax: Electron globalShortcut
 *   https://www.electronjs.org/docs/latest/api/accelerator
 */
module.exports = {
  /** Default global shortcut. Cmd on macOS, Ctrl on Windows/Linux. */
  globalShortcut: "CommandOrControl+Shift+Space",

  /** Window is always-on-top on first launch. User can toggle in the chrome bar. */
  alwaysOnTopDefault: true,

  window: {
    width: 420,
    height: 320,
    minWidth: 280,
    minHeight: 180,
  },
};
