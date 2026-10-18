// npm install 时（prepare）把本仓库的 git 钩子目录设为 .githooks。
// 不在 git 仓库里（例如从源码包构建）、没装 git、或已设了别的本地 core.hooksPath 时只打印提示，不报错。
const { spawnSync } = require("node:child_process");
const path = require("node:path");

const root = path.resolve(__dirname, "..");
const git = (...args) => spawnSync("git", args, { cwd: root, encoding: "utf8" });

function main() {
  const top = git("rev-parse", "--show-toplevel");
  if (top.error || top.status !== 0) return console.log("install-git-hooks：不在 git 仓库里，跳过。");
  if (path.resolve(top.stdout.trim()) !== root) return console.log("install-git-hooks：本包不在仓库根目录，跳过。");

  const current = git("config", "--local", "--get", "core.hooksPath").stdout.trim();
  if (current === ".githooks") return;
  if (current) {
    return console.warn(`install-git-hooks：本地 core.hooksPath 已是 ${current}，没有改动。要启用文件大小检查，请运行 git config core.hooksPath .githooks。`);
  }
  const set = git("config", "--local", "core.hooksPath", ".githooks");
  if (set.status !== 0) return console.warn(`install-git-hooks：设置 core.hooksPath 失败：${(set.stderr || "").trim()}`);
  console.log("install-git-hooks：已把 core.hooksPath 设为 .githooks（pre-commit 会检查文件大小，原有的全局钩子会接着运行）。");
}

try {
  main();
} catch (error) {
  console.warn(`install-git-hooks：${error.message}，跳过。`);
}
