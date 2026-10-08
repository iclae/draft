#!/usr/bin/env bash
# 在 Mac 上运行（不需要联网）：在 bundle-source.sh 生成的源码包里构建 universal dmg。
# 需要：Xcode 或 Command Line Tools、node。Rust 优先用源码包自带的 toolchain/
#（首次运行解压安装到源码包内的 .rust/，不改动系统）；没有时用 PATH 里的 rustc，
# 但它必须同时装有 x86_64-apple-darwin 和 aarch64-apple-darwin 标准库。
#
# 用法：<源码包目录>/scripts/release-local/build-mac.sh [--out 目录]
# 产物：<目录>/draft_<版本>_universal.dmg 与 draft_<版本>_universal.app.tar.gz（默认 dist/release-local）
source "$(dirname "$0")/common.sh"

OUT="$REPO_ROOT/dist/release-local"
while [ $# -gt 0 ]; do
  case "$1" in
    --out) OUT="$2"; shift 2 ;;
    *) die "未知参数 $1" ;;
  esac
done

[ "$(uname -s)" = Darwin ] || die "build-mac.sh 只能在 macOS 上运行"
need node "请先安装 Node.js。"
need xcrun "请先安装 Xcode Command Line Tools。"
need lipo; need codesign; need hdiutil
cd "$REPO_ROOT"
node scripts/check-version.cjs
[ -f src-tauri/.cargo/config.toml ] || die "缺少 src-tauri/.cargo/config.toml：请在 bundle-source.sh 生成的源码包里运行"
[ -x node_modules/.bin/tauri ] || die "缺少 node_modules/.bin/tauri：请在 bundle-source.sh 生成的源码包里运行"

if [ -d toolchain ]; then
  RUST_VERSION="$(cat toolchain/VERSION)"
  RUST_PREFIX="$REPO_ROOT/.rust"
  if [ "$("$RUST_PREFIX/bin/rustc" --version 2>/dev/null | awk '{print $2}')" != "$RUST_VERSION" ]; then
    say "安装源码包自带的 Rust $RUST_VERSION 到 $RUST_PREFIX"
    rm -rf "$RUST_PREFIX"
    tmp="$(mktemp -d)"
    for tarball in toolchain/*.tar.xz; do
      tar -xJf "$tarball" -C "$tmp"
      dir="$tmp/$(basename "$tarball" .tar.xz)"
      "$dir/install.sh" --prefix="$RUST_PREFIX" --disable-ldconfig --without=rust-docs >/dev/null
    done
    rm -rf "$tmp"
    # 独立安装包把 libLLVM.dylib 放在 lib/，而 rust-objcopy（release 配置 strip 时用）只在
    # lib/rustlib/<主机>/lib 里找它，缺了就会跳过 strip。补一个链接。
    for objcopy in "$RUST_PREFIX"/lib/rustlib/*/bin/rust-objcopy; do
      if [ -e "$objcopy" ]; then ln -sf ../../../libLLVM.dylib "$(dirname "$objcopy")/../lib/libLLVM.dylib"; fi
    done
  fi
  # Tauri CLI 用 `rustup target list` 检查目标；机器上可能有旧版 rustup 或别的工具链，
  # 用一个只报告自带工具链已装目标的 rustup 替身挡在前面，不让它调用系统 rustup。
  mkdir -p "$RUST_PREFIX/shim"
  cat > "$RUST_PREFIX/shim/rustup" <<SHIM
#!/bin/sh
if [ "\$1 \$2" = "target list" ]; then
  for d in "$RUST_PREFIX"/lib/rustlib/*/lib; do t="\${d%/lib}"; echo "\${t##*/} (installed)"; done
  exit 0
fi
echo "rustup 替身：不支持 \$*" >&2
exit 1
SHIM
  chmod +x "$RUST_PREFIX/shim/rustup"
  export PATH="$RUST_PREFIX/shim:$RUST_PREFIX/bin:$PATH"
fi
# 自带工具链排在 PATH 最前，是真实的 rustc/cargo 而不是 rustup 代理，所以 rust-toolchain.toml 不会触发联网安装。
SYSROOT="$(rustc --print sysroot)"
for target in x86_64-apple-darwin aarch64-apple-darwin; do
  [ -d "$SYSROOT/lib/rustlib/$target/lib" ] || die "当前 rustc（$(command -v rustc)）缺少 $target 标准库"
done
say "使用 $(rustc --version)（$(command -v rustc)）"

export CARGO_NET_OFFLINE=true
export MACOSX_DEPLOYMENT_TARGET=12.0
export COPYFILE_DISABLE=1
# 和 GitHub Actions 一样设 CI=true：Tauri 会给 bundle_dmg.sh 加 --skip-jenkins，跳过驱动 Finder
# 排版 dmg 窗口的 AppleScript（无人值守时会卡住或失败），产出与原 CI 相同的 dmg。
export CI=true
rm -f src-tauri/target/universal-apple-darwin/release/bundle/macos/rw.*.dmg
say "构建 universal-apple-darwin"
start=$(date +%s)
node_modules/.bin/tauri build --target universal-apple-darwin --bundles app,dmg
say "构建用时 $(( $(date +%s) - start )) 秒"

BUNDLE=src-tauri/target/universal-apple-darwin/release/bundle
APP="$BUNDLE/macos/draft.app"
BIN="$APP/Contents/MacOS/draft"
DMG="$BUNDLE/dmg/$MAC_DMG"
[ -f "$DMG" ] || die "没有找到 $DMG"

say "检查架构、最低版本、本地化与签名（与原 release.yml 相同）"
archs="$(lipo -archs "$BIN")"; echo "架构：$archs"
[[ "$archs" == *x86_64* && "$archs" == *arm64* ]] || die "不是 universal 二进制"
plist_min="$(/usr/libexec/PlistBuddy -c 'Print :LSMinimumSystemVersion' "$APP/Contents/Info.plist")"
echo "LSMinimumSystemVersion：$plist_min"; [ "$plist_min" = "12.0" ] || die "LSMinimumSystemVersion 不是 12.0"
region="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleDevelopmentRegion' "$APP/Contents/Info.plist")"
locales="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleLocalizations' "$APP/Contents/Info.plist" | tr -d ' ' | tr '\n' ' ')"
echo "CFBundleDevelopmentRegion：$region；CFBundleLocalizations：$locales"
[ "$region" = "zh_CN" ] && [[ " $locales " == *" zh-Hans "* ]] || die "中文本地化声明缺失"
for arch in x86_64 arm64; do
  minos="$(otool -arch "$arch" -l "$BIN" | awk '/LC_BUILD_VERSION/{f=1} f && $1 == "minos" {print $2; exit}')"
  echo "$arch minos：$minos"; [ "$minos" = "12.0" ] || die "$arch minos 不是 12.0"
done
codesign -dv "$APP" 2>&1 | grep -E 'Identifier|Signature|Format'
codesign -dv "$APP" 2>&1 | grep -q 'Signature=adhoc' || die "不是 ad-hoc 签名"
codesign --verify --deep --strict "$APP"
hdiutil verify -quiet "$DMG" || die "dmg 校验失败"

mkdir -p "$OUT"
cp -f "$DMG" "$OUT/$MAC_DMG"
tar -czf "$OUT/$MAC_APP_TGZ" -C "$BUNDLE/macos" draft.app
say "产物"
for f in "$MAC_DMG" "$MAC_APP_TGZ"; do echo "$(cd "$OUT" && pwd)/$f  $(file_size "$OUT/$f") 字节  sha256 $(sha256_of "$OUT/$f")"; done
