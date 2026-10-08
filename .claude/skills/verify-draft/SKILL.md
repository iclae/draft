---
name: verify-draft
description: 在 Windows 上通过 PowerShell 与 UI Automation 验证草稿的 Tauri 2 桌面窗、WebView2 和系统托盘；修改置顶、保存、隐藏、托盘显示、归档或退出行为后使用。
---

# 验证草稿

先读 [feature map](features/README.md)，再读本次涉及的 feature。以真实用户输入和托盘操作证明行为，完成条件是动作前后证据、持久化结果、退出结果可核对，cleanup 后证据仍存在。窗口标题「草稿」，identifier `com.iclae.draft`。本助手名为 `draft-uia`，不依赖 Playwright、CDP 或应用内部命令。

## Launch

在已登录且解锁的 Windows 桌面、与 Explorer 相同权限的 Windows PowerShell 5.1 中执行；所有调用非交互，不询问确认。需要 Node 20+、Rust、WebView2、Windows 桌面与 .NET Framework UI Automation。无人值守 agent 必须运行在该用户桌面会话；SSH/服务的 Session 0 无法代替 GUI 验证。

首轮证明应在 ebony-pc Windows checkout（`D:\Documents\dev\draft`）跑：launch → doctor → 至少 drive pin-toggle 一条 → evidence → cleanup。Linux 共享机 `/workspace/Projects/draft` 只做静态检查与 `npm test`；当前助手尚未经过 Windows GUI 首轮证明，draft bot 接手后必须执行下面闭环，不能把 Linux 测试标记为 GUI 通过。

```powershell
Set-Location 'D:\Documents\dev\draft'
npm ci
if ($LASTEXITCODE -ne 0) { throw '依赖安装失败' }
& '.\.cursor\skills\verify-draft\scripts\check-syntax.ps1'
$h = '.\.cursor\skills\verify-draft\scripts\control.ps1'
$r = 'ebony-' + (Get-Date -Format 'yyyyMMdd-HHmmss')
try {
    & $h -Action launch -RunId $r
    & $h -Action doctor -RunId $r
    & $h -Action drive -RunId $r -Step pin-toggle
    & $h -Action evidence -RunId $r -Label pin-proof
} finally {
    $manifest = ".\.cursor\skills\verify-draft\artifacts\$r\run.json"
    if (Test-Path $manifest) { & $h -Action cleanup -RunId $r -RestoreScratch }
}
Get-ChildItem ".\.cursor\skills\verify-draft\artifacts\$r"
```

助手实际启动 `npm start` → `tauri dev`（`npm run dev` 等价），180 秒内等待本 run 的 `src-tauri\target\debug\draft.exe`、唯一「草稿」窗口可见及置顶按钮启用。首次 Rust 编译超过超时会清理本 run，保留日志；编译完成后用新 RunId 重试。`npm run smoke` / `DRAFT_SMOKE=1` 只做可见后退出；不能验证交互，launch 遇到后者拒绝执行。不打包、不签名。

launch 在启动前备份 `%APPDATA%\com.iclae.draft\scratch.json` 的原始字节或记录文件不存在。不覆盖、不预置用户草稿，不修改全局 APPDATA。启动会按应用现有偏好恢复自启注册；此 skill 的五条主路径不切换自启、不验证真实登录启动，也不覆盖归档；归档另见 [archive](features/archive.md)。

## Doctor

```powershell
& $h -Action doctor -RunId $r
```

只读检查：run 账本、checkout 路径与 HEAD、产品源码/依赖无未提交变化、唯一的本 run `draft.exe`、真实开发可执行路径与「草稿」窗口句柄。检查进程归属使用 PID、创建时间和可执行路径，输出 `doctor.json`。隐藏/最小化不视为退出；doctor 成功不等于窗口可见。

launch 和每次 drive 都检查外部 draft/tauri 实例；发现我们未启动的实例或其他 run 的启动监控器存活即拒绝，绝不驱动用户会话。出现异常先执行 doctor；托盘退出后 app 不存在是预期结果，改用 evidence 检查退出，不再要求 doctor 成功。

## Drive

