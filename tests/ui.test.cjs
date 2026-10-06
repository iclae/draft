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
          return { text: "已有草稿", alwaysOnTop };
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

test("置顶状态显示正常色竖实心图钉，非置顶显示淡色斜实心图钉且按钮无边框", () => {
  const html = readFileSync("src/index.html", "utf8");
  const css = readFileSync("src/styles.css", "utf8");
  const button = html.match(/<button\b[^>]*id="alwaysOnTop"[\s\S]*?<\/button>/)[0];
  const upright = button.match(/<svg\b[^>]*class="pin-upright"[\s\S]*?<\/svg>/)?.[0];
  const angled = button.match(/<svg\b[^>]*class="pin-angled"[\s\S]*?<\/svg>/)?.[0];
  assert.ok(upright, "竖立图钉存在");
  assert.ok(angled, "斜向图钉存在");
  assert.match(upright, /fill="currentColor"/);
  assert.match(angled, /fill="currentColor"/);
  assert.match(upright, /aria-hidden="true"/);
  assert.match(angled, /aria-hidden="true"/);
  assert.match(upright, /<path d="M4\.146\.146/);
  assert.match(angled, /<path d="M9\.828\.722/);
  assert.notEqual(upright.match(/d="([^"]+)"/)[1], angled.match(/d="([^"]+)"/)[1]);
  const normal = css.match(/#alwaysOnTop\s*\{([^}]+)\}/)[1];
  const pressed = css.match(/#alwaysOnTop\[aria-pressed="true"\]\s*\{([^}]+)\}/)[1];
  assert.match(normal, /border:\s*0\s*;/);
  assert.match(normal, /color:\s*var\(--muted\)/);
  assert.match(pressed, /color:\s*var\(--fg\)/);
  assert.doesNotMatch(pressed, /border/);
  assert.match(css, /#alwaysOnTop\s+\.pin-upright\s*\{\s*display:\s*none;\s*\}/);
  assert.match(css, /#alwaysOnTop\[aria-pressed="true"\]\s+\.pin-upright\s*\{\s*display:\s*block;\s*\}/);
  assert.match(css, /#alwaysOnTop\[aria-pressed="true"\]\s+\.pin-angled\s*\{\s*display:\s*none;\s*\}/);
});

test("置顶按钮恢复偏好，点击切换并恢复编辑焦点", async () => {
  const ui = openDraft({ alwaysOnTop: false });
  await settle();
  const button = ui.elements.get("alwaysOnTop");
  assert.equal(button.getAttribute("aria-pressed"), "false");
  assert.equal(button.title, "置顶");
  assert.equal(button.getAttribute("aria-label"), "置顶");
  await button.handlers.click();
  assert.equal(button.getAttribute("aria-pressed"), "true");
  assert.equal(button.title, "取消置顶");
  assert.equal(button.getAttribute("aria-label"), "取消置顶");
  assert.equal(ui.calls.at(-1).command, "set_always_on_top");
  assert.equal(ui.calls.at(-1).args.on, true);
  assert.equal(ui.elements.get("editor").focused, true);
  await button.handlers.click();
  assert.equal(button.getAttribute("aria-pressed"), "false");
  assert.equal(button.title, "置顶");
  assert.equal(button.getAttribute("aria-label"), "置顶");
  assert.equal(ui.calls.at(-1).args.on, false);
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

test("界面只显示置顶图标，不再显示或访问快捷键提示", async () => {
  const html = readFileSync("src/index.html", "utf8");
  const button = html.match(/<button\b[^>]*id="alwaysOnTop"[\s\S]*?<\/button>/)[0];
  assert.match(button, /<svg\b/);
  assert.match(button, /aria-label="置顶"/);
  assert.match(button, /aria-hidden="true"/);
  assert.doesNotMatch(button.replace(/<[^>]*>/g, ""), /\S/);
  assert.doesNotMatch(html, /id="hint"|切换窗口/);
  const ui = openDraft();
  await settle();
  assert.equal(ui.elements.has("hint"), false);
});
