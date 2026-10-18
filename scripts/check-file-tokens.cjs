// 拦下估算超过 5000 token 的文件（token = 字节数 / 4，向上取整）。
// 用法：
//   node scripts/check-file-tokens.cjs        只查暂存区里新增、复制、修改、重命名、改类型的文件（pre-commit 用）
//   node scripts/check-file-tokens.cjs --all  查暂存区（索引）里的全部文件（npm run check:tokens）
// 量的是暂存的内容，不是工作区。忽略清单和过渡期白名单在仓库根目录的 .token-limit-ignore。
// 只依赖 Node 内置模块和 git，Windows / macOS / Linux 通用。
const { spawnSync } = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");

const MAX_TOKENS = 5000;
const BYTES_PER_TOKEN = 4;
const IGNORE_FILE = ".token-limit-ignore";
const BINARY_SNIFF_BYTES = 8000;

function git(args, options = {}) {
  const result = spawnSync("git", args, { encoding: options.encoding ?? "utf8", input: options.input, maxBuffer: 1 << 30 });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    const stderr = Buffer.isBuffer(result.stderr) ? result.stderr.toString("utf8") : result.stderr;
    throw new Error(`git ${args.join(" ")} 失败：${(stderr || "").trim()}`);
  }
  return result.stdout;
}

function escapeRegex(text) {
  return text.replace(/[.+^${}()|[\]\\]/g, "\\$&");
}

function globToRegex(glob) {
  let out = "";
  for (let i = 0; i < glob.length; i++) {
    const ch = glob[i];
    if (ch === "*" && glob[i + 1] === "*") {
      i++;
      if (glob[i + 1] === "/") {
        i++;
        out += "(?:.*/)?";
      } else {
        out += ".*";
      }
    } else if (ch === "*") {
      out += "[^/]*";
    } else if (ch === "?") {
      out += "[^/]";
    } else {
      out += escapeRegex(ch);
    }
  }
  return out;
}

function compilePattern(raw) {
  let pattern = raw;
  const negate = pattern.startsWith("!");
  if (negate) pattern = pattern.slice(1);
  const dirOnly = pattern.endsWith("/");
  pattern = pattern.replace(/\/+$/, "");
  const anchored = pattern.includes("/");
  pattern = pattern.replace(/^\/+/, "");
  const body = globToRegex(pattern);
  const prefix = anchored ? "^" : "^(?:.*/)?";
  const suffix = dirOnly ? "/.*$" : "(?:/.*)?$";
  return { raw, negate, regex: new RegExp(prefix + body + suffix) };
}

function parseIgnoreFile(text) {
  const sections = { ignore: [], allowlist: [] };
  let current = "ignore";
  for (const line of text.split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("#")) continue;
    const header = trimmed.match(/^\[(ignore|allowlist)\]$/);
    if (header) {
      current = header[1];
      continue;
    }
    sections[current].push(trimmed);
  }
  return {
    ignore: sections.ignore.map(compilePattern),
    allowlist: new Set(sections.allowlist.map((p) => p.replace(/^\/+/, ""))),
  };
}

function isIgnored(file, patterns) {
  let ignored = false;
  for (const p of patterns) if (p.regex.test(file)) ignored = !p.negate;
  return ignored;
}

function indexEntries() {
  const out = git(["ls-files", "--stage", "-z"]);
  return out.split("\0").filter(Boolean).map((record) => {
    const tab = record.indexOf("\t");
    const [mode, sha, stage] = record.slice(0, tab).split(" ");
    return { mode, sha, stage, file: record.slice(tab + 1) };
  });
}

function stagedPaths() {
  const out = git(["diff", "--cached", "--name-only", "-z", "--diff-filter=ACMRT"]);
  return new Set(out.split("\0").filter(Boolean));
}

function blobSizes(shas) {
  if (!shas.length) return new Map();
  const out = git(["cat-file", "--batch-check=%(objectname) %(objectsize)"], { input: shas.join("\n") + "\n" });
  const sizes = new Map();
  for (const line of out.split("\n")) {
    const [sha, size] = line.split(" ");
    if (sha && size) sizes.set(sha, Number(size));
  }
  return sizes;
}

function isBinaryBlob(sha) {
  const content = git(["cat-file", "blob", sha], { encoding: "buffer" });
  return content.subarray(0, BINARY_SNIFF_BYTES).includes(0);
}

