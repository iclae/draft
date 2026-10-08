# 托盘显示

单击草稿托盘图标会显示窗口、取消最小化并聚焦编辑区，不弹左键菜单；已显示时重复单击仍保持显示。右键菜单可选「显示」，并提供归档相关项（见 [archive](archive.md)）、「开机自启」「退出」。

## Sub-features

- `tray-left-hidden`：隐藏后左键恢复。
- `tray-left-visible`：已显示时左键保持显示且无菜单。
- `tray-left-minimized`：最小化后左键恢复并聚焦。
- `tray-right-show`：右键「显示」恢复并聚焦。
- `tray-menu`：九个中文菜单项可见（归档项的文案与启用状态另见 archive）；只观察自启勾选，不修改注册或热键。

## How to get to it (user POV)

在任务栏通知区域找到「草稿」图标；收进隐藏区时先展开隐藏图标。左键单击直接显示；右键后左键「显示」也能恢复。

## Driving it with draft-uia

Preconditions: 使用 features/README.md 的 baseline；doctor 通过，本 run 进程存活。

- **隐藏后左键。** 按 Escape：`& $h -Action drive -RunId $r -Step hide-escape`；再单击托盘：`& $h -Action drive -RunId $r -Step tray-left`。先隐藏但仍存活，后可见、未最小化、编辑区获得焦点且无菜单。
- **已显示时左键。** 再运行 `& $h -Action drive -RunId $r -Step tray-left`。窗口持续显示，焦点在编辑区，菜单不出现。
- **最小化后左键。** 最小化窗口：`& $h -Action drive -RunId $r -Step minimize`；再运行 `& $h -Action drive -RunId $r -Step tray-left`。before 的 minimized 为 true，after 为 false 且可见、编辑区聚焦。
- **检查右键菜单。** `& $h -Action drive -RunId $r -Step tray-menu`。中间 `tray-menu-open` 截图及 UIA 树包含「显示」「归档并清空」「打开归档文件夹」「设置归档文件夹…（默认）」或带路径的已设置文案、「恢复默认归档文件夹」（默认时置灰）「开机自启」「设置召唤热键」（未设置）或「设置召唤热键（Ctrl+Shift+D）」这类已设置文案、「清除召唤热键」「退出」，随后 Escape 关闭菜单。对照 scratch.autostart 检查勾选；UIA 未提供 toggle 时用截图核对。热键项含「注册失败」时记录失败，不能当作正常菜单通过。
- **右键显示。** 先运行 hide-escape，再运行 `& $h -Action drive -RunId $r -Step tray-show`。菜单 before 截图记录真实入口，after 窗口显示、编辑区聚焦。
- **证明。** `& $h -Action evidence -RunId $r -Label tray-show-proof`。保存最终状态，前述每个入口的 before/after 与中间菜单证据全部保留。

## Gotchas

- 单纯检查窗口可见不能证明托盘左键无菜单、取消最小化或编辑区聚焦，必须检查各自断言与证据。
- Explorer 不暴露唯一中文 tooltip 或隐藏图标按钮时报告阻塞；不按固定坐标猜图标。
- 自启恢复失败时菜单可能为「开机自启（设置失败，请重试）」；助手报告失败并保留 UIA 树及日志，不能当作正常菜单通过。
