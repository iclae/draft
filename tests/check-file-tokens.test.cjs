// pre-commit 文件大小检查：在临时仓库里真实执行 git commit，验证拦截、放行和钩子串联。
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { test } = require("node:test");

const repoRoot = path.resolve(__dirname, "..");

function makeRepo(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "draft-tokens-"));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const work = path.join(dir, "repo");
  const globalHooks = path.join(dir, "global-hooks");
  const globalConfig = path.join(dir, "gitconfig");
  fs.mkdirSync(path.join(work, "scripts"), { recursive: true });
  fs.mkdirSync(globalHooks);
  const log = path.join(dir, "global-hooks.log");
  for (const name of ["pre-commit", "commit-msg"]) {
    const hook = path.join(globalHooks, name);
    fs.writeFileSync(hook, `#!/bin/sh\necho ${name} >> "${log.replace(/\\/g, "/")}"\nlocal_hook="$(git rev-parse --git-path hooks/${name})"\n[ -x "$local_hook" ] && [ "$(cd "$(dirname "$local_hook")" && pwd -P)" != "$(cd "$(dirname "$0")" && pwd -P)" ] && exec "$local_hook" "$@"\nexit 0\n`);
    fs.chmodSync(hook, 0o755);
  }
  fs.writeFileSync(globalConfig, `[core]\n\thooksPath = ${globalHooks.replace(/\\/g, "/")}\n[user]\n\tname = test\n\temail = test@example.com\n[init]\n\tdefaultBranch = master\n`);
  const env = { ...process.env, GIT_CONFIG_GLOBAL: globalConfig, GIT_CONFIG_NOSYSTEM: "1" };
  delete env.DRAFT_HOOK_CHAINED;

  const run = (cmd, args) => spawnSync(cmd, args, { cwd: work, env, encoding: "utf8" });
  const git = (...args) => run("git", args);
  const write = (file, content) => {
    fs.mkdirSync(path.dirname(path.join(work, file)), { recursive: true });
    fs.writeFileSync(path.join(work, file), content);
  };
  const commit = (message = "c") => git("commit", "-q", "-m", message);

  assert.equal(git("init", "-q").status, 0);
  fs.copyFileSync(path.join(repoRoot, "scripts/check-file-tokens.cjs"), path.join(work, "scripts/check-file-tokens.cjs"));
  fs.copyFileSync(path.join(repoRoot, "scripts/install-git-hooks.cjs"), path.join(work, "scripts/install-git-hooks.cjs"));
  fs.cpSync(path.join(repoRoot, ".githooks"), path.join(work, ".githooks"), { recursive: true });
  fs.copyFileSync(path.join(repoRoot, ".token-limit-ignore"), path.join(work, ".token-limit-ignore"));
  fs.appendFileSync(path.join(work, ".token-limit-ignore"), "legacy/huge.js\nlegacy/gone.js\n");
  write("package.json", "{}\n");
  for (const hook of ["pre-commit", "commit-msg"]) fs.chmodSync(path.join(work, ".githooks", hook), 0o755);
  const install = run(process.execPath, ["scripts/install-git-hooks.cjs"]);
  assert.equal(install.status, 0, install.stderr);
  assert.equal(git("config", "--local", "--get", "core.hooksPath").stdout.trim(), ".githooks");
  git("add", "-A");
  assert.equal(commit("init").status, 0);
  fs.rmSync(log, { force: true });
  const hookLog = () => (fs.existsSync(log) ? fs.readFileSync(log, "utf8").trim().split("\n") : []);
  const checkAll = () => run(process.execPath, ["scripts/check-file-tokens.cjs", "--all"]);
  return { work, git, write, commit, hookLog, checkAll };
}

const big = (bytes) => "x".repeat(bytes - 1) + "\n";

test("超过 5000 token 的手写文件被拦下，报错列出文件、token 数和拆分步骤", (t) => {
  const r = makeRepo(t);
  r.write("src/big.js", big(21000));
  r.git("add", "src/big.js");
  const res = r.commit();
  assert.notEqual(res.status, 0);
  assert.match(res.stderr, /src\/big\.js：21,000 字节，约 5,250 token（上限 5,000）/);
  for (const hint of ["按职责拆成多个模块", "抽出类型和常量", "大组件拆成子组件", "测试按功能分文件", "git add", "[ignore]", "--no-verify"]) {
    assert.ok(res.stderr.includes(hint), hint);
  }
  assert.equal(r.git("rev-list", "--count", "HEAD").stdout.trim(), "1");
});

