# backnotprop/pstack 项目级技能

本仓库把 [backnotprop/pstack](https://github.com/backnotprop/pstack) 作为**项目级 Agent Skills** 检出即用。它是 Cursor 官方 `cursor/plugins/pstack` 的独立多 harness 镜像，经 [`npx skills`](https://skills.sh) 安装到 Claude Code、Codex 与 Cursor。

| 项 | 值 |
| --- | --- |
| 来源 | https://github.com/backnotprop/pstack |
| 版本 | 插件 `0.15.9`（上游 `cursor/plugins/pstack @ e43c7ee`） |
| 提交 | `124f622bcaeac490e7e9dac6af83f3ef9611d554` |
| 许可 | MIT（见 `third_party/backnotprop-pstack/`） |
| 技能数 | 50（与源仓库 `skills/` 一致） |
| 锁文件 | `skills-lock.json` |

不使用 Cursor 官方 `cursor/plugins` 整仓 vendor，也不使用 `ericlitman/open-pstack`。

## 布局

`npx skills add` 把 Cursor / Codex 的项目技能写到 `.agents/skills/`，Claude Code 写到 `.claude/skills/`。本仓库再把同一套树复制到 `.codex/skills/` 与 `.cursor/skills/`，以便仍扫描这些路径的 CLI 能从检出加载。

| 根目录 | 技能数 |
| --- | --- |
| `.agents/skills/` | 50 |
| `.claude/skills/` | 50 |
| `.codex/skills/` | 50 |
| `.cursor/skills/` | 50 + 既有 `verify-draft` |

`.cursor/skills/verify-draft/` 是本仓库自己的 Windows 验证技能，**不是** pstack 的一部分，刷新时不要覆盖或删除。

Agents 复制到 `.cursor/agents/` 与 `.claude/agents/`。

署名：`third_party/backnotprop-pstack/LICENSE`、`third_party/backnotprop-pstack/MIRROR.md`。

## 刷新

在仓库根目录：

```bash
npx skills add backnotprop/pstack --skill '*' --copy -y -a claude-code -a cursor -a codex
cp -a .agents/skills/. .codex/skills/
cp -a .agents/skills/. .cursor/skills/
```

不要删 `.cursor/skills/verify-draft/`。然后把源仓库当前 `LICENSE` / `MIRROR.md` 拷回 `third_party/backnotprop-pstack/`，并更新本文的提交 SHA。

不要改 `src/` 或 `src-tauri/`。
