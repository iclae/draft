const editor = document.getElementById("editor");
const alwaysOnTop = document.getElementById("alwaysOnTop");
const hint = document.getElementById("hint");

let saveTimer = null;

function scheduleSave() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    window.draft.save(editor.value);
  }, 250);
}

function focusEditor() {
  editor.focus();
}

async function init() {
  const state = await window.draft.load();
  editor.value = state.text ?? "";
  alwaysOnTop.checked = Boolean(state.alwaysOnTop);

  const shortcut = state.shortcut || "CommandOrControl+Shift+Space";
  const label = shortcut.replace("CommandOrControl", "Ctrl/Cmd");
  hint.textContent = state.shortcutRegistered
    ? `${label} toggles window`
    : `${label} failed to register`;

  focusEditor();
}

alwaysOnTop.addEventListener("change", () => {
  window.draft.setAlwaysOnTop(alwaysOnTop.checked);
});

editor.addEventListener("input", scheduleSave);
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") {
    window.draft.hide();
  }
});
window.addEventListener("beforeunload", () => {
  window.draft.save(editor.value);
});

window.draft.onFocusEditor(focusEditor);
window.draft.onAlwaysOnTop((value) => {
  alwaysOnTop.checked = Boolean(value);
});

init();
