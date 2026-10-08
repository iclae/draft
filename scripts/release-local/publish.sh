#!/usr/bin/env bash
# 在 box 上运行：把 dist 目录里的安装包上传到 GitHub Release。
# 默认只创建/更新草稿 Release（标签 v<版本>），不会公开；确认无误后加 --publish 才改为正式发布。
# 标签必须已推送到 GitHub。需要环境变量 GH_TOKEN（box 上：GH_TOKEN=$GITHUB_PERSONAL_ACCESS_TOKEN）。
#
# 用法：scripts/release-local/publish.sh [--dir dist/release-local] [--publish]
#        [--repo iclae/draft] [--tag v0.0.0-test --test]
# --test 只用于演练：允许标签与版本号不一致，且禁止 --publish。
source "$(dirname "$0")/common.sh"

DIR="$REPO_ROOT/dist/release-local"
REPO="iclae/draft"
TAG="v$VERSION"
PUBLISH=0
TEST=0
while [ $# -gt 0 ]; do
  case "$1" in
    --dir) DIR="$2"; shift 2 ;;
    --repo) REPO="$2"; shift 2 ;;
    --tag) TAG="$2"; shift 2 ;;
    --publish) PUBLISH=1; shift ;;
    --test) TEST=1; shift ;;
    *) die "未知参数 $1" ;;
  esac
done

need gh "https://cli.github.com/"
need jq "sudo apt install jq"
[ -n "${GH_TOKEN:-}" ] || die "请设置 GH_TOKEN"
cd "$REPO_ROOT"
if [ "$TEST" = 1 ]; then
  [ "$PUBLISH" = 0 ] || die "--test 不能和 --publish 一起用"
  node scripts/check-version.cjs
else
  node scripts/check-version.cjs --tag "$TAG"
fi

ASSETS=("$MAC_DMG" "$MAC_APP_TGZ" "$WIN_SETUP")
for f in "${ASSETS[@]}"; do [ -f "$DIR/$f" ] || die "缺少 $DIR/$f"; done
SUMS="$DIR/SHA256SUMS.txt"
(cd "$DIR" && for f in "${ASSETS[@]}"; do printf '%s  %s\n' "$(sha256_of "$f")" "$f"; done) > "$SUMS"
ASSETS+=("SHA256SUMS.txt")

tag_sha="$(gh api "repos/$REPO/git/ref/tags/$TAG" --jq .object.sha 2>/dev/null)" || die "GitHub 上没有标签 $TAG，请先 git push origin $TAG"
head_sha="$(git rev-parse HEAD)"
[ "$tag_sha" = "$head_sha" ] || echo "注意：标签 $TAG 指向 ${tag_sha:0:7}，当前检出的是 ${head_sha:0:7}"

release_json="$(gh api --paginate "repos/$REPO/releases?per_page=100" --jq ".[] | select(.tag_name == \"$TAG\")")"
release_json="$(head -n 1 <<< "$release_json")"
if [ -z "$release_json" ]; then
  say "创建草稿 Release $TAG"
  body=$(printf '%s\n' \
    "未签名安装包，首次打开需要手动放行，见 README「安装」。" \
    "" \
    "- macOS 12+（Intel 与 Apple Silicon 通用）：$MAC_DMG" \
    "- Windows 10/11 x64：$WIN_SETUP" \
    "" \
    "校验值见 SHA256SUMS.txt。")
  release_json="$(gh api "repos/$REPO/releases" -f tag_name="$TAG" -f name="draft $TAG" -f body="$body" -F draft=true)"
fi
RELEASE_ID="$(jq -r .id <<< "$release_json")"
is_draft="$(jq -r .draft <<< "$release_json")"
[ "$is_draft" = true ] || die "Release $TAG 已经公开，脚本不会改动已发布的 Release"
echo "Release $TAG：id $RELEASE_ID（草稿）"

for f in "${ASSETS[@]}"; do
  old_id="$(gh api "repos/$REPO/releases/$RELEASE_ID/assets?per_page=100" --jq ".[] | select(.name == \"$f\") | .id")"
  [ -z "$old_id" ] || gh api -X DELETE "repos/$REPO/releases/assets/$old_id" >/dev/null
  say "上传 $f"
  size="$(gh api -X POST "https://uploads.github.com/repos/$REPO/releases/$RELEASE_ID/assets?name=$f" \
    -H "Content-Type: application/octet-stream" --input "$DIR/$f" --jq .size)"
  [ "$size" = "$(file_size "$DIR/$f")" ] || die "$f 上传后大小不符（$size）"
done

say "Release 资产"
gh api "repos/$REPO/releases/$RELEASE_ID/assets?per_page=100" --jq '.[] | "\(.name)  \(.size)"'
if [ "$PUBLISH" = 1 ]; then
  gh api -X PATCH "repos/$REPO/releases/$RELEASE_ID" -F draft=false -f make_latest=true --jq '"已发布：\(.html_url)"'
else
  echo "草稿未公开。确认后运行：scripts/release-local/publish.sh --publish"
fi