test("正常大小的文件可以提交，边界 20000 字节放行、20001 字节拦下", (t) => {
  const r = makeRepo(t);
  r.write("src/ok.js", big(20000));
  r.git("add", "-A");
  assert.equal(r.commit().status, 0);
  r.write("src/over.js", big(20001));
  r.git("add", "-A");
  const res = r.commit();
  assert.notEqual(res.status, 0);
  assert.match(res.stderr, /src\/over\.js：20,001 字节，约 5,001 token/);
});

test("lockfile、图片、二进制、第三方 skills 超限也放行，verify-draft 不放行", (t) => {
  const r = makeRepo(t);
  r.write("package-lock.json", big(60000));
  r.write("src-tauri/Cargo.lock", big(60000));
  r.write("src-tauri/icons/icon.png", big(60000));
  r.write("assets/blob.dat", Buffer.concat([Buffer.from([0, 1, 2]), Buffer.alloc(60000, 7)]));
  r.write(".cursor/skills/poteto-mode/scripts/orch/store.ts", big(60000));
  r.write("skills/poteto-mode/SKILL.md", big(60000));
  r.write("src-tauri/gen/schemas/desktop-schema.json", big(60000));
  r.git("add", "-A");
  assert.equal(r.commit().status, 0);
  r.write(".claude/skills/verify-draft/SKILL.md", big(60000));
  r.git("add", "-A");
  const res = r.commit();
  assert.notEqual(res.status, 0);
  assert.match(res.stderr, /\.claude\/skills\/verify-draft\/SKILL\.md/);
});

test("过渡期白名单里的文件放行并提示拆分，--all 提示可删的白名单行", (t) => {
  const r = makeRepo(t);
  r.write("legacy/huge.js", big(40000));
  r.git("add", "-A");
  const res = r.commit();
  assert.equal(res.status, 0, res.stderr);
  assert.match(res.stderr, /legacy\/huge\.js 约 10,000 token.*过渡期白名单/);
  const all = r.checkAll();
  assert.equal(all.status, 0);
  assert.match(all.stderr, /legacy\/gone\.js 已不在仓库里/);
});

test("量的是暂存内容：工作区大暂存区小放行，暂存区大工作区小拦下", (t) => {
  const r = makeRepo(t);
  r.write("src/a.js", "small\n");
  r.git("add", "src/a.js");
  r.write("src/a.js", big(50000));
  assert.equal(r.commit().status, 0);
  r.write("src/b.js", big(50000));
  r.git("add", "src/b.js");
  r.write("src/b.js", "small\n");
  const res = r.commit();
  assert.notEqual(res.status, 0);
  assert.match(res.stderr, /src\/b\.js：50,000 字节/);
});

test("删除超限文件可以提交，修改它会被拦下", (t) => {
  const r = makeRepo(t);
  r.write("src/old.js", big(30000));
  r.git("add", "-A");
  assert.equal(r.git("commit", "-q", "--no-verify", "-m", "legacy").status, 0);
  r.write("src/old.js", big(30001));
  r.git("add", "-A");
  assert.notEqual(r.commit().status, 0);
  r.git("rm", "-q", "-f", "src/old.js");
  assert.equal(r.commit().status, 0);
});

test("文件名带空格和中文时正确列出", (t) => {
  const r = makeRepo(t);
  r.write("文档/小 文件.md", "你好\n");
  r.git("add", "-A");
  assert.equal(r.commit().status, 0);
  r.write("文档/很大 的 笔记.md", big(24000));
  r.git("add", "-A");
  const res = r.commit();
  assert.notEqual(res.status, 0);
  assert.ok(res.stderr.includes("文档/很大 的 笔记.md：24,000 字节，约 6,000 token"), res.stderr);
});

test("原有的全局 pre-commit 和 commit-msg 照常运行，且不会互相回调死循环", (t) => {
  const r = makeRepo(t);
  r.write("src/ok.js", "ok\n");
  r.git("add", "-A");
  assert.equal(r.commit().status, 0);
  assert.deepEqual(r.hookLog(), ["pre-commit", "commit-msg"]);
  r.write("src/big.js", big(30000));
  r.git("add", "-A");
  assert.notEqual(r.commit().status, 0);
  assert.deepEqual(r.hookLog(), ["pre-commit", "commit-msg"]);
});

test("--all 查出仓库里所有未放行的超限文件", (t) => {
  const r = makeRepo(t);
  r.write("src/legacy.js", big(30000));
  r.git("add", "-A");
  r.git("commit", "-q", "--no-verify", "-m", "legacy");
  const all = r.checkAll();
  assert.equal(all.status, 1);
  assert.match(all.stderr, /仓库里有 1 个文件超过 5,000 token 上限/);
  assert.match(all.stderr, /src\/legacy\.js：30,000 字节/);
});
