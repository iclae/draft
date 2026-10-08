# 置顶切换

点击编辑区外右下角图钉，在置顶与普通窗口之间切换；置顶显示正常色竖实心钉，取消显示淡色斜实心钉，文字不被按钮遮挡，偏好重启后保留。

## Sub-features

- `pin-on`：置顶名称为「取消置顶」，竖实心钉 pin-fill、正常色、高亮。
- `pin-off`：普通窗口名称为「置顶」，斜实心钉 pin-angle-fill、淡色。
- `pin-persist`：原生窗口置顶状态与 scratch.alwaysOnTop 一致，text/autostart/globalShortcut 保留。
- `pin-layout`：按钮 border:0，无边框，不覆盖多行编辑内容。

## How to get to it (user POV)

用托盘显示「草稿」窗口，在编辑区外右下角点击图钉。提示描述下一次动作：「置顶」表示当前未置顶，「取消置顶」表示当前置顶。

## Driving it with draft-uia

Preconditions: baseline 与 doctor 通过；窗口可见。若隐藏，先执行 `& $h -Action drive -RunId $r -Step tray-left`。

- **写入多行文字检查布局。** `& $h -Action drive -RunId $r -Step save-text`。截图可见两行中文，右下角图钉位于文字区外。
- **切换一次。** `& $h -Action drive -RunId $r -Step pin-toggle`。根据 before 名称确定目标，日志记录 from/to，after 无障碍名称、原生 topmost、scratch.alwaysOnTop 同步；text/autostart/globalShortcut 未变。
- **反向切换。** 再运行 `& $h -Action drive -RunId $r -Step pin-toggle`。回到原状态；两次截图共同证明 pin-on 和 pin-off。分别核对竖/斜实心、正常/淡色、高亮及无边框。
- **恢复偏好。** `& $h -Action drive -RunId $r -Step restart`。通过托盘退出后启动新 session，文字与原生置顶、名称恢复；原始备份不被替换。
- **证明。** `& $h -Action evidence -RunId $r -Label pin-toggle-proof`。对照每次 before/after 与原始 scratch，记录视觉检查结论。

## Gotchas

- 初始偏好来自用户文件，不能假定 true。执行两次才能覆盖两个方向。
- aria-pressed=true 对应竖实心正常色，false 对应斜实心淡色；UIA 未暴露原始属性时按 SKILL 如实标记未直接读取，不凭 Name/JSON 声称已读取 ARIA。
- 原生 WS_EX_TOPMOST 是行为证据；截图是视觉证据。全屏独占或提权窗口会影响实际覆盖效果，不把它们当作普通窗口对照。
- 控件禁用、同名重复或保存不同步会失败；不得用内部置顶命令补出结果。
