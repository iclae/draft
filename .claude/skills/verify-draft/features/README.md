# 草稿验证地图

此地图供下一任 agent 按真实 Windows 用户路径验证 README「验证界面与回归」中的托盘显示、置顶、保存、隐藏、退出、可选召唤热键和托盘归档。先读 SKILL.md 启动与隔离，再选择条目；同一功能列出的不同入口分别证明。

## Baseline

- ebony-pc，`D:\Documents\dev\draft`，已解锁 Windows 用户桌面、Windows PowerShell 5.1 STA，与 Explorer 同权限。
- 已用 `control.ps1 -Action launch` 启动本 run，并通过 doctor；无其他 draft/tauri 会话。
- 下列命令共用 `$h = '.\.cursor\skills\verify-draft\scripts\control.ps1'`，`$r` 为 launch 的实际 RunId；不复制他人的 RunId。
- 草稿原字节已备份；使用实际原偏好，不假定首次启动一定置顶或草稿为空。若原文件无 autostart，应用默认关闭。若原文件无 `globalShortcut`，召唤热键默认关闭。若原文件无 `archiveDir`，归档使用默认目录 `%APPDATA%\com.iclae.draft\archive`。
- 窗口有中文「草稿内容」编辑区，右下角图钉；启动截图还应确认中文提示、无原生菜单栏、无固定热键提示、输入区上方无控件。不能识别或不能检查的项目记未验证。

## 驾驶约定

harness 名为 `draft-uia`。每条 feature 的 Preconditions 为开始条件；菜单通过托盘真实右键打开，显示通过托盘，不用原生 API 代替显示/隐藏。保存用多行中文与真实剪贴板粘贴；单次操作自动记录前后证据。每轮包在 SKILL 的 try/finally 中，失败和成功都 cleanup，证据保留。

## 证明标准

动作日志 + 前后截图 + UIA 名称/焦点 + 原生可见性/topmost + 原始 scratch.json 组成一条证明。独立核对 `text`、`alwaysOnTop`、`autostart`、`globalShortcut`、`archiveDir`，重启恢复必须从 UI 读回。pin 视觉需读截图；UIA 不能直接读 aria-pressed 时如实标记。清理成功不能代替托盘「退出」证明，左键显示不能代替右键「显示」证明。

这些条目不涵盖自启开关/真实登录启动、所有剪贴板快捷键或强制制造保存错误；它们是 README 的独立验证范围，不能因五条主路径通过便宣称整个 README 回归通过。召唤热键需另跑 [hotkey-summon](hotkey-summon.md)，归档需另跑 [archive](archive.md)，五条主路径通过不代表归档已验证。截图可能包含桌面信息，产物只留本地。每个入口报告通过/失败/未验证及对应文件路径，未到达入口写明尝试命令和缺失条件。

## 索引

| 功能 | 用户入口与结果 |
| --- | --- |
| [托盘显示](tray-show.md) | 左键、已显示时左键、最小化恢复、右键菜单显示与编辑区聚焦 |
| [置顶切换](pin-toggle.md) | 右下角图钉双向切换、视觉、原生置顶与偏好 |
| [保存与恢复](save-persist.md) | 多行输入、250 毫秒延迟、偏好保留、重启读回 |
| [隐藏窗口](hide-escape.md) | Escape、关闭按钮、未设置时旧热键不唤起、托盘恢复 |
| [托盘退出](tray-quit.md) | 右键退出、进程结束、图标移除 |
| [召唤热键](hotkey-summon.md) | 默认关闭、托盘捕获、菜单显示当前组合、按下切换、冲突失败、清除、重启保持 |
| [归档](archive.md) | 托盘归档并清空、打开归档文件夹、设置与恢复默认归档文件夹、自定义目录不可用时失败并保留草稿 |
