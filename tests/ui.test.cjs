const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { test } = require("node:test");
const vm = require("node:vm");

function openDraft({ alwaysOnTop = true, failPin = false, failHotkey = false, failArchive = false } = {}) {
  const elements = new Map();
  const calls = [];
  const timers = [];
  const events = {};
  const listeners = {};
  const cancelled = new Set();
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
        if (command === "set_summon_hotkey" && failHotkey) throw new Error("占用");
        if (command === "archive_draft" && failArchive) throw "归档文件夹不可用：D:\\Notes";
      } },
      event: { listen(name, handler) { listeners[name] = handler; } },
    } },
    clearTimeout(id) { cancelled.add(id); },
    setTimeout(callback) { timers.push(callback); return timers.length - 1; },
  });
  const firePending = async () => {
    for (const [id, callback] of timers.entries()) {
      if (!cancelled.has(id)) { cancelled.add(id); await callback(); }
    }
  };
  return { elements, calls, timers, events, listeners, firePending };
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
  assert.equal(ui.elements.get("error").hidden, true);
});

test("托盘设置项在已配置时带组合、清空时为纯中文文案且窗口无固定 hint", () => {
  const lib = readFileSync("src-tauri/src/lib.rs", "utf8");
  assert.match(lib, /fn hotkey_set_menu_label/);
  assert.match(lib, /设置召唤热键（\{display\}）/);
  assert.match(lib, /"设置召唤热键"\.into\(\)/);
  assert.doesNotMatch(readFileSync("src/index.html", "utf8"), /id="hint"|切换窗口/);
});

test("未设置召唤热键时不显示固定热键提示", async () => {
  const ui = openDraft();
  await settle();
  assert.equal(ui.elements.has("hint"), false);
  assert.equal(ui.elements.get("error").hidden, true);
  assert.doesNotMatch(readFileSync("src/main.js", "utf8"), /CommandOrControl\+Shift\+Space/);
});

test("托盘开始捕获后按下组合键并提交召唤热键", async () => {
  const ui = openDraft();
  await settle();
  ui.listeners["hotkey-capture"]();
  assert.equal(ui.elements.get("error").hidden, false);
  assert.match(ui.elements.get("error").textContent, /请按下召唤热键/);
  const prevented = [];
  ui.events.keydown({
    key: "d",
    code: "KeyD",
    ctrlKey: true,
    shiftKey: true,
    metaKey: false,
    altKey: false,
    preventDefault() { prevented.push(true); },
  });
  await settle();
  assert.equal(prevented.length, 1);
  assert.equal(ui.calls.at(-1).command, "set_summon_hotkey");
  assert.equal(ui.calls.at(-1).args.shortcut, "CommandOrControl+Shift+D");
  assert.equal(ui.elements.get("error").hidden, true);
});

test("热键注册失败显示中文错误，捕获中 Escape 取消而不隐藏", async () => {
  const ui = openDraft({ failHotkey: true });
  await settle();
  ui.listeners["hotkey-capture"]();
  ui.events.keydown({
    key: "d",
    code: "KeyD",
    ctrlKey: true,
    shiftKey: true,
    metaKey: false,
    altKey: false,
    preventDefault() {},
  });
  await settle();
  assert.equal(ui.elements.get("error").hidden, false);
  assert.match(ui.elements.get("error").textContent, /热键注册失败/);
  assert.equal(ui.calls.at(-1).command, "set_summon_hotkey");

  const uiCancel = openDraft();
  await settle();
  uiCancel.listeners["hotkey-capture"]();
  uiCancel.events.keydown({ key: "Escape", preventDefault() {} });
  assert.equal(uiCancel.elements.get("error").hidden, true);
  assert.notEqual(uiCancel.calls.at(-1)?.command, "hide_window");
});

test("归档请求按编辑区当前文字归档、清空编辑区，并取消待执行的保存", async () => {
  const ui = openDraft();
  await settle();
  const editor = ui.elements.get("editor");
  editor.value = "刚输入还没保存";
  editor.handlers.input();
  await ui.listeners["archive-request"]();
  assert.deepEqual(JSON.parse(JSON.stringify(ui.calls.at(-1))), { command: "archive_draft", args: { text: "刚输入还没保存" } });
  assert.equal(editor.value, "");
  assert.equal(ui.elements.get("error").hidden, true);
  await ui.firePending();
  assert.equal(ui.calls.filter((c) => c.command === "save_text").length, 0);
});

test("归档失败时保留文字并显示中文错误", async () => {
  const ui = openDraft({ failArchive: true });
  await settle();
  const editor = ui.elements.get("editor");
  await ui.listeners["archive-request"]();
  assert.equal(editor.value, "已有草稿");
  assert.equal(ui.elements.get("error").hidden, false);
  assert.equal(ui.elements.get("error").textContent, "归档失败，草稿已保留。归档文件夹不可用：D:\\Notes");
});

test("仅空白的草稿不归档、不清空，待保存照常执行", async () => {
  const ui = openDraft();
  await settle();
  const editor = ui.elements.get("editor");
  editor.value = " \n\t ";
  editor.handlers.input();
  await ui.listeners["archive-request"]();
  assert.equal(editor.value, " \n\t ");
  assert.equal(ui.calls.filter((c) => c.command === "archive_draft").length, 0);
  await ui.firePending();
  assert.deepEqual(JSON.parse(JSON.stringify(ui.calls.at(-1))), { command: "save_text", args: { text: " \n\t " } });
});

test("归档期间继续输入的文字不会被清空", async () => {
  const ui = openDraft();
  await settle();
  const editor = ui.elements.get("editor");
  const pending = ui.listeners["archive-request"]();
  editor.value = "已有草稿，又写了几个字";
  await pending;
  assert.equal(editor.value, "已有草稿，又写了几个字");
});

test("从临时位置开启开机自启被拒绝时显示后端给的中文提示", async () => {
  const ui = openDraft();
  await settle();
  const message = "当前从临时位置运行，无法开启开机自启。请把 draft 拖到「应用程序」后从那里重新打开。";
  ui.listeners["autostart-blocked"]({ payload: message });
  assert.equal(ui.elements.get("error").hidden, false);
  assert.equal(ui.elements.get("error").textContent, message);
});

test("编辑区的剪切/拷贝/粘贴/撤销/重做/全选快捷键不被前端拦截", async () => {
  const ui = openDraft();
  await settle();
  const before = ui.calls.length;
  for (const key of ["x", "c", "v", "z", "Z", "y", "a"]) {
    for (const mods of [{ metaKey: true }, { ctrlKey: true }, { metaKey: true, shiftKey: true }, { ctrlKey: true, shiftKey: true }]) {
      let prevented = false;
      ui.events.keydown({ key, ...mods, preventDefault() { prevented = true; } });
      assert.equal(prevented, false, `${JSON.stringify(mods)}+${key} 被 preventDefault`);
    }
  }
  assert.equal(ui.calls.length, before);
});
