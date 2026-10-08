// 检查 package.json、src-tauri/tauri.conf.json、src-tauri/Cargo.toml 的版本一致。
// 用法：node scripts/check-version.cjs [--tag v0.1.0]
// 传入 --tag 时还要求标签等于 "v" + 版本号（发布工作流用它防止标签与版本不符）。
const fs = require("node:fs");
const path = require("node:path");

const root = path.resolve(__dirname, "..");
const read = (rel) => fs.readFileSync(path.join(root, rel), "utf8");

const versions = {
  "package.json": JSON.parse(read("package.json")).version,
  "src-tauri/tauri.conf.json": JSON.parse(read("src-tauri/tauri.conf.json")).version,
  "src-tauri/Cargo.toml": (read("src-tauri/Cargo.toml").match(/^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m) || [])[1],
};

const problems = [];
const distinct = [...new Set(Object.values(versions))];
if (distinct.length !== 1 || !distinct[0]) {
  problems.push(
    "版本不一致：" + Object.entries(versions).map(([file, v]) => `${file}=${v ?? "缺失"}`).join("，"),
  );
}

const tagIndex = process.argv.indexOf("--tag");
if (tagIndex !== -1) {
  const tag = process.argv[tagIndex + 1] || "";
  if (tag !== `v${distinct[0]}`) problems.push(`标签 ${tag || "（空）"} 与版本 v${distinct[0]} 不符`);
}

if (problems.length) {
  for (const p of problems) console.error(p);
  process.exit(1);
}
console.log(`版本一致：${distinct[0]}`);