```powershell
& $h -Action drive -RunId $r -Step tray-left
& $h -Action drive -RunId $r -Step pin-toggle
& $h -Action drive -RunId $r -Step save-text -Text "本轮草稿第一行`r`n第二行：中文"
& $h -Action drive -RunId $r -Step hide-escape
& $h -Action drive -RunId $r -Step tray-show
& $h -Action drive -RunId $r -Step restart
& $h -Action drive -RunId $r -Step tray-quit
& $h -Action drive -RunId $r -Step hotkey-set -Shortcut "CommandOrControl+Shift+D"
& $h -Action drive -RunId $r -Step hotkey-press
& $h -Action drive -RunId $r -Step hotkey-clear
$custom = [System.IO.Path]::GetFullPath(".\.cursor\skills\verify-draft\artifacts\$r\archive-custom")
& $h -Action drive -RunId $r -Step save-text
& $h -Action drive -RunId $r -Step archive-clear
& $h -Action drive -RunId $r -Step archive-open
& $h -Action drive -RunId $r -Step archive-set -ArchiveDir $custom
& $h -Action drive -RunId $r -Step save-text
& $h -Action drive -RunId $r -Step archive-unavailable
& $h -Action drive -RunId $r -Step archive-reset
```

先确认窗口名与本 run PID，再从窗口 UIA 树优先匹配 `alwaysOnTop` / `editor`；WebView2 未暴露 HTML id 时匹配无障碍名称「置顶」「取消置顶」「草稿内容」。匹配必须唯一、可见且启用。使用 UIA 边界中心点击，不写固定屏幕坐标；保存通过编辑器聚焦、Ctrl+A、剪贴板粘贴触发真实输入并恢复原剪贴板。没有内部 setter、文件注入或测试端点。

托盘按 Explorer 中唯一「草稿」tooltip 匹配，必要时展开中英文「显示隐藏的图标」按钮；左右键均为真实鼠标事件。右键菜单项必须属于本 run app PID，名称为「显示」「归档并清空」「打开归档文件夹」「设置归档文件夹…」（带当前目录，默认为「设置归档文件夹…（默认）」，自定义路径超过 36 字符从中间用「…」截短）「恢复默认归档文件夹」（默认目录时置灰）「开机自启」「设置召唤热键」（已设置时带当前组合，如「设置召唤热键（Ctrl+Shift+D）」）「清除召唤热键」「退出」。未暴露名称、同名不唯一或焦点受阻则记录失败，不能猜坐标或改用应用内部 show/hide API。

置顶视觉标准：`aria-pressed=true` → 竖实心钉 `pin-fill`、正常文字色；false → 斜实心钉 `pin-angle-fill`、淡色；按钮 `border: 0`。每次 `pin-toggle` 验证无障碍名称、原生 `WS_EX_TOPMOST` 和 `scratch.json.alwaysOnTop` 同步，截图检查形状、颜色与边框。连续执行两次覆盖开启/关闭。UIA 不保证暴露原始 HTML `aria-pressed`，有 TogglePattern 才记录 toggle；缺失时报告「原始 aria-pressed 未直接读取」，不能把名称或 JSON 冒充 DOM 属性证明。源代码映射可读 `src/index.html`、`src/main.js` 和 `src/styles.css`，配合 `npm test`，但不替代截图观察。

## Evidence

```powershell
& $h -Action evidence -RunId $r -Label regression-proof
```

证据落在 `.cursor/skills/verify-draft/artifacts/<run-id>/`，实际 RunId 由 launch 输出或上面的 `$r` 确定。每次 drive 自动保存 before/after；中间菜单及退出另存证据，异常保存 failure。截图是整个虚拟桌面，UIA 树限于本 run app 和 Explorer；可能包含用户桌面信息，保持本地，不自动上传。

- `run.json`：HEAD、工具版本、路径、启动器身份、原文件是否存在。
- `tree-*.json`：本 run 进程树身份账本，退出后仍保留；`launch-*.stdout.txt` / `stderr.txt`：真实启动输出。
- `actions.jsonl`：时间、动作、输入/目标状态、通过或失败；`doctor.json`：最近一次就绪检查。
- 每个带时间和随机后缀的证据组：`.png` 截图、`.uia.json` 无障碍快照、`.state.json` 可见/最小化/置顶和存活 PID、`.scratch.json` 当时的原始持久化文件。
- `scratch.before.json`：启动前备份，文件原本不存在则只记录在 manifest。

证明需要成对动作和结果：读截图中的图钉/菜单/文字，对照 UIA 焦点与名称、原生可见性、持久化字段；保存必须重启再读编辑区；隐藏必须确认 app 仍存活；退出必须确认 app 消失且托盘图标消失。助手输出 pass 只代表该命令内的断言，视觉、原始 ARIA 和其他入口仍按 feature map 单独报告通过/失败/未验证及原因。任何异常后在 finally 执行 cleanup，保留该次证据，修复后以新 RunId 重跑。

