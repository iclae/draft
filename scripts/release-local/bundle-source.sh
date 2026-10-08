#!/usr/bin/env bash
# 在 box（有网络的 Linux）上运行：把当前提交打成可在 Mac 上离线构建的源码包。
# 包内含：git archive 的源码、cargo vendor 的全部依赖、指向 vendor 的 .cargo/config.toml、
# 带 macOS 版 Tauri CLI 的 node_modules。
# 加 --with-rust 时再附带官方 Rust 工具链安装包（版本见 scripts/release-local/rust-version；
# x86_64-apple-darwin 主机的 rustc/cargo + x86_64、aarch64 两个 macOS 标准库，约 130 MB）。
# Mac 只在第一次、或 rust-version 升级后需要它：build-mac.sh 会把它装进 Mac 上的缓存目录，之后复用。
#
# 用法：scripts/release-local/bundle-source.sh [--out 目录] [--with-rust]
#        [--rust-host x86_64-apple-darwin|aarch64-apple-darwin] [--allow-dirty]
# 产物：<目录>/draft-src-<版本>-<短提交号>.tar.xz（默认目录 dist/release-local）
source "$(dirname "$0")/common.sh"

OUT="$REPO_ROOT/dist/release-local"
RUST_VERSION="$(release_rust_version)"
RUST_HOST="x86_64-apple-darwin"
WITH_RUST=0
ALLOW_DIRTY=0
while [ $# -gt 0 ]; do
  case "$1" in
    --out) OUT="$2"; shift 2 ;;
    --with-rust) WITH_RUST=1; shift ;;
    --rust-host) RUST_HOST="$2"; shift 2 ;;
    --allow-dirty) ALLOW_DIRTY=1; shift ;;
    *) die "未知参数 $1" ;;
  esac
done

need git; need cargo; need npm; need curl; need xz
cd "$REPO_ROOT"
node scripts/check-version.cjs
if [ "$ALLOW_DIRTY" = 0 ] && [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  die "工作区有未提交的修改；源码包只包含已提交内容。提交后再打包，或加 --allow-dirty。"
fi
COMMIT="$(git rev-parse --short=7 HEAD)"
NAME="draft-src-${VERSION}-${COMMIT}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
SRC="$WORK/$NAME"

say "导出源码 $COMMIT"
mkdir -p "$SRC"
git archive HEAD | tar -x -C "$SRC"
printf '%s\n' "$(git rev-parse HEAD)" > "$SRC/.release-commit"

say "cargo vendor"
(cd "$SRC/src-tauri" && cargo vendor --locked --versioned-dirs ../vendor > "$WORK/vendor-config.toml" 2>"$WORK/vendor.log") || { cat "$WORK/vendor.log" >&2; die "cargo vendor 失败"; }
mkdir -p "$SRC/src-tauri/.cargo"
{
  cat "$WORK/vendor-config.toml" | sed 's#directory = ".*vendor"#directory = "../vendor"#'
  printf '\n[net]\noffline = true\n'
} > "$SRC/src-tauri/.cargo/config.toml"
grep -q 'directory = "../vendor"' "$SRC/src-tauri/.cargo/config.toml" || die "生成 .cargo/config.toml 失败"

say "安装 Tauri CLI（含 macOS 二进制）"
(cd "$SRC" && npm ci --ignore-scripts --no-audit --no-fund >/dev/null)
CLI_VERSION="$(node -p "require('$SRC/node_modules/@tauri-apps/cli/package.json').version")"
for arch in x64 arm64; do
  pkg="@tauri-apps/cli-darwin-$arch"
  (cd "$WORK" && npm pack --silent "$pkg@$CLI_VERSION" >/dev/null)
  mkdir -p "$SRC/node_modules/$pkg"
  tar -xzf "$WORK"/tauri-apps-cli-darwin-$arch-"$CLI_VERSION".tgz -C "$SRC/node_modules/$pkg" --strip-components=1
done
rm -rf "$SRC"/node_modules/@tauri-apps/cli-linux-* "$SRC"/node_modules/@tauri-apps/cli-win32-*

if [ "$WITH_RUST" = 1 ]; then
  CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/draft-release-local/rust-$RUST_VERSION"
  mkdir -p "$CACHE" "$SRC/toolchain"
  say "下载 Rust $RUST_VERSION（主机 $RUST_HOST）"
  for comp in "rustc-$RUST_VERSION-$RUST_HOST" "cargo-$RUST_VERSION-$RUST_HOST" \
              "rust-std-$RUST_VERSION-x86_64-apple-darwin" "rust-std-$RUST_VERSION-aarch64-apple-darwin"; do
    file="$comp.tar.xz"
    if [ ! -f "$CACHE/$file" ]; then
      curl -fsSL --retry 3 -o "$CACHE/$file.part" "https://static.rust-lang.org/dist/$file"
      curl -fsSL -o "$CACHE/$file.sha256" "https://static.rust-lang.org/dist/$file.sha256"
      [ "$(sha256_of "$CACHE/$file.part")" = "$(cut -d' ' -f1 "$CACHE/$file.sha256")" ] || die "$file 校验失败"
      mv "$CACHE/$file.part" "$CACHE/$file"
    fi
    cp "$CACHE/$file" "$SRC/toolchain/"
  done
  printf '%s\n' "$RUST_VERSION" > "$SRC/toolchain/VERSION"
fi

say "打包"
# xz 比 gzip 小三成多（不带 Rust 时约 70 MB），macOS 自带的 tar 能直接解
tar -cf - -C "$WORK" "$NAME" | xz -T0 -6 > "$OUT/$NAME.tar.xz"
echo "$OUT/$NAME.tar.xz ($(du -h "$OUT/$NAME.tar.xz" | cut -f1))"
if [ "$WITH_RUST" = 1 ]; then
  echo "已附带 Rust $RUST_VERSION 工具链"
else
  echo "未附带 Rust 工具链：Mac 上需已缓存 Rust $RUST_VERSION（首次或升级 rust-version 后请加 --with-rust 重新打包）"
fi
echo "拷到 Mac 后：tar -xf $NAME.tar.xz && $NAME/scripts/release-local/build-mac.sh"
