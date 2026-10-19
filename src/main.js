const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const editor = document.getElementById("editor");
const alwaysOnTop = document.getElementById("alwaysOnTop");
const error = document.getElementById("error");

const isMac = /Mac/i.test(globalThis.navigator?.platform ?? "");

let saveTimer = null;
let capturingHotkey = false;

function showError(message) {
  error.textContent = message;
  error.hidden = !message;
}

function scheduleSave() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    try {
      await invoke("save_text", { text: editor.value });
      showError("");
    } catch {
      showError("草稿保存失败，请检查本地存储权限。");
    }
  }, 250);
}

function canFocusEditor() {
  if (document.hidden) return false;
  if (typeof document.hasFocus === "function" && !document.hasFocus()) return false;
  return true;
}

function focusEditor() {
  if (!canFocusEditor()) return;
  if (document.activeElement === editor) editor.blur();
  editor.focus();
}

function releaseEditorFocus() {
  if (document.activeElement === editor) editor.blur();
}

function updatePin(on) {
  alwaysOnTop.setAttribute("aria-pressed", String(on));
  const label = on ? "取消置顶" : "置顶";
  alwaysOnTop.title = label;
  alwaysOnTop.setAttribute("aria-label", label);
}

function applyFontSize(px) {
  const size = Number(px);
  if (Number.isFinite(size) && size > 0) {
    editor.style.setProperty("--editor-font-size", `${size}px`);
  }
}

// macOS 用 Cmd，Windows 用 Ctrl：= / + 放大，- 缩小，0 恢复默认（含小键盘）。
function fontSizeRequest(event) {
  const primary = isMac ? event.metaKey : event.ctrlKey;
  const other = isMac ? event.ctrlKey : event.metaKey;
  if (!primary || other || event.altKey) return null;
  const code = event.code || "";
  if (event.key === "=" || event.key === "+" || code === "NumpadAdd") return 1;
  if (event.key === "-" || code === "NumpadSubtract") return -1;
  if (event.key === "0" || code === "Numpad0") return 0;
  return null;
}

function changeFontSize(delta) {
  const request = delta === 0 ? invoke("reset_font_size") : invoke("step_font_size", { delta });
  return request
    .then((px) => {
      applyFontSize(px);
      showError("");
    })
    .catch(() => showError("字体大小设置失败，请重试。"));
}

function keyFromEvent(event) {
  const code = event.code || "";
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code;
  const named = {
    Space: "Space",
    Enter: "Enter",
    Tab: "Tab",
    Backspace: "Backspace",
    Delete: "Delete",
    ArrowUp: "Up",
    ArrowDown: "Down",
    ArrowLeft: "Left",
    ArrowRight: "Right",
  };
  if (named[code]) return named[code];
  return "";
}

function chordFromEvent(event) {
  const key = keyFromEvent(event);
  if (!key) return "";
  const parts = [];
  if (event.ctrlKey || event.metaKey) parts.push("CommandOrControl");
  if (event.altKey) parts.push("Alt");
  if (event.shiftKey) parts.push("Shift");
  parts.push(key);
  if (parts.length === 1 && !/^F([1-9]|1[0-9]|2[0-4])$/.test(key)) return "";
  return parts.join("+");
}

async function init() {
  try {
    const state = await invoke("load_draft");
    editor.value = state.text ?? "";
    updatePin(Boolean(state.alwaysOnTop));
    applyFontSize(state.fontSize);
    alwaysOnTop.disabled = false;
  } catch {
    showError("草稿加载失败，请重新打开应用。");
  }
  focusEditor();
}

alwaysOnTop.addEventListener("click", async () => {
  const on = alwaysOnTop.getAttribute("aria-pressed") !== "true";
  alwaysOnTop.disabled = true;
  try {
    await invoke("set_always_on_top", { on });
    updatePin(on);
    showError("");
  } catch {
    showError("置顶设置失败，请重试。");
  } finally {
    alwaysOnTop.disabled = false;
    focusEditor();
  }
});

editor.addEventListener("input", scheduleSave);

document.addEventListener("keydown", (event) => {
  if (capturingHotkey) {
    event.preventDefault();
    if (event.key === "Escape") {
      capturingHotkey = false;
      showError("");
      return;
    }
    const shortcut = chordFromEvent(event);
    if (!shortcut) return;
    capturingHotkey = false;
    invoke("set_summon_hotkey", { shortcut })
      .then(() => showError(""))
      .catch(() => {
        showError("热键注册失败，可能已被占用。请重试。");
      });
    return;
  }
  const fontDelta = fontSizeRequest(event);
  if (fontDelta !== null) {
    event.preventDefault();
    changeFontSize(fontDelta);
    return;
  }
  if (event.key === "Escape") {
    invoke("hide_window");
  }
});

async function archiveDraft() {
  const text = editor.value;
  if (!text.trim()) return;
  clearTimeout(saveTimer);
  try {
    await invoke("archive_draft", { text });
    if (editor.value === text) editor.value = "";
    showError("");
  } catch (error) {
    showError(`归档失败，草稿已保留。${error}`);
  }
}

listen("focus-editor", focusEditor);
listen("release-editor", releaseEditorFocus);
listen("archive-request", archiveDraft);
listen("font-size", (event) => applyFontSize(event.payload));
listen("autostart-blocked", (event) => showError(event.payload));
listen("hotkey-capture", () => {
  capturingHotkey = true;
  showError("请按下召唤热键，按 Escape 取消。");
  focusEditor();
});

window.addEventListener("focus", focusEditor);
window.addEventListener("blur", releaseEditorFocus);
document.addEventListener("visibilitychange", () => {
  if (document.hidden) releaseEditorFocus();
  else focusEditor();
});

init();