## Cleanup

```powershell
& $h -Action cleanup -RunId $r -RestoreScratch
Get-ChildItem ".\.cursor\skills\verify-draft\artifacts\$r"
```

先停止本 run 监控，补记仍属于已记录父进程的子树，然后逐一核对 PID、创建时间、可执行路径，只停止本 run 的 PID 树（npm/tauri/WebView2 与助手启动器）。不按进程名批量终止；PID 被其他进程复用则跳过。确认本 run 无存活进程后，`-RestoreScratch` 才恢复原字节；原本无文件则删除本轮产生的 scratch.json。随后只删除 `run.json` 的 `archives` 里记录的本 run 归档文件，且仅当文件仍存在、SHA256 与记录一致；其他文件、默认归档目录和本 run 内的自定义归档目录都保留，自定义目录作为证据。若出现外部实例，拒绝恢复共享数据。省略该开关会保留本轮草稿，适合检查后继续使用。

cleanup 可重复调用；只删除监控停止标记（下一次同 run 重启时）、已授权恢复的 scratch.json 和上述已记录且哈希一致的归档文件，永不删除 artifacts、截图、日志、原始备份和账本。`restart` 通过托盘退出再停止本 run 的旧开发进程，沿用原备份启动新 session，不改原始恢复基线。cleanup 不操作自启注册；如果另行手动切换过自启，先通过托盘恢复原勾选再退出，不能仅恢复 JSON。

## Helpers

驾驶公共入口是 `scripts/control.ps1`，在 Windows PowerShell 5.1 执行。若会话执行策略禁止脚本，用单次进程参数，不改机器策略：

```powershell
powershell.exe -NoProfile -NonInteractive -STA -ExecutionPolicy Bypass -File .\.cursor\skills\verify-draft\scripts\control.ps1 -Action launch -RunId ebony-first-proof
powershell.exe -NoProfile -NonInteractive -STA -ExecutionPolicy Bypass -File .\.cursor\skills\verify-draft\scripts\control.ps1 -Action doctor -RunId ebony-first-proof
powershell.exe -NoProfile -NonInteractive -STA -ExecutionPolicy Bypass -File .\.cursor\skills\verify-draft\scripts\control.ps1 -Action drive -RunId ebony-first-proof -Step pin-toggle
powershell.exe -NoProfile -NonInteractive -STA -ExecutionPolicy Bypass -File .\.cursor\skills\verify-draft\scripts\control.ps1 -Action evidence -RunId ebony-first-proof -Label pin-proof
powershell.exe -NoProfile -NonInteractive -STA -ExecutionPolicy Bypass -File .\.cursor\skills\verify-draft\scripts\control.ps1 -Action cleanup -RunId ebony-first-proof -RestoreScratch
```

顺序执行并检查每条退出码，任一步失败仍执行末尾 cleanup。交互 Windows PowerShell 默认 STA；从其他宿主调用必须用上述 `powershell.exe -STA`。

`control.ps1` 支持 launch / doctor / drive / evidence / cleanup；drive 支持 `tray-left`、`tray-menu`、`tray-show`、`minimize`、`pin-toggle`、`save-text`、`restart`、`hide-escape`、`hide-close`、`legacy-hotkey`、`hotkey-set`、`hotkey-press`、`hotkey-conflict`、`hotkey-clear`、`archive-clear`、`archive-open`、`archive-set`、`archive-reset`、`archive-unavailable`、`tray-quit`。`archive-set` 需要 `-ArchiveDir`，路径必须在本 run 的 artifacts 目录内，否则拒绝。语法检查入口为 `scripts/check-syntax.ps1`：

```powershell
powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File .\.cursor\skills\verify-draft\scripts\check-syntax.ps1
```

只调用 PowerShell Parser，检查全部 `.ps1`，不启动应用。Linux 有 pwsh 时可执行 `pwsh -NoProfile -File .cursor/skills/verify-draft/scripts/check-syntax.ps1`；没有解析器时报告未检查，不能将文本核对当成语法通过。

其余三个脚本为内部依赖：`common.ps1` 管路径/账本/隔离/清理，`uia.ps1` 管 UIA/原生只读状态/输入/截图，`runner.ps1` 由 launch 自动调用并持续记 PID 树，不单独启动。更新 feature map 时可使用 pstack `/maintain-verification-skill`。
