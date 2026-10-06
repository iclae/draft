const fs = require("node:fs");
const path = require("node:path");
const { app } = require("electron");
const config = require("./config");

function storePath() {
  return path.join(app.getPath("userData"), "scratch.json");
}

function defaultState() {
  return {
    text: "",
    alwaysOnTop: config.alwaysOnTopDefault,
  };
}

function load() {
  try {
    const raw = fs.readFileSync(storePath(), "utf8");
    const parsed = JSON.parse(raw);
    return {
      ...defaultState(),
      ...parsed,
      text: typeof parsed.text === "string" ? parsed.text : "",
      alwaysOnTop:
        typeof parsed.alwaysOnTop === "boolean"
          ? parsed.alwaysOnTop
          : config.alwaysOnTopDefault,
    };
  } catch {
    return defaultState();
  }
}

function save(state) {
  const next = {
    text: typeof state.text === "string" ? state.text : "",
    alwaysOnTop: Boolean(state.alwaysOnTop),
  };
  const dir = path.dirname(storePath());
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(storePath(), JSON.stringify(next, null, 2), "utf8");
  return next;
}

module.exports = { load, save, storePath };
