// Mirrors .cursor/skills/verify-draft/{SKILL.md,features/} into the other harness skill dirs.
// Usage: node scripts/sync-verify-draft-mirrors.cjs [--check]
const fs = require("node:fs");
const path = require("node:path");

const root = path.resolve(__dirname, "..");
const source = path.join(root, ".cursor/skills/verify-draft");
const mirrors = [".claude", ".codex", ".agents"].map((d) => path.join(root, d, "skills/verify-draft"));
const check = process.argv.includes("--check");

function listFiles(dir, base = dir) {
  if (!fs.existsSync(dir)) return [];
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const full = path.join(dir, e.name);
    return e.isDirectory() ? listFiles(full, base) : [path.relative(base, full)];
  });
}

const wanted = ["SKILL.md", ...listFiles(path.join(source, "features")).map((f) => path.join("features", f))];
const problems = [];

for (const mirror of mirrors) {
  const label = path.relative(root, mirror);
  for (const rel of wanted) {
    const want = fs.readFileSync(path.join(source, rel));
    const dest = path.join(mirror, rel);
    if (fs.existsSync(dest) && fs.readFileSync(dest).equals(want)) continue;
    problems.push(`${label}/${rel} differs`);
    if (!check) {
      fs.mkdirSync(path.dirname(dest), { recursive: true });
      fs.writeFileSync(dest, want);
    }
  }
  for (const rel of listFiles(mirror)) {
    if (wanted.includes(rel)) continue;
    problems.push(`${label}/${rel} is stale`);
    if (!check) fs.rmSync(path.join(mirror, rel));
  }
}

if (check && problems.length) {
  console.error(problems.join("\n") + "\nRun: node scripts/sync-verify-draft-mirrors.cjs");
  process.exit(1);
}
console.log(problems.length ? `synced:\n${problems.join("\n")}` : "verify-draft mirrors in sync");
