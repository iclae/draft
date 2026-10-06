const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { test } = require("node:test");
const vm = require("node:vm");

function openDraft({ alwaysOnTop = true, failPin = false } = {}) {
  const elements = new Map();
  const calls = [];
  const timers = [];
  const events = {};
  const document = {
    getElementById(id) {
      if (!elements.has(id)) {
        elements.set(id, {
          value: "", textContent: "", hidden: true, disabled: false,
          attributes: {}, handlers: {},
          setAttribute(name, value) { this.attributes[name] = String(value); },
          getAttribute(name) { return this.attributes[name]; },
          addEventListener(name, handler) { this.handlers[name] = handler; },
          focus() { this.focused = true; },
        });
      }
      return elements.get(id);
    },
    addEventListener(name, handler) { events[name] = handler; },
  };
  vm.runInNewContext(readFileSync("src/main.js", "utf8"), {
    document,
    window: { __TAURI__: {
      core: { async invoke(command, args) {
        calls.push({ command, args });
        if (command === "load_draft") {
          return { text: "已有草稿", alwaysOnTop, shortcutRegistered: true };
        }
        if (command === "set_always_on_top" && failPin) throw new Error("系统错误");
      } },
      event: { listen() {} },
    } },
    clearTimeout() {},
    setTimeout(callback) { timers.push(callback); },
  });
  return { elements, calls, timers, events };
}

const settle = () => new Promise((resolve) => setImmediate(resolve));

test("置顶按钮恢复偏好，点击切换并恢复编辑焦点", async () => {
  const ui = openDraft({ alwaysOnTop: false });
  await settle();
  const button = ui.elements.get("alwaysOnTop");
  assert.equal(button.getAttribute("aria-pressed"), "false");
  await button.handlers.click();
  assert.equal(button.getAttribute("aria-pressed"), "true");
  assert.equal(ui.calls.at(-1).command, "set_always_on_top");
  assert.equal(ui.calls.at(-1).args.on, true);
  assert.equal(ui.elements.get("editor").focused, true);
});

test("置顶设置失败时保留原状态并显示中文错误", async () => {
  const ui = openDraft({ failPin: true });
  await settle();
  await ui.elements.get("alwaysOnTop").handlers.click();
  assert.equal(ui.elements.get("alwaysOnTop").getAttribute("aria-pressed"), "true");
  assert.equal(ui.elements.get("error").hidden, false);
  assert.match(ui.elements.get("error").textContent, /置顶设置失败/);
});

test("草稿恢复和延迟保存、Escape 隐藏保持可用", async () => {
  const ui = openDraft();
  await settle();
  const editor = ui.elements.get("editor");
  assert.equal(editor.value, "已有草稿");
  editor.value = "新草稿";
  editor.handlers.input();
  await ui.timers.at(-1)();
  assert.equal(ui.calls.at(-1).command, "save_text");
  assert.equal(ui.calls.at(-1).args.text, "新草稿");
  ui.events.keydown({ key: "Escape" });
  assert.equal(ui.calls.at(-1).command, "hide_window");
});
