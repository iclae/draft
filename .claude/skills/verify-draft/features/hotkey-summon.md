# 召唤热键

托盘捕获可选召唤热键：空偏好不注册；捕获成功后按下切换显示/隐藏；冲突保留原组合并给出中文失败。窗口底部没有固定热键提示。

## Sub-features

- `hotkey-disabled`：新文件或旧文件无 `globalShortcut` 时不注册，托盘左键仍可显示。
- `hotkey-capture`：右键「设置召唤热键」后窗口显示，按下空闲组合写入 `scratch.json`，托盘项变为「设置召唤热键（Ctrl+Shift+D）」这类带组合的文案。
- `hotkey-toggle`：已注册组合按下时显示或隐藏，与旧 `toggle_window` 相同。
- `hotkey-conflict`：占用组合失败，原组合或关闭状态不变，托盘项含「注册失败，请重试」；若仍有原组合则同时显示该组合。
- `hotkey-clear`：右键「清除召唤热键」后字段为空，托盘项恢复「设置召唤热键」，原组合不再切换。
- `hotkey-persist`：重启后仍用同一组合召唤。
- `hotkey-no-legacy`：未捕获时 `CommandOrControl+Shift+Space` 不自动注册。

## How to get to it (user POV)

在任务栏右键草稿图标。选「设置召唤热键」后窗口前置，按下一组修饰键加主键；选「清除召唤热键」关闭召唤。不要在窗口底部寻找热键说明。

## Driving it with draft-uia

Preconditions: baseline 与 doctor 通过。捕获需要窗口能接收按键；旧热键不注册的条目与 hide-escape 的 `legacy-hotkey` 相同，需可核对的控制台句柄。冲突条目必须在本机传入确实占用的 `-Shortcut`，不能把未验证的成功注册当成失败通过。

- **默认关闭。** `& $h -Action doctor -RunId $r`。`doctor.json` 的 `globalShortcut` 为空且 `summonRegistered` 为 false；窗口无固定热键提示。再 `& $h -Action drive -RunId $r -Step tray-left` 确认显示仍可用。
- **捕获空闲组合。** `& $h -Action drive -RunId $r -Step hotkey-set -Shortcut "CommandOrControl+Shift+D"`。真实点击「设置召唤热键」，向已聚焦草稿窗口发送对应 SendKeys；after 的 `scratch.globalShortcut` 为该值，托盘项为「设置召唤热键（Ctrl+Shift+D）」，alert 捕获提示消失。
- **按下切换。** 先 hide-escape，再 `& $h -Action drive -RunId $r -Step hotkey-press`。向本 run 控制台发送已保存组合，窗口显示并聚焦编辑区。再按一次应隐藏。
- **冲突。** `& $h -Action drive -RunId $r -Step hotkey-conflict -Shortcut "<本机占用组合>"`。before 记录原 `globalShortcut`；after 字段不变，UIA 或托盘项可见中文失败。默认尝试 `CommandOrControl+Shift+Escape`；若该机仍能注册则失败并记未验证，改传入占用组合，不能锁屏或送入无关窗口。
- **清除。** `& $h -Action drive -RunId $r -Step hotkey-clear`。点击「清除召唤热键」后字段为空，托盘项为「设置召唤热键」；再 hotkey-press 不得显示窗口。
- **重启。** 设置组合后 `& $h -Action drive -RunId $r -Step restart`，再 hotkey-press。
- **旧默认不注册。** 清除后 `& $h -Action drive -RunId $r -Step hide-escape`，再 `& $h -Action drive -RunId $r -Step legacy-hotkey`。
- **证明。** `& $h -Action evidence -RunId $r -Label hotkey-proof`。

## Gotchas

- 捕获在窗口内完成：托盘项只开始捕获，组合键必须打到「草稿」而不是控制台。召唤按下走全局钩子，与 `legacy-hotkey` 一样送到本 run 控制台。
- SendKeys 把 `CommandOrControl` 映射为 Ctrl。macOS 验证不在本助手范围。
- 不要把底部 alert 的短暂「请按下召唤热键」当成已删除的固定 hint。
- `pin-toggle`、保存和自启不得改写 `globalShortcut`。
