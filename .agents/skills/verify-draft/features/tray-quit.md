# 托盘退出

托盘右键「退出」会完全结束草稿进程并移除图标；与只隐藏的关闭按钮和 Escape 区别明确。

## Sub-features

- `quit-menu`：右键菜单显示中文「退出」。
- `quit-process`：点击后本 run draft.exe 结束，草稿窗口消失。
- `quit-tray`：托盘图标移除，持久化文字与偏好保留。

## How to get to it (user POV)

在任务栏或隐藏图标区域右键草稿图标，左键菜单「退出」。窗口隐藏时也可通过该入口退出。

## Driving it with draft-uia

Preconditions: baseline 与 doctor 通过，本 run app 存活。先完成需要运行中窗口的其他验证；退出后不能继续 drive。

- **隐藏状态退出。** `& $h -Action drive -RunId $r -Step hide-escape`；再运行 `& $h -Action drive -RunId $r -Step tray-quit`。before 证明隐藏仍存活，中间菜单截图与 input 日志证明真实「退出」动作，after 本 run draft.exe 数量为 0、窗口列表为空。
- **观察图标移除。** `& $h -Action evidence -RunId $r -Label tray-quit-proof`。读取桌面截图与 Explorer UIA 树，确认先前「草稿」图标消失；若 Explorer 延迟，等待后再次执行该命令，记录延迟，未消失不能通过。比较退出前后 scratch 的 text/alwaysOnTop/autostart/globalShortcut 不变。
- **可见状态入口。** 若本次要求覆盖可见退出，cleanup 原 run 后用新 RunId launch；窗口可见时直接运行 `& $h -Action drive -RunId $r -Step tray-quit`，单独保留证据。不要复用已结束 run 的 drive。
- **清理开发进程。** `& $h -Action cleanup -RunId $r -RestoreScratch`。只清理本 run 仍存活的 npm/tauri/监控树，清理后 artifacts 内截图、账本与日志仍存在。

## Gotchas

- tauri dev 的包装进程可能在 app 退出后仍存活；app 结束必须在 cleanup 前证明，不能把强制停止进程当作托盘退出成功。
- 退出后的 doctor 默认要求 app 存活，会失败；用 evidence 只读捕获无 app 状态。
- Windows 可能暂存托盘残影，须看 UIA 树与后续截图；图标移除不能只凭窗口消失推断。
