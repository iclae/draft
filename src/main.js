const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const editor = document.getElementById("editor");
const alwaysOnTop = document.getElementById("alwaysOnTop");
const error = document.getElementById("error");

let saveTimer = null;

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

function focusEditor() {
  editor.focus();
}

function updatePin(on) {
  alwaysOnTop.setAttribute("aria-pressed", String(on));
  const label = on ? "取消置顶" : "置顶";
  alwaysOnTop.title = label;
  alwaysOnTop.setAttribute("aria-label", label);
}

async function init() {
  try {
    const state = await invoke("load_draft");
    editor.value = state.text ?? "";
    updatePin(Boolean(state.alwaysOnTop));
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
  if (event.key === "Escape") {
    invoke("hide_window");
  }
});

listen("focus-editor", focusEditor);

init();
