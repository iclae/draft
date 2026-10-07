# 隐藏窗口

Escape 或原生关闭按钮会隐藏草稿而不退出进程；旧 Ctrl+Shift+空格不再唤起窗口，托盘左键或右键「显示」可恢复编辑。

## Sub-features

- `hide-escape`：编辑区按 Escape 隐藏。
- `hide-close`：点击窗口关闭按钮隐藏。
- `hide-stays-alive`：隐藏后本 run draft.exe 存活，偏好不变。
- `hide-no-hotkey`：旧全局快捷键不显示窗口。
- `hide-restore`：两种托盘入口分别恢复。

## How to get to it (user POV)

显示窗口后在编辑区按 Escape，或点击标题栏关闭按钮。隐藏后使用任务栏草稿图标恢复；完全退出需右键「退出」。

## Driving it with draft-uia

Preconditions: baseline 与 doctor 通过，窗口可见。旧热键条目额外要求本 run PowerShell 拥有可验证的原生控制台窗口句柄，否则明确记录未验证。

- **Escape 隐藏。** `& $h -Action drive -RunId $r -Step hide-escape`。after visible=false，本 run app PID 仍存活；对照 before/after scratch 的 text/alwaysOnTop/autostart/globalShortcut 不变。
- **旧热键不唤起。** `& $h -Action drive -RunId $r -Step legacy-hotkey`。在已核对的本 run 控制台前台发送 Ctrl+Shift+空格，窗口继续隐藏；没有控制台句柄则失败并记未验证，不能向用户其他窗口发键。
- **左键恢复。** `& $h -Action drive -RunId $r -Step tray-left`。窗口恢复，编辑区聚焦，内容保留。
- **关闭按钮隐藏。** `& $h -Action drive -RunId $r -Step hide-close`。点击真实原生关闭控件，after visible=false 且相同 app PID 存活。
- **右键恢复。** `& $h -Action drive -RunId $r -Step tray-show`。真实菜单「显示」恢复窗口与焦点。
- **证明。** `& $h -Action evidence -RunId $r -Label hide-proof`。保留两种隐藏与恢复入口的前后证据，doctor 可以在隐藏时确认实例仍可驱动。

## Gotchas

- SendKeys 的 Escape 必须发送给已核对焦点的草稿编辑区；在菜单中按 Escape 只关闭菜单。
- 隐藏窗口不在常规可见 UIA 搜索中；助手按记录的 app PID 枚举原生「草稿」句柄，不能把没搜到窗口当作进程退出。
- 未暴露原生关闭控件时该入口记未验证；不能用内部 hide API 代替关闭按钮。
- Windows Terminal 等宿主常不为 PowerShell 提供 MainWindowHandle，旧热键入口可能受此阻塞；失败后 cleanup，再新 run 检查其他入口。