const fmt = (n) => n.toLocaleString("en-US");
const tokensOf = (bytes) => Math.ceil(bytes / BYTES_PER_TOKEN);

function splitHelp() {
  return [
    "",
    "怎么拆分（拆完每个文件都要在上限以内）：",
    "  1. 按职责拆成多个模块：一个文件只管一件事，例如把存储、界面、快捷键、托盘菜单各放一个文件，原文件只负责组装和导出。",
    "  2. 抽出类型和常量：类型定义、配置表、文案、常量挪到单独的 types / constants 文件，再从原文件引用。",
    "  3. 大组件拆成子组件：把大组件或大函数里相对独立的部分拆成子组件或辅助函数，各占一个文件。",
    "  4. 测试按功能分文件：大测试文件按被测功能拆开，例如 tests/font-size.test.cjs、tests/archive.test.cjs，公共的搭建代码放进 tests/helpers。",
    "  5. 重新暂存再提交：git add <拆出的新文件和改过的原文件>，然后再次 git commit。",
    "",
    `只有确实不是 agent 手写的文件（lockfile、生成代码、第三方原样拷贝、二进制资源）才加进 ${IGNORE_FILE} 的 [ignore] 段。`,
    "手写代码过大请拆分，不要加忽略。紧急情况可用 git commit --no-verify 跳过本次检查。",
  ].join("\n");
}

function main() {
  const all = process.argv.includes("--all");
  const root = git(["rev-parse", "--show-toplevel"]).trim();
  process.chdir(root);

  const ignoreText = fs.existsSync(path.join(root, IGNORE_FILE)) ? fs.readFileSync(path.join(root, IGNORE_FILE), "utf8") : "";
  const rules = parseIgnoreFile(ignoreText);
  const wanted = all ? null : stagedPaths();

  const entries = indexEntries().filter((e) => (e.mode === "100644" || e.mode === "100755") && e.stage === "0" && (!wanted || wanted.has(e.file)));
  const sizes = blobSizes([...new Set(entries.map((e) => e.sha))]);

  const offenders = [];
  const allowed = [];
  const allowlistStillOver = new Set();
  for (const entry of entries) {
    const bytes = sizes.get(entry.sha) ?? 0;
    const tokens = tokensOf(bytes);
    if (tokens <= MAX_TOKENS) continue;
    if (isIgnored(entry.file, rules.ignore) || isBinaryBlob(entry.sha)) continue;
    if (rules.allowlist.has(entry.file)) {
      allowed.push({ file: entry.file, bytes, tokens });
      allowlistStillOver.add(entry.file);
      continue;
    }
    offenders.push({ file: entry.file, bytes, tokens });
  }

  for (const item of allowed) {
    console.error(`提示：${item.file} 约 ${fmt(item.tokens)} token，超过上限 ${fmt(MAX_TOKENS)}，因在 ${IGNORE_FILE} 的过渡期白名单里暂时放行，请尽快拆分。`);
  }

  if (all) {
    const indexed = new Set(entries.map((e) => e.file));
    for (const file of rules.allowlist) {
      if (allowlistStillOver.has(file)) continue;
      const why = indexed.has(file) ? "已经在上限以内" : "已不在仓库里";
      console.error(`提示：过渡期白名单里的 ${file} ${why}，可以从 ${IGNORE_FILE} 删掉这一行。`);
    }
  }

  if (!offenders.length) {
    if (all) console.log(`文件大小检查通过：${entries.length} 个文件都在 ${fmt(MAX_TOKENS)} token 以内（或已忽略、在白名单里）。`);
    return 0;
  }

  const scope = all ? "仓库里" : "本次暂存";
  const lines = [
    all ? "文件大小检查未通过。" : "提交被拦下了。",
    `${scope}有 ${offenders.length} 个文件超过 ${fmt(MAX_TOKENS)} token 上限（按 字节数 ÷ 4 估算，量的是暂存的内容）：`,
    ...offenders.map((o) => `  ${o.file}：${fmt(o.bytes)} 字节，约 ${fmt(o.tokens)} token（上限 ${fmt(MAX_TOKENS)}）`),
    splitHelp(),
  ];
  console.error(lines.join("\n"));
  return 1;
}

if (require.main === module) {
  try {
    process.exitCode = main();
  } catch (error) {
    console.error(`文件大小检查出错：${error.message}`);
    process.exitCode = 2;
  }
}

module.exports = { parseIgnoreFile, isIgnored, tokensOf, MAX_TOKENS };
