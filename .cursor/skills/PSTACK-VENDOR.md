# Vendored pstack Agent Skills

These project-level skills (and the agents under `.cursor/agents/` / `.claude/agents/`) are copied from the public Cursor plugin **[cursor/plugins pstack](https://github.com/cursor/plugins/tree/main/pstack)** so Cursor, Claude Code, and Codex CLIs can load them from this checkout without a plugin install.

- **Source:** https://github.com/cursor/plugins/tree/main/pstack (`skills/` and `agents/`)
- **Upstream commit:** `d0ef80d86795816da932a153458c5dbe192d294e` (2026-10-06)
- **License:** MIT. Copyright (c) 2026 Lauren Tan
- **Full license text:** [PSTACK-LICENSE](./PSTACK-LICENSE) (same as upstream `pstack/LICENSE`)
- **Purpose:** project-level Agent Skills for Cursor (`.cursor/skills/`), Claude Code (`.claude/skills/`), and Codex (`.codex/skills/`). Skill trees are identical across those three roots. `verify-draft` is this repo’s own skill and lives only under `.cursor/skills/`.

Plugin `docs/` and the pstack README are **not** vendored. Sibling-skill relative links still work. A few `poteto-help` links to `../../README.md` and `../../docs/guide/*.md` point at the plugin tree and will not resolve here; use the upstream repo for those pages.

Do not edit these copies as if they were first-party. Refresh by re-copying from upstream pstack.
