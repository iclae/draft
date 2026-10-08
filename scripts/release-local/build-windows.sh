#!/usr/bin/env bash
# 在 box（Linux）上交叉编译 Windows NSIS 安装包，按 Tauri 2 官方指南使用 cargo-xwin。
# 只产出 draft_<版本>_x64-setup.exe；.msi 依赖 WiX，只能在 Windows 上构建，因此不再提供。
#
# 一次性准备（Debian/Ubuntu）：
#   sudo apt install nsis lld llvm clang
#   rustup target add x86_64-pc-windows-msvc
#   cargo install --locked cargo-xwin
# cargo-xwin 首次运行会下载 MSVC CRT 与 Windows SDK（接受微软许可）到缓存目录。
#
# 用法：scripts/release-local/build-windows.sh [--out 目录]
# 产物：<目录>/draft_<版本>_x64-setup.exe（默认 dist/release-local）
source "$(dirname "$0")/common.sh"

OUT="$REPO_ROOT/dist/release-local"
while [ $# -gt 0 ]; do
  case "$1" in
    --out) OUT="$2"; shift 2 ;;
    *) die "未知参数 $1" ;;
  esac
done

need makensis "sudo apt install nsis"
need lld-link "sudo apt install lld"
need llvm-rc "sudo apt install llvm"
need cargo-xwin "cargo install --locked cargo-xwin"
grep -qx x86_64-pc-windows-msvc <<< "$(rustup target list --installed)" || die "缺少 Rust 目标：rustup target add x86_64-pc-windows-msvc"

cd "$REPO_ROOT"
node scripts/check-version.cjs
[ -x node_modules/.bin/tauri ] || npm ci --no-audit --no-fund

say "交叉编译 x86_64-pc-windows-msvc（NSIS）"
start=$(date +%s)
node_modules/.bin/tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis
say "构建用时 $(( $(date +%s) - start )) 秒"

SETUP="src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/$WIN_SETUP"
[ -f "$SETUP" ] || die "没有找到 $SETUP"
say "检查安装包"
kind="$(file -b "$SETUP")"; echo "$kind"
[[ "$kind" == *"PE32 executable"*"Nullsoft Installer"* ]] || die "不是 NSIS 安装程序"
if command -v 7z >/dev/null 2>&1; then
  grep -q ' draft\.exe$' <<< "$(7z l "$SETUP")" || die "安装包里没有 draft.exe"
  grep -q 'PE32+ executable.*x86-64' <<< "$(7z e -so "$SETUP" draft.exe | file -)" || die "draft.exe 不是 x64 程序"
  echo "安装包内含 x64 draft.exe"
else
  echo "未安装 7z，跳过安装包内容检查（sudo apt install 7zip）"
fi

mkdir -p "$OUT"
cp -f "$SETUP" "$OUT/$WIN_SETUP"
echo "$(cd "$OUT" && pwd)/$WIN_SETUP  $(file_size "$OUT/$WIN_SETUP") 字节  sha256 $(sha256_of "$OUT/$WIN_SETUP")"
