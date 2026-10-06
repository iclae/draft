const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const editor = document.getElementById("editor");
const alwaysOnTop = document.getElementById("alwaysOnTop");
const autostart = document.getElementById("autostart");
const autostartError = document.getElementById("autostartError");
const hint = document.getElementById("hint");

let saveTimer = null;

function shortcutLabel(shortcut) {
  return shortcut
    .replace("CommandOrControl", "Ctrl/Cmd")
    .replace("Command+", "Cmd+")
    .replace("Control+", "Ctrl+");
}

function scheduleSave() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    invoke("save_text", { text: editor.value });
  }, 250);
}

function focusEditor() {
  editor.focus();
}

async function init() {
  const state = await invoke("load_draft");
  editor.value = state.text ?? "";
  alwaysOnTop.checked = Boolean(state.alwaysOnTop);
  autostart.checked = Boolean(state.autostart);
  autostart.disabled = false;
  showAutostartError(state.autostartError);

  const shortcut = state.shortcut || "CommandOrControl+Shift+Space";
  const label = shortcutLabel(shortcut);
  hint.textContent = state.shortcutRegistered
    ? `${label} toggles window`
    : `${label} failed to register`;

  focusEditor();
}

alwaysOnTop.addEventListener("change", () => {
  invoke("set_always_on_top", { on: alwaysOnTop.checked });
});

function showAutostartError(error) {
  autostartError.textContent = error ? `开机自启设置失败：${error}` : "";
  autostartError.hidden = !error;
}

autostart.addEventListener("change", async () => {
  const on = autostart.checked;
  autostart.disabled = true;
  try {
    await invoke("set_autostart", { on });
    showAutostartError(null);
  } catch (error) {
    autostart.checked = !on;
    showAutostartError(String(error));
  } finally {
    autostart.disabled = false;
  }
});

editor.addEventListener("input", scheduleSave);

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") {
    invoke("hide_window");
  }
});

listen("focus-editor", focusEditor);
listen("always-on-top", (event) => {
  alwaysOnTop.checked = Boolean(event.payload);
});

init();
