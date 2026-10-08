# 本地发版脚本共用的变量与函数，由同目录脚本 source。
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
VERSION="$(node -p "require('$REPO_ROOT/package.json').version")"
MAC_DMG="draft_${VERSION}_universal.dmg"
MAC_APP_TGZ="draft_${VERSION}_universal.app.tar.gz"
WIN_SETUP="draft_${VERSION}_x64-setup.exe"

say() { printf '\033[1m==> %s\033[0m\n' "$*"; }
die() { printf '错误：%s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "缺少命令 $1。$2"; }

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

file_size() { wc -c < "$1" | tr -d ' '; }

# 发版用的 Rust 版本（Mac 离线构建所用工具链的版本，升级时改这个文件）
release_rust_version() { tr -d '[:space:]' < "$REPO_ROOT/scripts/release-local/rust-version"; }
