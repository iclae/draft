const { contextBridge, ipcRenderer } = require("electron");

contextBridge.exposeInMainWorld("draft", {
  load: () => ipcRenderer.invoke("draft:load"),
  save: (text) => ipcRenderer.invoke("draft:save", text),
  setAlwaysOnTop: (on) => ipcRenderer.invoke("window:setAlwaysOnTop", on),
  hide: () => ipcRenderer.invoke("window:hide"),
  onFocusEditor: (handler) => {
    ipcRenderer.on("focus-editor", handler);
  },
  onAlwaysOnTop: (handler) => {
    ipcRenderer.on("always-on-top", (_event, value) => handler(value));
  },
});
