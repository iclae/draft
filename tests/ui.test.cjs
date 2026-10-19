const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { test } = require("node:test");
const vm = require("node:vm");

const FONT_STEPS = [12, 13, 14, 15, 16, 18, 20, 24, 28, 32];

function openDraft({ alwaysOnTop = true, failPin = false, failHotkey = false, failArchive = false, fontSize, failFont = false, platform = "Win32", hasFocus = true } = {}) {
  let currentFont = fontSize ?? 15;
  const elements = new Map();
  const calls = [];
  const timers = [];
  const events = {};
  const windowEvents = {};
  const listeners = {};
  const cancelled = new Set();
  const document = {
    hidden: false,
    activeElement: null,
    hasFocus() { return hasFocus; },
    getElementById(id) {
      if (!elements.has(id)) {
        const el = {
          value: "", textContent: "", hidden: true, disabled: false,
          attributes: {}, handlers: {},
          style: { props: {}, setProperty(name, value) { this.props[name] = value; } },
          setAttribute(name, value) { this.attributes[name] = String(value); },
          getAttribute(name) { return this.attributes[name]; },
          addEventListener(name, handler) { this.handlers[name] = handler; },
          focus() { this.focused = true; document.activeElement = this; },
          blur() { this.focused = false; if (document.activeElement === this) document.activeElement = null; },
        };
        elements.set(id, el);
      }
      return elements.get(id);
    },
    addEventListener(name, handler) { events[name] = handler; },
  };
  vm.runInNewContext(readFileSync("src/main.js", "utf8"), {
    document,
    navigator: { platform },
    window: {
      __TAURI__: {
      core: { async invoke(command, args) {
        calls.push({ command, args });
        if (command === "load_draft") {
          return fontSize === undefined ? { text: "已有草稿", alwaysOnTop } : { text: "已有草稿", alwaysOnTop, fontSize };
        }
        if ((command === "step_font_size" || command === "reset_font_size") && failFont) throw "写入草稿文件失败";
        if (command === "step_font_size") {
          const index = Math.min(Math.max(FONT_STEPS.indexOf(currentFont) + args.delta, 0), FONT_STEPS.length - 1);
          currentFont = FONT_STEPS[index];
          return currentFont;
        }
        if (command === "reset_font_size") {
          currentFont = 15;
          return currentFont;
        }
        if (command === "set_always_on_top" && failPin) throw new Error("系统错误");
        if (command === "set_summon_hotkey" && failHotkey) throw new Error("占用");
        if (command === "archive_draft" && failArchive) throw "归档文件夹不可用：D:\\Notes";
      } },
      event: { listen(name, handler) { listeners[name] = handler; } },
    },
      addEventListener(name, handler) { windowEvents[name] = handler; },
    },
    clearTimeout(id) { cancelled.add(id); },
    setTimeout(callback) { timers.push(callback); return timers.length - 1; },
  });
  const firePending = async () => {
    for (const [id, callback] of timers.entries()) {
      if (!cancelled.has(id)) { cancelled.add(id); await callback(); }
    }
  };
  return { elements, calls, timers, events, windowEvents, listeners, firePending, document, setHasFocus(next) { hasFocus = next; } };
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

function press(ui, init) {
  let prevented = false;
  ui.events.keydown({ code: "", altKey: false, shiftKey: false, ctrlKey: false, metaKey: false, ...init, preventDefault() { prevented = true; } });
  return prevented;
}

const fontCalls = (ui) => ui.calls.filter((c) => c.command === "step_font_size" || c.command === "reset_font_size")
  .map((c) => (c.command === "reset_font_size" ? "reset" : c.args.delta));

test("字号只作用于编辑区：CSS 变量控制 #editor，行高与状态栏字号不变，WebView 缩放热键关闭", () => {
  const css = readFileSync("src/styles.css", "utf8");
  const editorRule = css.match(/#editor\s*\{([^}]+)\}/)[1];
  assert.match(editorRule, /font:\s*15px\/1\.45\b/);
  assert.match(editorRule, /font-size:\s*var\(--editor-font-size,\s*15px\)/);
  assert.equal(css.match(/--editor-font-size/g).length, 1);
  assert.match(css.match(/\.status\s*\{([^}]+)\}/)[1], /font-size:\s*11px/);
  const conf = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
  const main = conf.app.windows.find((w) => w.label === "main");
  assert.equal(main.zoomHotkeysEnabled, false);
});

test("启动时应用保存的字号，缺省时保持 CSS 默认", async () => {
  const ui = openDraft({ fontSize: 20 });
  await settle();
  assert.equal(ui.elements.get("editor").style.props["--editor-font-size"], "20px");
  const legacy = openDraft();
  await settle();
  assert.equal(legacy.elements.get("editor").style.props["--editor-font-size"], undefined);
});

test("Windows 上 Ctrl+= / Ctrl++ / 小键盘 + 放大，Ctrl+- 缩小，Ctrl+0 恢复默认", async () => {
  const ui = openDraft();
  await settle();
  const editor = ui.elements.get("editor");
  assert.equal(press(ui, { key: "=", code: "Equal", ctrlKey: true }), true);
  await settle();
  assert.equal(editor.style.props["--editor-font-size"], "16px");
  assert.equal(press(ui, { key: "+", code: "Equal", ctrlKey: true, shiftKey: true }), true);
  assert.equal(press(ui, { key: "+", code: "NumpadAdd", ctrlKey: true }), true);
  await settle();
  assert.equal(editor.style.props["--editor-font-size"], "20px");
  assert.equal(press(ui, { key: "-", code: "Minus", ctrlKey: true }), true);
  assert.equal(press(ui, { key: "-", code: "NumpadSubtract", ctrlKey: true }), true);
  await settle();
  assert.equal(editor.style.props["--editor-font-size"], "16px");
  assert.equal(press(ui, { key: "0", code: "Digit0", ctrlKey: true }), true);
  await settle();
  assert.equal(editor.style.props["--editor-font-size"], "15px");
  assert.equal(press(ui, { key: "Insert", code: "Numpad0", ctrlKey: true }), true);
  await settle();
  assert.deepEqual(fontCalls(ui), [1, 1, 1, -1, -1, "reset", "reset"]);
  assert.equal(ui.calls.some((c) => c.command === "hide_window"), false);
});

test("macOS 上用 Cmd 调字号，Ctrl 组合与不带修饰键的输入不拦截", async () => {
  const mac = openDraft({ platform: "MacIntel" });
  await settle();
  assert.equal(press(mac, { key: "=", code: "Equal", metaKey: true }), true);
  assert.equal(press(mac, { key: "-", code: "Minus", metaKey: true }), true);
  assert.equal(press(mac, { key: "0", code: "Digit0", metaKey: true }), true);
  assert.equal(press(mac, { key: "=", code: "Equal", ctrlKey: true }), false);
  assert.equal(press(mac, { key: "=", code: "Equal" }), false);
  assert.equal(press(mac, { key: "0", code: "Digit0", metaKey: true, altKey: true }), false);
  await settle();
  assert.deepEqual(fontCalls(mac), [1, -1, "reset"]);

  const win = openDraft();
  await settle();
  assert.equal(press(win, { key: "=", code: "Equal", metaKey: true }), false);
  assert.equal(press(win, { key: "-", code: "Minus" }), false);
  assert.equal(press(win, { key: "0", code: "Digit0", shiftKey: true }), false);
  assert.deepEqual(fontCalls(win), []);
});

test("捕获召唤热键时字号快捷键不生效", async () => {
  const ui = openDraft();
  await settle();
  ui.listeners["hotkey-capture"]();
  press(ui, { key: "=", code: "Equal", ctrlKey: true });
  press(ui, { key: "0", code: "Digit0", ctrlKey: true, shiftKey: true });
  await settle();
  assert.deepEqual(fontCalls(ui), []);
  assert.equal(ui.calls.at(-1)?.command, "set_summon_hotkey");
  assert.equal(ui.calls.at(-1).args.shortcut, "CommandOrControl+Shift+0");
  assert.equal(ui.elements.get("editor").style.props["--editor-font-size"], undefined);
});

test("托盘调整字号后通过 font-size 事件更新编辑区", async () => {
  const ui = openDraft();
  await settle();
  ui.listeners["font-size"]({ payload: 24 });
  assert.equal(ui.elements.get("editor").style.props["--editor-font-size"], "24px");
  ui.listeners["font-size"]({ payload: "坏值" });
  assert.equal(ui.elements.get("editor").style.props["--editor-font-size"], "24px");
});

test("字号保存失败时显示中文错误且不改编辑区", async () => {
  const ui = openDraft({ failFont: true });
  await settle();
  press(ui, { key: "=", code: "Equal", ctrlKey: true });
  await settle();
  assert.equal(ui.elements.get("error").hidden, false);
  assert.equal(ui.elements.get("error").textContent, "字体大小设置失败，请重试。");
  assert.equal(ui.elements.get("editor").style.props["--editor-font-size"], undefined);
});

test("窗口未成为前台时不把编辑区标成已聚焦，真正获得焦点后再聚焦", async () => {
  const ui = openDraft({ hasFocus: false });
  await settle();
  const editor = ui.elements.get("editor");
  assert.notEqual(editor.focused, true);
  ui.listeners["focus-editor"]();
  assert.notEqual(editor.focused, true);
  ui.setHasFocus(true);
  ui.windowEvents.focus();
  assert.equal(editor.focused, true);
  assert.equal(ui.document.activeElement, editor);
});

test("失焦时松开编辑区，避免再次显示时点击已聚焦的 textarea 无效", async () => {
  const ui = openDraft();
  await settle();
  const editor = ui.elements.get("editor");
  assert.equal(editor.focused, true);
  ui.windowEvents.blur();
  assert.equal(editor.focused, false);
  assert.equal(ui.document.activeElement, null);
  editor.focus();
  ui.listeners["release-editor"]();
  assert.equal(editor.focused, false);
  assert.equal(ui.document.activeElement, null);
  ui.document.hidden = true;
  ui.events.visibilitychange();
  assert.equal(editor.focused, false);
  ui.document.hidden = false;
  ui.events.visibilitychange();
  assert.equal(editor.focused, true);
});

test("后端在窗口获得焦点时聚焦 webview 并通知编辑区", () => {
  const lib = readFileSync("src-tauri/src/lib.rs", "utf8");
  assert.match(lib, /fn restore_editor_focus/);
  assert.match(lib, /as_ref\(\)\.set_focus\(\)/);
  assert.match(lib, /WindowEvent::Focused\(focused\)/);
  assert.match(lib, /should_restore_editor_on_focus/);
  assert.match(lib, /fn should_reset_webview_before_show/);
  assert.match(lib, /release-editor/);
});
