const {
  app,
  BrowserWindow,
  globalShortcut,
  ipcMain,
  Menu,
} = require("electron");
const path = require("node:path");
const config = require("./config");
const store = require("./store");

let mainWindow = null;
let isQuitting = false;
let shortcutRegistered = false;

function createWindow() {
  const state = store.load();

  mainWindow = new BrowserWindow({
    width: config.window.width,
    height: config.window.height,
    minWidth: config.window.minWidth,
    minHeight: config.window.minHeight,
    title: "draft",
    alwaysOnTop: state.alwaysOnTop,
    show: false,
    webPreferences: {
      preload: path.join(__dirname, "preload.js"),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
    },
  });

  mainWindow.loadFile(path.join(__dirname, "renderer", "index.html"));

  mainWindow.once("ready-to-show", () => {
    mainWindow.show();
    mainWindow.focus();
    mainWindow.webContents.send("focus-editor");
    if (process.env.DRAFT_SMOKE === "1") {
      store.save({
        ...store.load(),
        text: "smoke-ok",
      });
      setTimeout(() => {
        isQuitting = true;
        app.quit();
      }, 800);
    }
  });

  mainWindow.on("close", (event) => {
    if (!isQuitting) {
      event.preventDefault();
      mainWindow.hide();
    }
  });

  mainWindow.on("show", () => {
    mainWindow.focus();
    mainWindow.webContents.send("focus-editor");
  });
}

function toggleWindow() {
  if (!mainWindow) {
    return;
  }
  if (mainWindow.isVisible() && mainWindow.isFocused()) {
    mainWindow.hide();
    return;
  }
  if (mainWindow.isMinimized()) {
    mainWindow.restore();
  }
  mainWindow.show();
  mainWindow.focus();
}

function registerShortcut() {
  const accelerator = config.globalShortcut;
  shortcutRegistered = globalShortcut.register(accelerator, toggleWindow);
  if (!shortcutRegistered) {
    console.warn(
      `Failed to register global shortcut "${accelerator}". It may already be in use.`
    );
  }
}

function buildMenu() {
  const isMac = process.platform === "darwin";
  const template = [
    ...(isMac
      ? [
          {
            role: "appMenu",
          },
        ]
      : []),
    {
      label: "File",
      submenu: [
        {
          label: "Hide Window",
          accelerator: "Escape",
          click: () => mainWindow?.hide(),
        },
        isMac ? { role: "close" } : { role: "quit" },
      ],
    },
    { role: "editMenu" },
    {
      label: "View",
      submenu: [
        {
          label: "Always on Top",
          type: "checkbox",
          checked: store.load().alwaysOnTop,
          click: (item) => {
            if (!mainWindow) {
              return;
            }
            mainWindow.setAlwaysOnTop(item.checked);
            const state = store.load();
            store.save({ ...state, alwaysOnTop: item.checked });
            mainWindow.webContents.send("always-on-top", item.checked);
          },
        },
        { type: "separator" },
        { role: "toggleDevTools" },
      ],
    },
  ];
  Menu.setApplicationMenu(Menu.buildFromTemplate(template));
}

function wireIpc() {
  ipcMain.handle("draft:load", () => {
    const state = store.load();
    return {
      ...state,
      shortcut: config.globalShortcut,
      shortcutRegistered,
      storePath: store.storePath(),
    };
  });

  ipcMain.handle("draft:save", (_event, payload) => {
    const current = store.load();
    const text = typeof payload === "string" ? payload : payload?.text;
    return store.save({
      ...current,
      text: typeof text === "string" ? text : current.text,
    });
  });

  ipcMain.handle("window:setAlwaysOnTop", (_event, on) => {
    const enabled = Boolean(on);
    if (mainWindow) {
      mainWindow.setAlwaysOnTop(enabled);
    }
    const current = store.load();
    return store.save({ ...current, alwaysOnTop: enabled });
  });

  ipcMain.handle("window:hide", () => {
    mainWindow?.hide();
  });
}

app.whenReady().then(() => {
  wireIpc();
  buildMenu();
  createWindow();
  registerShortcut();

  app.on("activate", () => {
    if (mainWindow) {
      mainWindow.show();
      mainWindow.focus();
    } else {
      createWindow();
    }
  });
});

app.on("before-quit", () => {
  isQuitting = true;
});

app.on("will-quit", () => {
  globalShortcut.unregisterAll();
});

app.on("window-all-closed", () => {
  if (process.platform !== "darwin") {
    app.quit();
  }
});
