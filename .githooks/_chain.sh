# 由 .githooks/ 下的钩子 source。
# 仓库把 core.hooksPath 设成 .githooks 后，git 就不再运行全局 core.hooksPath 或 .git/hooks 里的钩子。
# chain_previous_hook 找到原本会生效的那个同名钩子并接着运行，免得悄悄把它关掉。
# DRAFT_HOOK_CHAINED 防止对方钩子再回调本目录时死循环。

chain_previous_hook() {
  hook_name="$1"
  shift
  [ -n "$DRAFT_HOOK_CHAINED" ] && return 0
  prev_dir="$(git config --global --type=path --get core.hooksPath 2>/dev/null)" ||
    prev_dir="$(git config --system --type=path --get core.hooksPath 2>/dev/null)" ||
    prev_dir="$(git rev-parse --git-common-dir)/hooks"
  [ -n "$prev_dir" ] && [ -d "$prev_dir" ] || return 0
  own_dir="$(cd "$(dirname "$0")" && pwd -P)"
  prev_dir="$(cd "$prev_dir" && pwd -P)"
  [ "$prev_dir" = "$own_dir" ] && return 0
  prev_hook="$prev_dir/$hook_name"
  [ -f "$prev_hook" ] && [ -x "$prev_hook" ] || return 0
  DRAFT_HOOK_CHAINED=1
  export DRAFT_HOOK_CHAINED
  exec "$prev_hook" "$@"
}
