# Vendored open-pstack Agent Skills

These project-level skills (and agents under `.claude/agents/` / `.codex/agents/`) are copied from the community port **[ericlitman/open-pstack](https://github.com/ericlitman/open-pstack)** so Claude Code and Codex CLIs can load them from this checkout (Cursor also discovers `.claude/skills/` and `.codex/skills/`). This is **not** a wholesale copy of the official Cursor plugin at `cursor/plugins` `pstack`.

- **Source:** https://github.com/ericlitman/open-pstack (`plugins/pstack/skills/` and `plugins/pstack/agents/`)
- **Upstream commit:** `1b03678171f6f400ae2cc9dc4e7a4a6a13e4bb43` (2026-10-05)
- **License:** MIT. Copyright (c) 2026 Lauren Tan (pstack origin). Additional MIT notices for skills imported from cursor-team-kit: see [PSTACK-LICENSE-cursor-team-kit](./PSTACK-LICENSE-cursor-team-kit)
- **Full pstack license text:** [PSTACK-LICENSE](./PSTACK-LICENSE)
- **Purpose:** Claude Code (`.claude/skills/`) and Codex (`.codex/skills/`) project-level skills. The two trees are identical. This repo’s own `verify-draft` skill stays only under `.cursor/skills/`.

Plugin `docs/`, marketplace/hooks, and `verify-open-pstack` are **not** vendored. Refresh by re-copying from open-pstack.
