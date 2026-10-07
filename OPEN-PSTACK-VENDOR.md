# open-pstack 项目级技能

本仓库把 [ericlitman/open-pstack](https://github.com/ericlitman/open-pstack) 的 pstack 技能作为**项目级 Agent Skills** 检出即用，供 Claude Code、Codex 与 Cursor CLI 从仓库加载。不使用 Cursor 官方 `cursor/plugins` pstack 作为 vendor 源。

| 项 | 值 |
| --- | --- |
| 来源 | https://github.com/ericlitman/open-pstack |
| 标签 | `v1.5.0` |
| 提交 | `1c91e653dd0f2bfcd849f0cce27ae5c07a3a37fb` |
| 许可 | MIT（见 `third_party/open-pstack/`） |
| 上游技能 | `plugins/pstack/skills/` |
| 上游 agents | `plugins/pstack/agents/` |

## 布局

同一套技能树复制到四个根目录（名称与源仓库一致，共 54 个）：

- `.agents/skills/<name>/` — Codex / Cursor / 通用
- `.claude/skills/<name>/` — Claude Code + Cursor
- `.codex/skills/<name>/` — Codex + Cursor
- `.cursor/skills/<name>/` — Cursor 原生（与本仓库 `verify-draft` 并列）

`.cursor/skills/verify-draft/` 是本仓库自己的 Windows 验证技能，**不是** open-pstack 的一部分，刷新时不要覆盖或删除。

Agents 复制到 `.cursor/agents/` 与 `.claude/agents/`。

署名文件：

- `third_party/open-pstack/NOTICE.md`
- `third_party/open-pstack/LICENSE`
- `third_party/open-pstack/LICENSE-cursor-team-kit`
- `third_party/open-pstack/LICENSE-superpowers`

## 刷新

1. 检出目标标签（例如下一版 `v1.x.y`）。
2. 将 `plugins/pstack/skills/*` 全量复制到上述四个 `skills` 根目录。
3. 将 `plugins/pstack/agents/*.md` 复制到 `.cursor/agents/` 与 `.claude/agents/`。
4. 同步该标签的 `NOTICE.md` 与 LICENSE 文件到 `third_party/open-pstack/`。
5. 更新本文的标签与提交 SHA。

不要改 `src/` 或 `src-tauri/`。不要用官方 pstack 覆盖这棵树。
